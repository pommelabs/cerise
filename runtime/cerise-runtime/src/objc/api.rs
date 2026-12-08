//! The rest of libobjc's C API: class and object introspection, hooks,
//! associated objects and the entry points the Swift runtime uses to
//! realize its classes.

use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result};

use super::*;

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut v = super::methods::functions();
    v.extend(super::exceptions::functions());
    v.extend(super::weak::functions());
    v.extend_from_slice(super::RETAIN_RELEASE_REGISTER_VARIANTS);
    v.extend(table());
    v
}

fn table() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_objc_getClass", objc_get_class),
        ("_objc_copyStruct", objc_copy_struct),
        ("_objc_copyCppObjectAtomic", objc_copy_cpp_object_atomic),
        ("_objc_lookUpClass", objc_get_class),
        ("_objc_getRequiredClass", objc_get_class),
        ("_objc_getMetaClass", objc_get_meta_class),
        ("_objc_getProtocol", objc_get_protocol),
        ("_objc_allocWithZone", objc_alloc_with_zone),
        ("_objc_constructInstance", objc_construct_instance),
        ("_objc_destructInstance", objc_destruct_instance),
        ("_object_dispose", object_dispose),
        ("_objc_allocateClassPair", objc_allocate_class_pair),
        // Classes are usable as soon as they're made.
        ("_objc_registerClassPair", |_| Ok(())),
        ("_objc_disposeClassPair", |_| Ok(())),
        ("_object_setClass", object_set_class),
        ("_object_isClass", |m| {
            let v = m.x(0) != 0 && is_class(m.x(0));
            ret(m, v as u64)
        }),
        ("__objc_rootAutorelease", |m| {
            let v = autorelease(m.x(0));
            ret(m, v)
        }),
        ("_objc_getAssociatedObject", objc_get_associated_object),
        ("_objc_setAssociatedObject", objc_set_associated_object),
        (
            "_objc_removeAssociatedObjects",
            objc_remove_associated_objects,
        ),
        ("_objc_setHook_getClass", objc_set_hook_get_class),
        ("_objc_setHook_getImageName", objc_set_hook_get_image_name),
        (
            "_objc_setHook_lazyClassNamer",
            objc_set_hook_lazy_class_namer,
        ),
        (
            "__objc_realizeClassFromSwift",
            objc_realize_class_from_swift,
        ),
        ("_objc_readClassPair", objc_read_class_pair),
        ("_class_getSuperclass", class_get_superclass),
        ("_class_setSuperclass", class_set_superclass),
        ("_class_isMetaClass", |m| {
            let v = is_metaclass(m.x(0));
            ret(m, v as u64)
        }),
        ("_class_getInstanceSize", class_get_instance_size),
        ("_class_createInstance", class_create_instance),
        ("_class_respondsToSelector", class_responds_to_selector),
        (
            "_class_getMethodImplementation",
            class_get_method_implementation,
        ),
        ("_class_getInstanceMethod", class_get_instance_method),
        ("_class_getClassMethod", class_get_class_method),
        ("_method_getImplementation", |m| {
            let method = m.x(0);
            // SAFETY: a Method from class_get*Method: { SEL, types, IMP }.
            let imp = if method == 0 {
                0
            } else {
                unsafe { mem::read::<u64>(method + 16) }
            };
            ret(m, imp)
        }),
        ("_method_getName", |m| {
            let method = m.x(0);
            // SAFETY: as above.
            let sel = if method == 0 {
                0
            } else {
                unsafe { mem::read::<u64>(method) }
            };
            ret(m, sel)
        }),
        ("_class_copyIvarList", class_copy_ivar_list),
        ("_ivar_getOffset", |m| {
            // ivar_t { int32_t *offset; name; type; u32 alignment; u32 size }
            let ivar = m.x(0);
            // SAFETY: an ivar from class_copyIvarList.
            let off = unsafe { mem::read::<i32>(mem::read::<u64>(ivar)) };
            ret(m, off as i64 as u64)
        }),
        ("_ivar_getName", |m| {
            let ivar = m.x(0);
            // SAFETY: as above.
            ret(m, unsafe { mem::read::<u64>(ivar + 8) })
        }),
        ("_class_conformsToProtocol", class_conforms_to_protocol),
        (
            "_protocol_conformsToProtocol",
            protocol_conforms_to_protocol,
        ),
        ("_protocol_getName", |m| {
            let p = m.x(0);
            // SAFETY: protocol_t { isa, const char *name, ... }.
            ret(
                m,
                if p == 0 {
                    0
                } else {
                    unsafe { mem::read::<u64>(p + 8) }
                },
            )
        }),
    ]
}

fn class_hook() -> Option<u64> {
    with(|s| s.get_class_hook)
}

/// The class named `name`, asking the `getClass` hook (Swift's mangled
/// names) when the runtime doesn't know it.
fn find_class(m: &mut dyn Machine, name_ptr: u64) -> Result<Class> {
    // SAFETY: a C string.
    let name = unsafe { mem::cstr(name_ptr) };
    if let Some(cls) = class_named(&name) {
        return Ok(cls);
    }
    let cls = ask_class_hook(m, name_ptr)?;
    if cls != 0 {
        return Ok(cls);
    }
    // `Module.Class`: the Swift runtime's hook takes the mangled runtime
    // name, and finds the class from its type descriptor, which also works
    // for classes it hasn't made yet (their metadata is made at run time,
    // when the superclass is in another module) and ones `@objc(Name)`
    // renamed.
    match swift_mangled_name(&name) {
        Some(mangled) => {
            let ptr = guest_cstr(&mangled);
            let cls = ask_class_hook(m, ptr);
            mem::free(ptr);
            cls
        }
        None => Ok(0),
    }
}

/// `NSClassFromString`, `objc_getClass` and `objc_lookUpClass`.
pub(crate) fn look_up_class(m: &mut dyn Machine, name: &str) -> Result<Class> {
    if let Some(cls) = class_named(name) {
        return Ok(cls);
    }
    let ptr = guest_cstr(name);
    let cls = find_class(m, ptr);
    mem::free(ptr);
    cls
}

/// `s` as a C string the caller frees.
fn guest_cstr(s: &str) -> u64 {
    let bytes = s.as_bytes();
    let ptr = mem::alloc(bytes.len() + 1);
    // SAFETY: our allocation, one byte longer than the string.
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
        mem::write::<u8>(ptr + bytes.len() as u64, 0);
    }
    ptr
}

fn ask_class_hook(m: &mut dyn Machine, name_ptr: u64) -> Result<Class> {
    let Some(hook) = class_hook() else {
        return Ok(0);
    };
    // BOOL hook(const char *name, Class *outClass)
    let out = mem::alloc(8);
    m.call(hook, &[name_ptr, out], &[])?;
    let found = m.x(0) & 0xff != 0;
    // SAFETY: `out` is our 8-byte allocation.
    let cls = if found {
        unsafe { mem::read::<u64>(out) }
    } else {
        0
    };
    mem::free(out);
    Ok(cls)
}

fn objc_get_class(m: &mut dyn Machine) -> Result<()> {
    let name = m.x(0);
    let cls = find_class(m, name)?;
    ret(m, cls)
}

fn objc_get_meta_class(m: &mut dyn Machine) -> Result<()> {
    let name = m.x(0);
    let cls = find_class(m, name)?;
    ret(m, if cls == 0 { 0 } else { isa(cls) })
}

fn objc_get_protocol(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string.
    let name = unsafe { mem::cstr(m.x(0)) };
    let p = with(|s| s.protocols.get(&name).copied()).unwrap_or(0);
    ret(m, p)
}

fn objc_alloc_with_zone(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let v = send(m, cls, "allocWithZone:", &[0])?;
    ret(m, v)
}

fn objc_construct_instance(m: &mut dyn Machine) -> Result<()> {
    let (cls, bytes) = (m.x(0), m.x(1));
    if cls != 0 && bytes != 0 {
        // SAFETY: the caller passes zeroed memory big enough for an instance.
        unsafe { mem::write(bytes, cls) };
        construct(m, bytes)?;
    }
    ret(m, bytes)
}

/// `objc_destructInstance`: what disposing does short of freeing the
/// memory, including zeroing the object's weak references, as the Swift
/// runtime relies on when it deallocates a Swift object itself.
fn objc_destruct_instance(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if obj != 0 {
        let refs = destruct(m, obj)?;
        super::weak::clear(obj);
        for r in refs {
            release(m, r)?;
        }
    }
    ret(m, obj)
}

fn object_dispose(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if obj != 0 {
        dispose(m, obj)?;
    }
    ret(m, 0)
}

fn object_set_class(m: &mut dyn Machine) -> Result<()> {
    let (obj, cls) = (m.x(0), m.x(1));
    if obj == 0 {
        return ret(m, 0);
    }
    let old = isa(obj);
    // SAFETY: a live object, whose first word is its class.
    unsafe { mem::write(obj, cls) };
    ret(m, old)
}

const ASSOCIATION_RETAIN: u64 = 1;
const ASSOCIATION_COPY: u64 = 3;

fn objc_get_associated_object(m: &mut dyn Machine) -> Result<()> {
    let key = (m.x(0), m.x(1));
    let v = with(|s| s.associations.get(&key).map_or(0, |a| a.0));
    ret(m, v)
}

fn objc_set_associated_object(m: &mut dyn Machine) -> Result<()> {
    // void objc_setAssociatedObject(id object, const void *key, id value, policy)
    let (obj, key, value, policy) = (m.x(0), m.x(1), m.x(2), m.x(3) & 0xff);
    let (value, retained) = match policy {
        ASSOCIATION_RETAIN => (retain(value), true),
        ASSOCIATION_COPY => (send(m, value, "copy", &[])?, true),
        _ => (value, false),
    };
    let old = with(|s| {
        if value == 0 {
            s.associations.remove(&(obj, key))
        } else {
            s.associations.insert((obj, key), (value, retained))
        }
    });
    if let Some((old, true)) = old {
        release(m, old)?;
    }
    Ok(())
}

fn objc_remove_associated_objects(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let removed: Vec<(u64, bool)> = with(|s| {
        let keys: Vec<_> = s
            .associations
            .keys()
            .filter(|k| k.0 == obj)
            .copied()
            .collect();
        keys.iter()
            .filter_map(|k| s.associations.remove(k))
            .collect()
    });
    for (v, retained) in removed {
        if retained {
            release(m, v)?;
        }
    }
    Ok(())
}

fn default_get_class_hook(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

fn default_get_image_name_hook(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

fn registered(name: &'static str, f: HostFn) -> u64 {
    crate::process_local! {
        static DEFAULTS: crate::process::RefCell<HashMap<&'static str, u64>> = Default::default();
    }
    DEFAULTS.with(|d| {
        *d.borrow_mut()
            .entry(name)
            .or_insert_with(|| cerise_abi::register(name, f))
    })
}

/// Writes the previous hook to `out`: the installed one, or a default that
/// finds nothing.
fn chain_hook(out: u64, previous: Option<u64>, default: u64) {
    if out != 0 {
        // SAFETY: the caller passes a hook pointer to fill in.
        unsafe { mem::write(out, previous.unwrap_or(default)) };
    }
}

fn objc_set_hook_get_class(m: &mut dyn Machine) -> Result<()> {
    let (hook, out) = (m.x(0), m.x(1));
    let previous = with(|s| s.get_class_hook.replace(hook));
    let default = registered("objc_hook_getClass (default)", default_get_class_hook);
    chain_hook(out, previous, default);
    Ok(())
}

fn objc_set_hook_get_image_name(m: &mut dyn Machine) -> Result<()> {
    // Image names come from dyld; the hook is never asked.
    let out = m.x(1);
    let default = registered(
        "objc_hook_getImageName (default)",
        default_get_image_name_hook,
    );
    chain_hook(out, None, default);
    Ok(())
}

fn objc_set_hook_lazy_class_namer(m: &mut dyn Machine) -> Result<()> {
    // Class names are read eagerly, so the namer is never needed.
    chain_hook(m.x(1), None, 0);
    Ok(())
}

/// `Class objc_allocateClassPair(Class superclass, const char *name,
/// size_t extraBytes)`: nil when the name is taken, as on iOS. Expo makes
/// a view class for each of its view modules this way.
fn objc_allocate_class_pair(m: &mut dyn Machine) -> Result<()> {
    let (sup, name_ptr) = (m.x(0), m.x(1));
    // SAFETY: a C string.
    let name = unsafe { mem::cstr(name_ptr) };
    if class_named(&name).is_some() {
        return ret(m, 0);
    }
    let cls = define_class(&name, (sup != 0).then_some(sup), false);
    ret(m, cls)
}

fn objc_realize_class_from_swift(m: &mut dyn Machine) -> Result<()> {
    // Class _objc_realizeClassFromSwift(Class cls, void *previously)
    let (cls, previously) = (m.x(0), m.x(1));
    if is_class(cls) {
        // Known from the image's class list already, before the Swift
        // runtime laid out its stored properties (a class whose superclass
        // is resilient, from another module, is laid out at run time). The
        // Swift runtime has written the real size into the class's data.
        super::update_instance_size_from_ro(cls);
    } else {
        super::realize(cls, &[])?;
    }
    super::mark_swift_initialized(cls);
    // `previously` is the class's stub, if its image had one.
    super::realized_from_swift(previously, cls)?;
    ret(m, cls)
}

fn objc_read_class_pair(m: &mut dyn Machine) -> Result<()> {
    // Class objc_readClassPair(Class cls, const struct objc_image_info *info)
    let cls = m.x(0);
    super::realize(cls, &[])?;
    ret(m, cls)
}

/// A class's superclass, also for classes the runtime hasn't realized.
fn raw_superclass(cls: Class) -> Class {
    if is_class(cls) {
        superclass(cls)
    } else {
        // SAFETY: a class structure: { isa, superclass, ... }.
        unsafe { mem::read(cls + 8) }
    }
}

fn class_get_superclass(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    ret(m, if cls == 0 { 0 } else { raw_superclass(cls) })
}

fn class_set_superclass(m: &mut dyn Machine) -> Result<()> {
    let (cls, sup) = (m.x(0), m.x(1));
    let old = raw_superclass(cls);
    // SAFETY: a class structure.
    unsafe { mem::write(cls + 8, sup) };
    with(|s| {
        if let Some(info) = s.classes.get_mut(&cls) {
            info.superclass = sup;
        }
        s.cache.clear();
    });
    ret(m, old)
}

fn class_get_instance_size(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let size = if cls == 0 {
        0
    } else if is_class(cls) {
        instance_size(cls)
    } else {
        // SAFETY: an unrealized class: its class_ro holds the size.
        unsafe { mem::read::<u32>((mem::read::<u64>(cls + 32) & DATA_MASK) + 8) }
    };
    ret(m, size.next_multiple_of(8) as u64)
}

fn class_create_instance(m: &mut dyn Machine) -> Result<()> {
    let (cls, extra) = (m.x(0), m.x(1) as usize);
    if cls == 0 {
        return ret(m, 0);
    }
    let obj = mem::alloc(instance_size(cls).max(8) as usize + extra);
    // SAFETY: a fresh allocation of at least 8 bytes.
    unsafe { mem::write(obj, cls) };
    construct(m, obj)?;
    ret(m, obj)
}

fn class_responds_to_selector(m: &mut dyn Machine) -> Result<()> {
    let (cls, sel) = (m.x(0), m.x(1));
    let v = cls != 0 && lookup(cls, sel).is_some();
    ret(m, v as u64)
}

/// What `class_getMethodImplementation` returns for a selector the class
/// doesn't implement: calling it is an unrecognized selector.
fn forward(m: &mut dyn Machine) -> Result<()> {
    let (recv, sel) = (m.x(0), m.x(1));
    crate::foundation::invocation::forward(m, recv, sel)
}

fn class_get_method_implementation(m: &mut dyn Machine) -> Result<()> {
    let (cls, sel) = (m.x(0), m.x(1));
    let imp = match lookup(cls, sel) {
        Some(imp) => imp,
        None => registered("_objc_msgForward", forward),
    };
    ret(m, imp)
}

/// A `Method` for `sel` in `cls` (searching superclasses): a
/// `{ SEL name; const char *types; IMP imp }` the runtime keeps, one per
/// class that defines the method.
pub(super) fn method_struct(cls: Class, sel: Sel) -> u64 {
    let mut owner = cls;
    while owner != 0 && !has_own_method(owner, sel) {
        owner = superclass(owner);
    }
    if owner == 0 {
        return 0;
    }
    let imp = lookup(owner, sel).unwrap_or(0);
    let types = method_types(owner, sel).unwrap_or(0);
    with(|s| {
        let p = *s
            .method_structs
            .entry((owner, sel))
            .or_insert_with(|| mem::leak(24));
        // SAFETY: a 24-byte Method structure the runtime owns.
        unsafe {
            mem::write(p, sel);
            mem::write(p + 8, types);
            mem::write(p + 16, imp);
        }
        p
    })
}

/// The class and selector a `Method` stands for.
pub(super) fn method_owner(method: u64) -> Option<(Class, Sel)> {
    read(|s| {
        s.method_structs
            .iter()
            .find(|&(_, &p)| p == method)
            .map(|(&k, _)| k)
    })
}

fn class_get_instance_method(m: &mut dyn Machine) -> Result<()> {
    let (cls, sel) = (m.x(0), m.x(1));
    ret(m, if cls == 0 { 0 } else { method_struct(cls, sel) })
}

fn class_get_class_method(m: &mut dyn Machine) -> Result<()> {
    let (cls, sel) = (m.x(0), m.x(1));
    ret(
        m,
        if cls == 0 {
            0
        } else {
            method_struct(isa(cls), sel)
        },
    )
}

fn class_copy_ivar_list(m: &mut dyn Machine) -> Result<()> {
    // Ivar *class_copyIvarList(Class cls, unsigned int *outCount)
    let (cls, out_count) = (m.x(0), m.x(1));
    let mut ivars = Vec::new();
    if cls != 0 {
        // SAFETY: the class's class_ro and ivar list, if any, are mapped.
        unsafe {
            let ro = mem::read::<u64>(cls + 32) & DATA_MASK;
            let list: u64 = mem::read(ro + 48);
            if list != 0 {
                let entsize = mem::read::<u32>(list) as u64;
                let count = mem::read::<u32>(list + 4) as u64;
                ivars.extend((0..count).map(|i| list + 8 + i * entsize));
            }
        }
    }
    if out_count != 0 {
        // SAFETY: the caller passes a count to fill in.
        unsafe { mem::write(out_count, ivars.len() as u32) };
    }
    if ivars.is_empty() {
        return ret(m, 0);
    }
    let array = mem::alloc(8 * (ivars.len() + 1));
    for (i, ivar) in ivars.iter().enumerate() {
        // SAFETY: inside the fresh allocation.
        unsafe { mem::write(array + 8 * i as u64, *ivar) };
    }
    ret(m, array)
}

/// `protocol_list_t { uintptr_t count; protocol_t *list[] }`.
fn protocol_list(list: u64) -> Vec<u64> {
    if list == 0 {
        return Vec::new();
    }
    // SAFETY: a protocol list from a mapped image.
    unsafe {
        let count: u64 = mem::read(list);
        (0..count).map(|i| mem::read(list + 8 + 8 * i)).collect()
    }
}

fn protocol_name(p: u64) -> String {
    // SAFETY: protocol_t { isa, const char *name, protocol_list_t *protocols, ... }.
    unsafe { mem::cstr(mem::read(p + 8)) }
}

/// Whether protocol `p` is `target` (by name, since images each carry their
/// own copy) or inherits from it.
fn protocol_includes(p: u64, target: &str, depth: u32) -> bool {
    if p == 0 || depth > 64 {
        return false;
    }
    if protocol_name(p) == target {
        return true;
    }
    // SAFETY: as in protocol_name.
    let parents = protocol_list(unsafe { mem::read(p + 16) });
    parents
        .into_iter()
        .any(|q| protocol_includes(q, target, depth + 1))
}

/// Whether `cls` or one of its superclasses adopts `proto` (directly or
/// through a protocol that includes it).
pub(crate) fn conforms_to(mut cls: Class, proto: u64) -> bool {
    if proto == 0 {
        return false;
    }
    let target = protocol_name(proto);
    if runtime_conforms(cls, &target) {
        return true;
    }
    while cls != 0 {
        // SAFETY: a class structure and its class_ro.
        let list = unsafe { mem::read::<u64>((mem::read::<u64>(cls + 32) & DATA_MASK) + 40) };
        if protocol_list(list)
            .into_iter()
            .any(|p| protocol_includes(p, &target, 0))
        {
            return true;
        }
        cls = raw_superclass(cls);
    }
    false
}

/// Conformances of the runtime's own classes, which carry no protocol
/// lists: every class adopts NSObject, and a class whose instances get
/// the protocol's required methods from the runtime adopts the Foundation
/// protocols they belong to (NSString adopts NSCopying, NSMutableCopying
/// and NSSecureCoding, for example). Swift looks these up for generic
/// constraints such as `T: NSCopying`.
fn runtime_conforms(cls: Class, protocol: &str) -> bool {
    let required: &[&str] = match protocol {
        "NSObject" => return true,
        "UITraitDefinition" => return crate::uikit::traits::is_definition(cls),
        "NSCopying" => &["copyWithZone:"],
        "NSMutableCopying" => &["mutableCopyWithZone:"],
        "NSCoding" | "NSSecureCoding" => &["encodeWithCoder:", "initWithCoder:"],
        "NSFastEnumeration" => &["countByEnumeratingWithState:objects:count:"],
        _ => return false,
    };
    let host = cerise_abi::host_range();
    required
        .iter()
        .all(|name| super::lookup(cls, super::sel(name)).is_some_and(|imp| host.contains(&imp)))
}

fn class_conforms_to_protocol(m: &mut dyn Machine) -> Result<()> {
    let v = conforms_to(m.x(0), m.x(1));
    ret(m, v as u64)
}

fn protocol_conforms_to_protocol(m: &mut dyn Machine) -> Result<()> {
    let (p, other) = (m.x(0), m.x(1));
    let v = p != 0 && other != 0 && protocol_includes(p, &protocol_name(other), 0);
    ret(m, v as u64)
}

/// `objc_copyStruct(dest, src, size, atomic, hasStrong)`: the getter and
/// setter of a struct-typed atomic property. One thread, so a plain copy.
fn objc_copy_struct(m: &mut dyn Machine) -> Result<()> {
    let (dest, src, size) = (m.x(0), m.x(1), m.x(2));
    // SAFETY: the compiler passes two valid buffers of `size` bytes.
    unsafe {
        std::ptr::copy(src as *const u8, dest as *mut u8, size as usize);
    }
    Ok(())
}

/// `objc_copyCppObjectAtomic(dest, src, copyHelper)`: copies a C++-typed
/// atomic property with the compiler's helper, `copyHelper(dest, src)`.
fn objc_copy_cpp_object_atomic(m: &mut dyn Machine) -> Result<()> {
    // x0 and x1 are already dest and src.
    let helper = m.x(2);
    m.tail_call(helper);
    Ok(())
}
