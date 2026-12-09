//! The Objective-C runtime (libobjc).
//!
//! Classes, metaclasses and constant strings use the iOS arm64 binary layout,
//! because app binaries contain class structures that point at the runtime's
//! classes (as superclasses and metaclasses) and the runtime has to read the
//! app's own classes. Written from the public Objective-C ABI as documented
//! by the open-source compiler (clang) and observed binaries, not from
//! Apple's runtime.
//!
//! Layouts used (all 64-bit, little-endian):
//!
//! ```text
//! objc_class  { isa, superclass, cache, vtable, bits -> class_ro }
//! class_ro    { u32 flags, u32 instanceStart, u32 instanceSize, u32 pad,
//!               ivarLayout, name, baseMethods, baseProtocols, ivars,
//!               weakIvarLayout, baseProperties }
//! method_list { u32 entsizeAndFlags, u32 count, entries... }
//!               entries are { SEL name, char *types, IMP imp }, or, with
//!               flag 0x80000000, { i32 nameRef, i32 types, i32 imp } relative
//!               offsets where nameRef points at a selector reference.
//! ivar_list   { u32 entsize, u32 count, { i32 *offset, name, type, u32 align, u32 size }... }
//! category    { name, cls, instanceMethods, classMethods, protocols, instanceProperties }
//! ```
//!
//! Instances of runtime classes (other than `NSObject` itself and strings)
//! keep their state in a host-side payload whose pointer sits in the word
//! after `isa`. App subclasses of those classes have their instance variables
//! moved past it when the class is loaded, as the non-fragile ABI allows.

use crate::process::RefCell;
use std::any::Any;
use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result, Trap};

use crate::mem;

pub(crate) mod api;
pub(crate) use api::conforms_to;
mod exceptions;
mod methods;
pub(crate) mod weak;
pub(crate) use api::functions;
pub(crate) use exceptions::{data as exceptions_data, ehtype, raise, uncaught_exception};

pub type Id = u64;
pub type Class = u64;
pub type Sel = u64;

const RO_META: u32 = 1;
const RO_ROOT: u32 = 2;
const CLASS_SIZE: usize = 40;
const RO_SIZE: usize = 72;
const DATA_MASK: u64 = 0x0000_7fff_ffff_fff8;
/// Size of an instance of a runtime class that carries a payload.
pub const PAYLOAD_INSTANCE_SIZE: u32 = 16;

/// Host-side state of an instance of a runtime class.
pub trait Payload: Any {
    /// Objects this payload holds strong references to, released when the
    /// owner is deallocated.
    fn references(&self) -> Vec<Id> {
        Vec::new()
    }
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

struct ClassInfo {
    name: String,
    superclass: Class,
    meta: bool,
    /// The class object (for a metaclass: the class it describes).
    class: Class,
    methods: HashMap<Sel, u64>,
    /// Type encodings (C strings) of the methods that have them.
    types: HashMap<Sel, u64>,
    instance_size: u32,
    payload: bool,
    /// Instances live in an app image or for the whole run (literals the
    /// compiler emits), so retain and release leave them alone.
    static_instances: bool,
}

#[derive(Default)]
struct State {
    sels: HashMap<String, Sel>,
    sel_names: HashMap<Sel, String>,
    classes: HashMap<Class, ClassInfo>,
    by_name: HashMap<String, Class>,
    /// Retain counts above one.
    extra_retains: HashMap<Id, u64>,
    cache: HashMap<(Class, Sel), Option<u64>>,
    empty_cache: u64,
    /// Protocols from images, by name.
    protocols: HashMap<String, u64>,
    /// What `objc_setHook_getClass` installed, if anything.
    get_class_hook: Option<u64>,
    /// `objc_setAssociatedObject` values, by object and key.
    /// The bool says whether the object holds a reference to the value.
    associations: HashMap<(Id, u64), (u64, bool)>,
    /// Objects that live for the whole run, which retain and release leave
    /// alone (global queues, singletons, empty collections).
    immortal: std::collections::HashSet<Id>,
    /// `Method` structures handed out, by class and selector.
    method_structs: HashMap<(Class, Sel), u64>,
    /// Objects whose last reference went: weak loads see nil, and retains
    /// from weak references fail.
    deallocating: std::collections::HashSet<Id>,
    /// `+load` methods of mapped images not yet run: receiver and IMP.
    pending_loads: Vec<(Class, u64)>,
    /// Categories on classes the runtime doesn't know yet, by the class
    /// (or Swift class stub) they name, until the Swift runtime realizes
    /// it (`_objc_realizeClassFromSwift`). A Swift class whose superclass
    /// is generic gets its metadata at run time, so it isn't in its
    /// image's class list (or only a stub is), and an extension that adds
    /// Objective-C methods to it is a category on it.
    pending_categories: HashMap<u64, Vec<u64>>,
    /// The class each realized stub stands for.
    stub_classes: HashMap<u64, Class>,
    /// Classes whose `+load` is scheduled or done.
    loads_scheduled: std::collections::HashSet<Class>,
    /// Classes whose `+initialize` has run.
    initialized: std::collections::HashSet<Class>,
    /// Swift classes whose metadata initializer has been called.
    swift_initialized: std::collections::HashSet<Class>,
    /// Classes whose `+initialize` is running, and on which thread.
    initializing: HashMap<Class, std::thread::ThreadId>,
}

crate::process_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

thread_local! {
    /// This thread's autorelease pools, innermost last.
    static POOL: std::cell::RefCell<Vec<Id>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Like [`with`], under the read lock, so threads look things up at once.
fn read<R>(f: impl FnOnce(&State) -> R) -> R {
    STATE.with(|s| f(&s.borrow()))
}

/// The `_objc_empty_cache` every class structure on disk points at.
pub fn empty_cache() -> u64 {
    with(|s| {
        if s.empty_cache == 0 {
            s.empty_cache = mem::leak(16);
        }
        s.empty_cache
    })
}

// ---- Selectors -----------------------------------------------------------

/// The unique selector for `name`.
pub fn sel(name: &str) -> Sel {
    with(|s| {
        if let Some(&sel) = s.sels.get(name) {
            return sel;
        }
        let sel = mem::leak_cstr(name);
        s.sels.insert(name.to_owned(), sel);
        s.sel_names.insert(sel, name.to_owned());
        sel
    })
}

pub fn sel_name(sel: Sel) -> String {
    with(|s| s.sel_names.get(&sel).cloned())
        // SAFETY: selectors are C strings.
        .unwrap_or_else(|| unsafe { mem::cstr(sel) })
}

// ---- Classes ---------------------------------------------------------------

/// Object's class.
pub fn isa(obj: Id) -> Class {
    // SAFETY: `obj` is a live object, whose first word is its class.
    unsafe { mem::read(obj) }
}

pub fn class_name(cls: Class) -> String {
    with(|s| s.classes.get(&cls).map(|c| c.name.clone()))
        .unwrap_or_else(|| format!("<class {cls:#x}>"))
}

pub fn superclass(cls: Class) -> Class {
    with(|s| s.classes.get(&cls).map(|c| c.superclass)).unwrap_or(0)
}

pub fn is_metaclass(cls: Class) -> bool {
    with(|s| s.classes.get(&cls).map(|c| c.meta)).unwrap_or(false)
}

/// The class named `name`. Swift classes are registered under their
/// mangled runtime names (`_TtC10HelloSwift11AppDelegate`), and can also
/// be found by their Swift names (`HelloSwift.AppDelegate`).
pub fn class_named(name: &str) -> Option<Class> {
    with(|s| s.by_name.get(name).copied()).or_else(|| {
        let mangled = swift_mangled_name(name)?;
        with(|s| s.by_name.get(&mangled).copied()).or_else(|| renamed_swift_class(name))
    })
}

/// A Swift class whose Objective-C name `@objc(Name)` changed, found by its
/// Swift name (`Module.Class`) as the Swift runtime finds it: from the
/// class's type descriptor rather than its Objective-C name. Expo's
/// templates declare `@objc(SceneDelegate) class SceneDelegate` and name
/// `$(PRODUCT_MODULE_NAME).SceneDelegate` in the scene manifest.
fn renamed_swift_class(name: &str) -> Option<Class> {
    let classes: Vec<Class> = with(|s| {
        s.by_name
            .iter()
            .filter(|(n, _)| !n.starts_with("_Tt") && name.ends_with(n.as_str()))
            .map(|(_, &c)| c)
            .collect()
    });
    classes
        .into_iter()
        .find(|&c| swift_qualified_name(c).as_deref() == Some(name))
}

/// `Module.Class` (or `Module.Outer.Inner`) from a Swift class's metadata,
/// or `None` for a class that isn't Swift.
fn swift_qualified_name(cls: Class) -> Option<String> {
    // SAFETY: a class whose data word has the "is Swift" bit is Swift class
    // metadata: its type descriptor follows the Objective-C fields (at 64),
    // and descriptors are context descriptors with relative pointers to
    // their parent (4, indirectable) and name (8).
    unsafe {
        let data: u64 = mem::read(cls + 32);
        if data & 2 == 0 {
            return None;
        }
        let mut desc: u64 = mem::read(cls + 64);
        let mut parts = Vec::new();
        for _ in 0..8 {
            if desc == 0 {
                return None;
            }
            let flags: u32 = mem::read(desc);
            let name_off: i32 = mem::read(desc + 8);
            let name = std::ffi::CStr::from_ptr(
                (desc + 8).wrapping_add_signed(name_off as i64) as *const _
            );
            parts.push(name.to_str().ok()?.to_owned());
            // Kind 0 is a module.
            if flags & 0x1f == 0 {
                parts.reverse();
                return Some(parts.join("."));
            }
            let parent_off: i32 = mem::read(desc + 4);
            if parent_off == 0 {
                return None;
            }
            let target = (desc + 4).wrapping_add_signed((parent_off & !1) as i64);
            desc = if parent_off & 1 != 0 {
                mem::read(target)
            } else {
                target
            };
        }
        None
    }
}

/// `Module.Class` (or `Module.Outer.Inner`) as the Swift runtime names the
/// class for Objective-C.
pub(crate) fn swift_mangled_name(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split('.').collect();
    if parts.len() < 2 || parts.iter().any(|p| p.is_empty()) {
        return None;
    }
    let mut out = format!("_Tt{}", "C".repeat(parts.len() - 1));
    for p in parts {
        out += &format!("{}{p}", p.len());
    }
    Some(out)
}

/// Names of every class the runtime itself defines.
pub fn class_names() -> Vec<String> {
    with(|s| s.by_name.keys().cloned().collect())
}

pub fn instance_size(cls: Class) -> u32 {
    with(|s| s.classes.get(&cls).map(|c| c.instance_size)).unwrap_or(8)
}

/// Whether `cls` is `ancestor` or inherits from it.
pub fn is_subclass(mut cls: Class, ancestor: Class) -> bool {
    while cls != 0 {
        if cls == ancestor {
            return true;
        }
        cls = superclass(cls);
    }
    false
}

pub fn is_kind_of(obj: Id, class_name: &str) -> bool {
    match self::class_named(class_name) {
        Some(c) => obj != 0 && is_subclass(isa(obj), c),
        None => false,
    }
}

fn metaclass_of(cls: Class) -> Class {
    isa(cls)
}

/// Creates a runtime class (and its metaclass) with the iOS binary layout.
/// `payload` gives its instances a payload slot after `isa`.
pub fn define_class(name: &str, superclass: Option<Class>, payload: bool) -> Class {
    let cls = mem::leak(CLASS_SIZE);
    let meta = mem::leak(CLASS_SIZE);
    let name_ptr = mem::leak_cstr(name);
    let cache = empty_cache();
    let super_size = superclass.map(instance_size).unwrap_or(0);
    let super_payload = superclass.map(has_payload).unwrap_or(false);
    let instance_size = if superclass.is_none() {
        8
    } else if payload && !super_payload {
        super_size.max(PAYLOAD_INSTANCE_SIZE)
    } else {
        super_size
    };
    let (meta_isa, meta_super) = match superclass {
        // The root metaclass is its own class and inherits from the root class.
        None => (meta, cls),
        Some(sup) => {
            let mut root = sup;
            while self::superclass(root) != 0 {
                root = self::superclass(root);
            }
            (metaclass_of(root), metaclass_of(sup))
        }
    };
    let root_flag = if superclass.is_none() { RO_ROOT } else { 0 };
    for (obj, isa, sup, flags, size) in [
        (cls, meta, superclass.unwrap_or(0), root_flag, instance_size),
        (
            meta,
            meta_isa,
            meta_super,
            RO_META | root_flag,
            CLASS_SIZE as u32,
        ),
    ] {
        let ro = mem::leak(RO_SIZE);
        // SAFETY: freshly allocated class and ro structures.
        unsafe {
            mem::write(ro, flags);
            mem::write(
                ro + 4,
                if flags & RO_META != 0 {
                    CLASS_SIZE as u32
                } else {
                    size
                },
            );
            mem::write(ro + 8, size);
            mem::write(ro + 24, name_ptr);
            mem::write(obj, isa);
            mem::write(obj + 8, sup);
            mem::write(obj + 16, cache);
            mem::write(obj + 32, ro);
        }
    }
    with(|s| {
        s.classes.insert(
            cls,
            ClassInfo {
                name: name.to_owned(),
                superclass: superclass.unwrap_or(0),
                meta: false,
                class: cls,
                methods: HashMap::new(),
                types: HashMap::new(),
                instance_size,
                payload: payload || super_payload,
                static_instances: false,
            },
        );
        s.classes.insert(
            meta,
            ClassInfo {
                name: name.to_owned(),
                superclass: meta_super,
                meta: true,
                class: cls,
                methods: HashMap::new(),
                types: HashMap::new(),
                instance_size: CLASS_SIZE as u32,
                payload: false,
                static_instances: false,
            },
        );
        s.by_name.insert(name.to_owned(), cls);
    });
    cls
}

/// Sets the instance size of a runtime class with its own layout (strings).
/// Must be called before subclasses are defined.
pub fn set_instance_size(cls: Class, size: u32) {
    with(|s| {
        s.classes
            .get_mut(&cls)
            .expect("unknown class")
            .instance_size = size
    });
    // SAFETY: runtime classes have a class_ro.
    unsafe {
        let ro = mem::read::<u64>(cls + 32) & DATA_MASK;
        mem::write(ro + 8, size);
    }
}

/// Gives a runtime class a fixed layout of its own, with no payload, for
/// objects the compiler emits (`@42`, `@[...]`) or the runtime lays out
/// itself. `static_instances` makes retain and release leave its instances
/// alone.
pub fn set_layout(cls: Class, size: u32, static_instances: bool) {
    with(|s| {
        let info = s.classes.get_mut(&cls).expect("unknown class");
        info.instance_size = size;
        info.payload = false;
        info.static_instances = static_instances;
    });
    // SAFETY: runtime classes have a class_ro.
    unsafe {
        let ro = mem::read::<u64>(cls + 32) & DATA_MASK;
        mem::write(ro + 8, size);
    }
}

/// Adds an instance method implemented by the runtime.
pub fn add_method(cls: Class, selector: &str, f: HostFn) {
    let name = Box::leak(format!("-[{} {}]", class_name(cls), selector).into_boxed_str());
    add_imp(cls, sel(selector), cerise_abi::register(name, f));
}

/// Adds a class method implemented by the runtime.
pub fn add_class_method(cls: Class, selector: &str, f: HostFn) {
    let name = Box::leak(format!("+[{} {}]", class_name(cls), selector).into_boxed_str());
    add_imp(
        metaclass_of(cls),
        sel(selector),
        cerise_abi::register(name, f),
    );
}

/// The type encoding of `sel` as `cls` (or a superclass) implements it, as
/// a C string.
pub fn method_types(cls: Class, sel: Sel) -> Option<u64> {
    read(|s| {
        let mut c = cls;
        while let Some(info) = s.classes.get(&c) {
            if info.methods.contains_key(&sel) {
                return info.types.get(&sel).copied();
            }
            c = info.superclass;
        }
        None
    })
}

/// Sets `cls`'s own implementation of `sel` (and its types, if given).
/// Returns the implementation it had itself, if any.
pub fn set_imp(cls: Class, sel: Sel, imp: u64, types: u64) -> Option<u64> {
    with(|s| {
        let info = s.classes.get_mut(&cls)?;
        if types != 0 {
            info.types.insert(sel, types);
        }
        let old = info.methods.insert(sel, imp);
        s.cache.clear();
        old
    })
}

/// Gives `cls`'s own method `name` the type encoding `types`, so that
/// key-value coding boxes what a host getter returns (a BOOL or double)
/// as Objective-C does for a typed method.
pub fn set_types(cls: Class, name: &str, types: &str) {
    let sel = sel(name);
    let imp = read(|s| {
        s.classes
            .get(&cls)
            .and_then(|c| c.methods.get(&sel).copied())
    });
    if let Some(imp) = imp {
        set_imp(cls, sel, imp, mem::leak_cstr(types));
    }
}

/// Whether `cls` itself (not a superclass) implements `sel`.
pub fn has_own_method(cls: Class, sel: Sel) -> bool {
    read(|s| {
        s.classes
            .get(&cls)
            .is_some_and(|c| c.methods.contains_key(&sel))
    })
}

/// The selectors `cls` itself implements.
pub fn own_selectors(cls: Class) -> Vec<Sel> {
    read(|s| {
        s.classes
            .get(&cls)
            .map(|c| c.methods.keys().copied().collect())
            .unwrap_or_default()
    })
}

fn add_imp(cls: Class, sel: Sel, imp: u64) {
    with(|s| {
        s.classes
            .get_mut(&cls)
            .expect("unknown class")
            .methods
            .insert(sel, imp);
        s.cache.clear();
    });
}

fn has_payload(cls: Class) -> bool {
    with(|s| s.classes.get(&cls).map(|c| c.payload)).unwrap_or(false)
}

/// The implementation `cls` uses for `sel`, if any.
pub fn lookup(cls: Class, sel: Sel) -> Option<u64> {
    if let Some(hit) = read(|s| s.cache.get(&(cls, sel)).copied()) {
        return hit;
    }
    let mut c = cls;
    let found = loop {
        if c == 0 {
            break None;
        }
        let (imp, sup) = read(|s| match s.classes.get(&c) {
            Some(info) => (info.methods.get(&sel).copied(), info.superclass),
            None => (None, 0),
        });
        if imp.is_some() {
            break imp;
        }
        c = sup;
    };
    with(|s| s.cache.insert((cls, sel), found));
    found
}

/// The crash iOS reports for a selector nothing handles.
pub fn unrecognized_selector(recv: Id, sel: Sel) -> Trap {
    unrecognized(recv, sel)
}

fn unrecognized(recv: Id, sel: Sel) -> Trap {
    let cls = isa(recv);
    let (prefix, name) = if is_metaclass(cls) {
        ('+', class_name(cls))
    } else {
        ('-', class_name(cls))
    };
    let kind = if prefix == '+' { "class" } else { "instance" };
    Trap::Crash(format!(
        "{prefix}[{name} {}]: unrecognized selector sent to {kind} {recv:#x}",
        sel_name(sel)
    ))
}

/// The implementation for sending `sel` to `recv`, or the crash iOS reports.
pub fn resolve(recv: Id, sel: Sel) -> Result<u64> {
    lookup(isa(recv), sel).ok_or_else(|| unrecognized(recv, sel))
}

pub fn responds_to(obj: Id, sel: Sel) -> bool {
    obj != 0 && lookup(isa(obj), sel).is_some()
}

// ---- Loading app images --------------------------------------------------

/// A section of a loaded image, with its address after relocation.
#[derive(Debug, Clone)]
pub struct Section {
    pub segment: String,
    pub name: String,
    pub addr: u64,
    pub size: u64,
}

/// Registers the Objective-C metadata of an image that has been mapped and
/// fixed up: uniques selectors, then loads classes and categories.
pub fn map_image(sections: &[Section]) -> Result<()> {
    fn find<'a>(sections: &'a [Section], name: &'a str) -> impl Iterator<Item = &'a Section> {
        sections.iter().filter(move |s| s.name == name)
    }
    for s in find(sections, "__objc_selrefs") {
        for slot in (s.addr..s.addr + s.size).step_by(8) {
            // SAFETY: selector references are pointers to C strings.
            unsafe {
                let name = mem::cstr(mem::read::<u64>(slot));
                mem::write(slot, sel(&name));
            }
        }
    }
    for s in find(sections, "__objc_protolist") {
        for slot in (s.addr..s.addr + s.size).step_by(8) {
            // SAFETY: the protocol list holds protocol pointers, whose second
            // word is the name.
            unsafe {
                let proto: u64 = mem::read(slot);
                let name = mem::cstr(mem::read(proto + 8));
                with(|s| {
                    s.protocols.entry(name).or_insert(proto);
                });
            }
        }
    }
    let mut classes = Vec::new();
    for s in find(sections, "__objc_classlist").chain(find(sections, "__objc_nlclslist")) {
        for slot in (s.addr..s.addr + s.size).step_by(8) {
            // SAFETY: the class list holds class pointers.
            classes.push(unsafe { mem::read::<u64>(slot) });
        }
    }
    classes.dedup();
    for &cls in &classes {
        realize(cls, &classes)?;
    }
    // +load runs superclasses first, then categories; the classes' own
    // methods are looked at before this image's categories attach.
    for &cls in &classes {
        schedule_load(cls);
    }
    let mut categories = Vec::new();
    for s in find(sections, "__objc_catlist").chain(find(sections, "__objc_nlcatlist")) {
        for slot in (s.addr..s.addr + s.size).step_by(8) {
            // SAFETY: the category list holds category pointers.
            categories.push(unsafe { mem::read::<u64>(slot) });
        }
    }
    categories.dedup();
    let load = sel("load");
    for &cat in &categories {
        attach_category(cat)?;
        // SAFETY: reading a category structure from a mapped image.
        let (cls, class_methods) =
            unsafe { (mem::read::<u64>(cat + 8), mem::read::<u64>(cat + 24)) };
        if cls != 0 {
            let (mut methods, mut types) = (HashMap::new(), HashMap::new());
            // SAFETY: the category's class method list, or 0.
            unsafe { read_methods(class_methods, &mut methods, &mut types) };
            if let Some(&imp) = methods.get(&load) {
                with(|s| s.pending_loads.push((cls, imp)));
            }
        }
    }
    Ok(())
}

/// Queues `cls`'s own `+load` (after its superclasses').
fn schedule_load(cls: Class) {
    if cls == 0 || !with(|s| s.loads_scheduled.insert(cls)) {
        return;
    }
    schedule_load(superclass(cls));
    let load = sel("load");
    let meta = metaclass_of(cls);
    with(|s| {
        let imp = s
            .classes
            .get(&meta)
            .and_then(|i| i.methods.get(&load).copied());
        if let Some(imp) = imp {
            s.pending_loads.push((cls, imp));
        }
    });
}

/// Runs the `+load` methods of the images mapped so far, as dyld has
/// libobjc do before each image's initializers.
pub fn run_loads(m: &mut dyn Machine) -> Result<()> {
    let load = sel("load");
    loop {
        let next = with(|s| {
            if s.pending_loads.is_empty() {
                None
            } else {
                Some(s.pending_loads.remove(0))
            }
        });
        let Some((cls, imp)) = next else {
            return Ok(());
        };
        let token = pool_push();
        let r = m.call(imp, &[cls, load], &[]);
        pool_pop(m, token)?;
        r?;
    }
}

/// Makes an image's class known to the runtime, with its superclasses
/// from `image_classes` first.
fn realize(cls: Class, image_classes: &[Class]) -> Result<()> {
    if with(|s| s.classes.contains_key(&cls)) {
        return Ok(());
    }
    // SAFETY: `cls` is a class structure from a mapped image.
    let (meta, sup) = unsafe { (mem::read::<u64>(cls), mem::read::<u64>(cls + 8)) };
    let class = read_class(cls, false)?;
    if sup == 0 {
        if class.flags & RO_ROOT == 0 {
            return Err(Trap::Crash(format!(
                "class {} at {cls:#x} has no superclass (missing framework class?)",
                class.name
            )));
        }
    } else if !with(|s| s.classes.contains_key(&sup)) {
        if image_classes.contains(&sup) {
            realize(sup, image_classes)?;
        } else {
            return Err(Trap::Crash(format!(
                "superclass {sup:#x} of class at {cls:#x} is unknown"
            )));
        }
    }
    let meta_info = read_class(meta, true)?;
    // Slide instance variables past the superclass's real size.
    let (super_size, super_payload) = if sup == 0 {
        (0, false)
    } else {
        (instance_size(sup), has_payload(sup))
    };
    let mut instance_size = class.instance_size;
    if super_size > class.instance_start {
        let diff = super_size - class.instance_start;
        for &offset_ptr in &class.ivar_offsets {
            // SAFETY: ivar offset variables are 32-bit ints in the image.
            unsafe {
                let off: i32 = mem::read(offset_ptr);
                mem::write(offset_ptr, off + diff as i32);
            }
        }
        instance_size += diff;
        // SAFETY: class_ro is in writable data.
        unsafe {
            mem::write(class.ro + 4, super_size);
            mem::write(class.ro + 8, instance_size);
        }
    }
    // SAFETY: meta is a class structure from a mapped image.
    let meta_super = unsafe { mem::read::<u64>(meta + 8) };
    with(|s| {
        s.classes.insert(
            cls,
            ClassInfo {
                name: class.name.clone(),
                superclass: sup,
                meta: false,
                class: cls,
                methods: class.methods,
                types: class.types,
                instance_size,
                payload: super_payload,
                static_instances: false,
            },
        );
        s.classes.insert(
            meta,
            ClassInfo {
                name: class.name.clone(),
                superclass: meta_super,
                meta: true,
                class: cls,
                methods: meta_info.methods,
                types: meta_info.types,
                instance_size: CLASS_SIZE as u32,
                payload: false,
                static_instances: false,
            },
        );
        s.by_name.insert(class.name, cls);
        s.cache.clear();
    });
    // Categories that named the class before it was realized.
    realized_from_swift(0, cls)
}

/// Notes that the Swift runtime has initialized `cls`'s metadata itself.
pub(crate) fn mark_swift_initialized(cls: Class) {
    with(|s| s.swift_initialized.insert(cls));
}

/// Takes a realized image class's instance size from its class_ro again,
/// after the Swift runtime has laid the class out.
pub(crate) fn update_instance_size_from_ro(cls: Class) {
    // SAFETY: a realized image class: its data word points at its class_ro.
    let size = unsafe {
        let ro = mem::read::<u64>(cls + 32) & DATA_MASK;
        if ro == 0 {
            return;
        }
        mem::read::<u32>(ro + 8)
    };
    with(|s| {
        if let Some(info) = s.classes.get_mut(&cls) {
            if !info.meta && size > info.instance_size {
                info.instance_size = size;
            }
        }
    });
}

struct ImageClass {
    ro: u64,
    flags: u32,
    name: String,
    instance_start: u32,
    instance_size: u32,
    methods: HashMap<Sel, u64>,
    types: HashMap<Sel, u64>,
    ivar_offsets: Vec<u64>,
}

fn read_class(cls: Class, _meta: bool) -> Result<ImageClass> {
    // SAFETY: reading class metadata from a mapped image.
    unsafe {
        let ro = mem::read::<u64>(cls + 32) & DATA_MASK;
        if ro == 0 {
            return Err(Trap::Crash(format!("class at {cls:#x} has no data")));
        }
        let flags: u32 = mem::read(ro);
        let instance_start: u32 = mem::read(ro + 4);
        let instance_size: u32 = mem::read(ro + 8);
        let name = mem::cstr(mem::read(ro + 24));
        let mut methods = HashMap::new();
        let mut types = HashMap::new();
        read_methods(mem::read(ro + 32), &mut methods, &mut types);
        let mut ivar_offsets = Vec::new();
        let ivars: u64 = mem::read(ro + 48);
        if ivars != 0 {
            let entsize: u32 = mem::read(ivars);
            let count: u32 = mem::read(ivars + 4);
            for i in 0..count as u64 {
                let offset_ptr: u64 = mem::read(ivars + 8 + i * entsize as u64);
                if offset_ptr != 0 {
                    ivar_offsets.push(offset_ptr);
                }
            }
        }
        Ok(ImageClass {
            ro,
            flags,
            name,
            instance_start,
            instance_size,
            methods,
            types,
            ivar_offsets,
        })
    }
}

/// # Safety
/// `list` must be 0 or a method list in a mapped image.
unsafe fn read_methods(list: u64, out: &mut HashMap<Sel, u64>, types: &mut HashMap<Sel, u64>) {
    if list == 0 {
        return;
    }
    let flags: u32 = mem::read(list);
    let count: u32 = mem::read(list + 4);
    let entsize = (flags & 0xfffc) as u64;
    let relative = flags & 0x8000_0000 != 0;
    for i in 0..count as u64 {
        let e = list + 8 + i * entsize;
        let (name, ty, imp) = if relative {
            let name_ref = (e as i64 + mem::read::<i32>(e) as i64) as u64;
            let ty = (e as i64 + 4 + mem::read::<i32>(e + 4) as i64) as u64;
            let imp = (e as i64 + 8 + mem::read::<i32>(e + 8) as i64) as u64;
            (mem::cstr(mem::read::<u64>(name_ref)), ty, imp)
        } else {
            let e8: u64 = mem::read(e + 8);
            (mem::cstr(mem::read::<u64>(e)), e8, mem::read::<u64>(e + 16))
        };
        // Lists are searched front to back, so the first entry wins.
        let sel = sel(&name);
        if let std::collections::hash_map::Entry::Vacant(e) = out.entry(sel) {
            e.insert(imp);
            if ty != 0 {
                types.insert(sel, ty);
            }
        }
    }
}

fn attach_category(cat: u64) -> Result<()> {
    // SAFETY: reading a category structure from a mapped image.
    let cls: u64 = unsafe { mem::read(cat + 8) };
    let cls = with(|s| s.stub_classes.get(&cls).copied()).unwrap_or(cls);
    if cls != 0 && !with(|s| s.classes.contains_key(&cls)) {
        with(|s| s.pending_categories.entry(cls).or_default().push(cat));
        return Ok(());
    }
    attach_category_to(cat, cls)
}

/// Attaches the categories waiting on `cls`, which the Swift runtime has
/// just realized, and on `stub`, the stub its image had for it, if any.
pub(crate) fn realized_from_swift(stub: u64, cls: Class) -> Result<()> {
    let cats = with(|s| {
        let mut cats = s.pending_categories.remove(&cls).unwrap_or_default();
        if stub != 0 && stub != cls {
            s.stub_classes.insert(stub, cls);
            cats.extend(s.pending_categories.remove(&stub).unwrap_or_default());
        }
        cats
    });
    for cat in cats {
        attach_category_to(cat, cls)?;
    }
    Ok(())
}

fn attach_category_to(cat: u64, cls: Class) -> Result<()> {
    // SAFETY: reading a category structure from a mapped image.
    unsafe {
        if cls == 0 {
            return Ok(()); // weak-linked class that is missing
        }
        let mut instance = HashMap::new();
        let mut class = HashMap::new();
        let (mut instance_types, mut class_types) = (HashMap::new(), HashMap::new());
        read_methods(mem::read(cat + 16), &mut instance, &mut instance_types);
        read_methods(mem::read(cat + 24), &mut class, &mut class_types);
        let meta = metaclass_of(cls);
        with(|s| {
            // Category methods override the class's own.
            if let Some(info) = s.classes.get_mut(&cls) {
                info.methods.extend(instance);
                info.types.extend(instance_types);
            }
            if let Some(info) = s.classes.get_mut(&meta) {
                info.methods.extend(class);
                info.types.extend(class_types);
            }
            s.cache.clear();
        });
    }
    Ok(())
}

// ---- Objects ---------------------------------------------------------------

/// Allocates a zeroed instance of `cls`.
pub fn create_instance(cls: Class) -> Id {
    let obj = mem::alloc(instance_size(cls).max(8) as usize);
    // SAFETY: fresh allocation of at least 8 bytes.
    unsafe { mem::write(obj, cls) };
    obj
}

fn payload_slot(obj: Id) -> Option<u64> {
    (obj != 0 && has_payload(isa(obj))).then_some(obj + 8)
}

/// Runs `f` on `obj`'s payload of type `T`, creating a default one first if
/// it has none. Panics if `obj` has no payload slot. Must not call app code.
pub fn payload<T: Payload + Default, R>(obj: Id, f: impl FnOnce(&mut T) -> R) -> R {
    let slot =
        payload_slot(obj).unwrap_or_else(|| panic!("{} has no payload", class_name(isa(obj))));
    // SAFETY: the slot holds 0 or a pointer from Box::into_raw below, and the
    // runtime is single-threaded and does not hold payload borrows across
    // calls into app code.
    unsafe {
        let mut ptr: *mut Box<dyn Payload> = mem::read::<u64>(slot) as *mut _;
        if ptr.is_null() || (**ptr).as_any_mut().downcast_mut::<T>().is_none() {
            if !ptr.is_null() {
                drop(Box::from_raw(ptr));
            }
            ptr = Box::into_raw(Box::new(Box::new(T::default()) as Box<dyn Payload>));
            mem::write(slot, ptr as u64);
        }
        f((**ptr).as_any_mut().downcast_mut::<T>().unwrap())
    }
}

/// Like [`payload`], but returns `None` instead of creating one.
pub fn try_payload<T: Payload, R>(obj: Id, f: impl FnOnce(&mut T) -> R) -> Option<R> {
    let slot = payload_slot(obj)?;
    // SAFETY: as in `payload`.
    unsafe {
        let ptr: *mut Box<dyn Payload> = mem::read::<u64>(slot) as *mut _;
        if ptr.is_null() {
            return None;
        }
        (**ptr).as_any_mut().downcast_mut::<T>().map(f)
    }
}

fn take_payload(obj: Id) -> Option<Box<dyn Payload>> {
    let slot = payload_slot(obj)?;
    // SAFETY: as in `payload`.
    unsafe {
        let ptr: *mut Box<dyn Payload> = mem::read::<u64>(slot) as *mut _;
        mem::write(slot, 0u64);
        (!ptr.is_null()).then(|| *Box::from_raw(ptr))
    }
}

pub fn retain(obj: Id) -> Id {
    if crate::blocks::is_block(obj) {
        return crate::blocks::retain(obj);
    }
    if obj != 0 && swift_native(obj) {
        swift_retain(obj);
        return obj;
    }
    if obj != 0 && !is_class(obj) && !is_static(obj) {
        with(|s| *s.extra_retains.entry(obj).or_insert(0) += 1);
    }
    obj
}

/// Retains `obj` unless it is being deallocated, for loading a weak
/// reference. Returns 0 if it is.
pub(crate) fn retain_if_live(obj: Id) -> Id {
    if obj == 0 || crate::blocks::is_block(obj) || is_class(obj) || is_static(obj) {
        return retain(obj);
    }
    // A Swift object counts its own references, and `release` reaches that
    // count: retain it there too, unless its deinit has begun.
    if swift_native(obj) {
        if swift_deiniting(obj) {
            return 0;
        }
        swift_retain(obj);
        return obj;
    }
    with(|s| {
        if s.deallocating.contains(&obj) {
            0
        } else {
            *s.extra_retains.entry(obj).or_insert(0) += 1;
            obj
        }
    })
}

/// Whether `obj` is not being deallocated.
pub(crate) fn is_live(obj: Id) -> bool {
    read(|s| !s.deallocating.contains(&obj))
}

pub fn retain_count(obj: Id) -> u64 {
    1 + with(|s| s.extra_retains.get(&obj).copied().unwrap_or(0))
}

pub fn is_class(obj: Id) -> bool {
    with(|s| s.classes.contains_key(&obj))
}

/// Releases `obj`, deallocating it when the last reference goes.
pub fn release(m: &mut dyn Machine, obj: Id) -> Result<()> {
    if obj == 0 || is_class(obj) || is_static(obj) {
        return Ok(());
    }
    if crate::blocks::is_block(obj) {
        return crate::blocks::release(m, obj);
    }
    if swift_native(obj) {
        // The Swift runtime deinitializes the object when the count
        // reaches zero.
        let release = crate::libsystem::dyld::image_symbol("_swift_release").ok_or_else(|| {
            Trap::Crash("a Swift object was released without the Swift runtime loaded".into())
        })?;
        return m.call(release, &[obj], &[]);
    }
    let last = with(|s| match s.extra_retains.get_mut(&obj) {
        Some(n) if *n > 1 => {
            *n -= 1;
            false
        }
        Some(_) => {
            s.extra_retains.remove(&obj);
            false
        }
        None => s.deallocating.insert(obj),
    });
    if last {
        weak::clear(obj);
        send(m, obj, "dealloc", &[])?;
    }
    Ok(())
}

/// Whether `obj` is an instance of a Swift class that counts its own
/// references: one whose root is Swift's `SwiftObject` rather than
/// `NSObject`. On iOS, `SwiftObject` overrides `-retain` and `-release`,
/// so `objc_retain` and `objc_release` reach the Swift runtime's count;
/// the Swift runtime calls them for objects it can't tell are Swift ones
/// (`AnyObject` values, for example). The test is the Swift runtime's
/// own: the class's data word has the "is Swift" bit (2 on Apple
/// platforms) and its flags `UsesSwiftRefcounting` (2).
/// Whether `cls` was defined in Swift: its data word has the "is Swift"
/// bit (2 on Apple platforms).
pub(crate) fn is_swift_class(cls: Class) -> bool {
    // SAFETY: a class structure's data word.
    cls != 0 && unsafe { mem::read::<u64>(cls + 32) } & 2 != 0
}

fn swift_native(obj: Id) -> bool {
    let cls = isa(obj);
    if cls == 0 || is_class(obj) {
        return false;
    }
    // SAFETY: an object's class is a class structure, at least as large as
    // a Swift class's metadata up to its flags when its data word says it
    // is a Swift class.
    unsafe {
        let data: u64 = mem::read(cls + 32);
        data & 2 != 0 && mem::read::<u32>(cls + 40) & 2 != 0
    }
}

/// Where a Swift side table entry keeps its reference count word. The entry
/// is the object pointer, then the count, whose type (the count word plus
/// the weak count) is 16-byte aligned (`SideTableRefCountBits` is
/// `alignas(2 * sizeof(void *))` in the Swift runtime's `RefCount.h`), so
/// the count starts 16 bytes in, not 8.
const SIDE_TABLE_COUNT: u64 = 16;

/// Adds a strong reference to a Swift object, as `swift_retain` does:
/// the strong extra count is bits 33 to 62 of the object's reference
/// count word (or of its side table's, when bit 63 and bit 62 are set).
/// Immortal objects (bit 63 alone) are left alone.
fn swift_retain(obj: Id) {
    use std::sync::atomic::{AtomicU64, Ordering};
    const ONE: u64 = 1 << 33;
    const SLOW: u64 = 1 << 63;
    const SIDE_TABLE: u64 = 1 << 62;
    // SAFETY: a Swift object's second word is its reference count, which
    // is 8-aligned like the object.
    let word = unsafe { &*((obj + 8) as *const AtomicU64) };
    let bits = word.load(Ordering::Relaxed);
    if bits & SLOW == 0 {
        word.fetch_add(ONE, Ordering::Relaxed);
    } else if bits & SIDE_TABLE != 0 {
        let side = (bits & (SIDE_TABLE - 1)) << 3;
        // SAFETY: as above, for the side table entry's count.
        let side_word = unsafe { &*((side + SIDE_TABLE_COUNT) as *const AtomicU64) };
        side_word.fetch_add(ONE, Ordering::Relaxed);
    }
}

/// Whether a Swift object's deinit has begun: bit 32 of its reference
/// count word (or of its side table's).
fn swift_deiniting(obj: Id) -> bool {
    const DEINITING: u64 = 1 << 32;
    const SLOW: u64 = 1 << 63;
    const SIDE_TABLE: u64 = 1 << 62;
    // SAFETY: as in `swift_retain`.
    let bits: u64 = unsafe { mem::read(obj + 8) };
    if bits & SLOW == 0 {
        return bits & DEINITING != 0;
    }
    if bits & SIDE_TABLE == 0 {
        // Immortal.
        return false;
    }
    let side = (bits & (SIDE_TABLE - 1)) << 3;
    // SAFETY: as in `swift_retain`, for the side table entry's count.
    let side_bits: u64 = unsafe { mem::read(side + SIDE_TABLE_COUNT) };
    side_bits & DEINITING != 0
}

/// Objects in an app image (constant strings) are never freed.
fn is_static(obj: Id) -> bool {
    read(|s| {
        s.immortal.contains(&obj) || s.classes.get(&isa(obj)).is_some_and(|c| c.static_instances)
    })
}

/// Makes `obj` live for the whole run: retain and release do nothing.
pub fn make_immortal(obj: Id) -> Id {
    with(|s| s.immortal.insert(obj));
    obj
}

pub fn autorelease(obj: Id) -> Id {
    if obj != 0 {
        POOL.with(|p| p.borrow_mut().push(obj));
    }
    obj
}

pub fn pool_push() -> u64 {
    // Tokens are pool depths plus one, so they are never zero.
    POOL.with(|p| p.borrow().len() as u64 + 1)
}

pub fn pool_pop(m: &mut dyn Machine, token: u64) -> Result<()> {
    let depth = token.saturating_sub(1) as usize;
    loop {
        let next = POOL.with(|p| {
            let mut p = p.borrow_mut();
            if p.len() > depth {
                p.pop()
            } else {
                None
            }
        });
        match next {
            Some(obj) => release(m, obj)?,
            None => return Ok(()),
        }
    }
}

/// Runs the app's C++ ivar constructors (`.cxx_construct`) on a new
/// instance, superclasses first, as allocation does on iOS.
pub fn construct(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let construct = sel(".cxx_construct");
    let mut chain = Vec::new();
    let mut cls = isa(obj);
    while cls != 0 {
        let imp = read(|s| {
            s.classes
                .get(&cls)
                .and_then(|c| c.methods.get(&construct).copied())
        });
        chain.extend(imp);
        cls = superclass(cls);
    }
    for imp in chain.into_iter().rev() {
        m.call(imp, &[obj, construct], &[])?;
    }
    Ok(())
}

/// Allocates an instance of `cls` and runs its C++ ivar constructors.
pub fn alloc_instance(m: &mut dyn Machine, cls: Class) -> Result<Id> {
    let obj = create_instance(cls);
    construct(m, obj)?;
    Ok(obj)
}

/// Destroys `obj`: runs the app's C++/ARC ivar destructors, drops the
/// payload, frees the memory and releases what the payload referenced.
pub fn dispose(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let refs = destruct(m, obj)?;
    weak::clear(obj);
    with(|s| s.deallocating.remove(&obj));
    mem::free(obj);
    for r in refs {
        release(m, r)?;
    }
    Ok(())
}

/// Everything [`dispose`] does except freeing the memory and releasing the
/// payload's references, which it returns.
fn destruct(m: &mut dyn Machine, obj: Id) -> Result<Vec<Id>> {
    let destruct = sel(".cxx_destruct");
    let mut cls = isa(obj);
    while cls != 0 {
        let imp = with(|s| {
            s.classes
                .get(&cls)
                .and_then(|c| c.methods.get(&destruct).copied())
        });
        if let Some(imp) = imp {
            m.call(imp, &[obj, destruct], &[])?;
        }
        cls = superclass(cls);
    }
    let refs = take_payload(obj)
        .map(|p| p.references())
        .unwrap_or_default();
    crate::foundation::free_string_storage(obj);
    let props = crate::foundation::props::take(obj);
    let constraints = crate::uikit::autolayout::forget(obj);
    let actions = crate::uikit::controls::forget(obj);
    crate::uikit::gestures::forget(obj);
    let associated = with(|s| {
        s.extra_retains.remove(&obj);
        let keys: Vec<_> = s
            .associations
            .keys()
            .filter(|k| k.0 == obj)
            .copied()
            .collect();
        keys.into_iter()
            .filter_map(|k| s.associations.remove(&k))
            .filter_map(|(v, retained)| retained.then_some(v))
            .collect::<Vec<_>>()
    });
    Ok(refs
        .into_iter()
        .chain(props)
        .chain(constraints)
        .chain(actions)
        .chain(associated)
        .collect())
}

// ---- Messaging from the runtime ------------------------------------------

/// Sends `selector` to `recv` with integer arguments and returns `x0`.
pub fn send(m: &mut dyn Machine, recv: Id, selector: &str, args: &[u64]) -> Result<u64> {
    send_f(m, recv, selector, args, &[])
}

/// Sends `selector` with integer and floating-point arguments. Returns `x0`;
/// floating-point results are left in `d0`..`d3`.
pub fn send_f(
    m: &mut dyn Machine,
    recv: Id,
    selector: &str,
    args: &[u64],
    fargs: &[f64],
) -> Result<u64> {
    if recv == 0 {
        return Ok(0);
    }
    if let Some(cls) = needs_initialize(recv) {
        ensure_initialized(m, cls)?;
    }
    let sel = sel(selector);
    // What the class doesn't implement goes through objc_msgSend, which
    // forwards it as libobjc does (a proxy's forwardInvocation:) or raises.
    let imp = match lookup(isa(recv), sel) {
        Some(imp) => imp,
        None => msg_send_export(),
    };
    let mut x = vec![recv, sel];
    x.extend_from_slice(args);
    m.call(imp, &x, fargs)?;
    Ok(m.x(0))
}

fn msg_send_export() -> u64 {
    match crate::exports::lookup("_objc_msgSend") {
        Some(crate::exports::Export::Function(a)) => a,
        _ => unreachable!("objc_msgSend is exported"),
    }
}

/// Sends `selector` if `recv` implements it.
pub fn send_if_responds(
    m: &mut dyn Machine,
    recv: Id,
    selector: &str,
    args: &[u64],
) -> Result<Option<u64>> {
    if responds_to(recv, sel(selector)) {
        send(m, recv, selector, args).map(Some)
    } else {
        Ok(None)
    }
}

/// Like [`send_f`], but starts the method search at `cls` (a `super` send).
pub fn send_super(
    m: &mut dyn Machine,
    recv: Id,
    cls: Class,
    selector: &str,
    args: &[u64],
    fargs: &[f64],
) -> Result<u64> {
    let sel = sel(selector);
    let imp = lookup(cls, sel).ok_or_else(|| unrecognized(recv, sel))?;
    let mut x = vec![recv, sel];
    x.extend_from_slice(args);
    m.call(imp, &x, fargs)?;
    Ok(m.x(0))
}

pub fn class_of_metaclass(meta: Class) -> Class {
    with(|s| s.classes.get(&meta).map(|c| c.class)).unwrap_or(0)
}

// ---- libobjc entry points -----------------------------------------------

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// Whether `CERISE_TRACE_MESSAGES` asks for every message send on stderr
/// (a debugging aid).
fn trace_messages() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::host::switch("CERISE_TRACE_MESSAGES"))
}

/// The class to send `+initialize` to before `recv` gets a message, if
/// it hasn't had it: `recv` itself for a class, else its class.
fn needs_initialize(recv: Id) -> Option<Class> {
    let cls = isa(recv);
    with(|s| {
        let info = s.classes.get(&cls)?;
        let target = if info.meta { recv } else { cls };
        (!s.initialized.contains(&target)).then_some(target)
    })
}

/// class_ro's flag for a Swift class whose metadata the Swift runtime
/// must initialize (lay out) before the class is used, and where the
/// initializer's address sits after the ro's fields.
const RO_HAS_SWIFT_INITIALIZER: u32 = 1 << 6;
const RO_SWIFT_INITIALIZER: u64 = 72;

/// Calls a Swift class's metadata initializer, as the Objective-C runtime
/// does when it first realizes such a class: a class with a field of a
/// resilient type (an `IndexPath`, say) has its field offsets computed
/// there, and until then they are zero. Objective-C code that allocates
/// one directly (`[[VLCQueueViewController alloc] init...]`) would
/// otherwise store its properties at the wrong offsets. The initializer
/// realizes the class through `_objc_realizeClassFromSwift`.
fn swift_metadata_initializer(m: &mut dyn Machine, cls: Class) -> Result<()> {
    if cls == 0 || is_metaclass(cls) || !with(|s| s.classes.contains_key(&cls)) {
        return Ok(());
    }
    // SAFETY: a realized class's data word points at its class_ro; runtime
    // classes have one too, without the flag.
    let (flags, ro) = unsafe {
        let ro = mem::read::<u64>(cls + 32) & DATA_MASK;
        if ro == 0 {
            return Ok(());
        }
        (mem::read::<u32>(ro), ro)
    };
    if flags & RO_HAS_SWIFT_INITIALIZER == 0 || flags & RO_META != 0 {
        return Ok(());
    }
    if !with(|s| s.swift_initialized.insert(cls)) {
        return Ok(());
    }
    // SAFETY: the flag says the initializer follows the ro's fields.
    let init = unsafe { mem::read::<u64>(ro + RO_SWIFT_INITIALIZER) };
    if init != 0 {
        m.call(init, &[cls, 0], &[])?;
    }
    Ok(())
}

/// Runs `+initialize` for `cls` and its superclasses (superclasses first)
/// unless done, as the first message to a class does on iOS. Another
/// thread messaging the class meanwhile waits for it to finish.
pub fn ensure_initialized(m: &mut dyn Machine, cls: Class) -> Result<()> {
    if cls == 0 {
        return Ok(());
    }
    let me = std::thread::current().id();
    loop {
        let state = with(|s| {
            if s.initialized.contains(&cls) {
                Some(true)
            } else {
                match s.initializing.get(&cls) {
                    // Recursion on the initializing thread proceeds.
                    Some(&t) if t == me => Some(true),
                    Some(_) => Some(false),
                    None => {
                        s.initializing.insert(cls, me);
                        None
                    }
                }
            }
        });
        match state {
            Some(true) => return Ok(()),
            Some(false) => crate::sched::sleep(std::time::Duration::from_micros(50)),
            None => break,
        }
    }
    let result = (|| {
        ensure_initialized(m, superclass(cls))?;
        swift_metadata_initializer(m, cls)?;
        let token = pool_push();
        let r = send(m, cls, "initialize", &[]);
        pool_pop(m, token)?;
        r.map(|_| ())
    })();
    with(|s| {
        s.initializing.remove(&cls);
        s.initialized.insert(cls);
    });
    result
}

pub(crate) fn objc_msg_send(m: &mut dyn Machine) -> Result<()> {
    let recv = m.x(0);
    if recv == 0 {
        // Messages to nil return zero in every result register.
        m.set_x(0, 0);
        m.set_x(1, 0);
        for i in 0..4 {
            m.set_d(i, 0.0);
        }
        return Ok(());
    }
    if let Some(cls) = needs_initialize(recv) {
        // +initialize runs app code: keep the message's arguments.
        let x: Vec<u64> = (0..=8).map(|i| m.x(i)).collect();
        let d: Vec<f64> = (0..8).map(|i| m.d(i)).collect();
        ensure_initialized(m, cls)?;
        for (i, v) in x.into_iter().enumerate() {
            m.set_x(i, v);
        }
        for (i, v) in d.into_iter().enumerate() {
            m.set_d(i, v);
        }
    }
    let sel = m.x(1);
    if trace_messages() {
        let cls = isa(recv);
        let kind = if is_metaclass(cls) { '+' } else { '-' };
        crate::host::current().environment().log(&format!(
            "msg {:?} {kind}[{} {}]",
            std::thread::current().id(),
            class_name(cls),
            sel_name(sel)
        ));
    }
    match lookup(isa(recv), sel) {
        Some(imp) => {
            m.tail_call(imp);
            Ok(())
        }
        None => crate::foundation::invocation::forward(m, recv, sel),
    }
}

fn msg_send_super(m: &mut dyn Machine, from_superclass: bool) -> Result<()> {
    let sup = m.x(0);
    // SAFETY: x0 points at a `struct objc_super { id receiver; Class cls; }`.
    let (recv, cls) = unsafe { (mem::read::<u64>(sup), mem::read::<u64>(sup + 8)) };
    let start = if from_superclass {
        superclass(cls)
    } else {
        cls
    };
    let sel = m.x(1);
    let imp = lookup(start, sel).ok_or_else(|| unrecognized(recv, sel))?;
    m.set_x(0, recv);
    m.tail_call(imp);
    Ok(())
}

pub(crate) fn objc_msg_send_super(m: &mut dyn Machine) -> Result<()> {
    msg_send_super(m, false)
}

pub(crate) fn objc_msg_send_super2(m: &mut dyn Machine) -> Result<()> {
    msg_send_super(m, true)
}

pub(crate) fn objc_alloc(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let v = send(m, cls, "alloc", &[])?;
    ret(m, v)
}

pub(crate) fn objc_alloc_init(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let obj = send(m, cls, "alloc", &[])?;
    let v = send(m, obj, "init", &[])?;
    ret(m, v)
}

pub(crate) fn objc_opt_new(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    let v = send(m, cls, "new", &[])?;
    ret(m, v)
}

pub(crate) fn objc_opt_self(m: &mut dyn Machine) -> Result<()> {
    let v = m.x(0);
    ret(m, v)
}

pub(crate) fn objc_opt_class(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let v = if obj == 0 {
        0
    } else {
        send(m, obj, "class", &[])?
    };
    ret(m, v)
}

pub(crate) fn objc_opt_is_kind_of_class(m: &mut dyn Machine) -> Result<()> {
    let (obj, cls) = (m.x(0), m.x(1));
    let v = if obj == 0 {
        0
    } else {
        send(m, obj, "isKindOfClass:", &[cls])?
    };
    ret(m, v)
}

pub(crate) fn objc_opt_responds_to_selector(m: &mut dyn Machine) -> Result<()> {
    let (obj, s) = (m.x(0), m.x(1));
    let v = if obj == 0 {
        0
    } else {
        send(m, obj, "respondsToSelector:", &[s])?
    };
    ret(m, v)
}

pub(crate) fn objc_retain(m: &mut dyn Machine) -> Result<()> {
    let v = retain(m.x(0));
    ret(m, v)
}

pub(crate) fn objc_release(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    release(m, obj)
}

/// `objc_retain_xN` and `objc_release_xN` take the object in `xN` instead of
/// `x0`, which saves the compiler a `mov` at each call (objc4's `objc-abi.h`,
/// iOS 16 and later). Otherwise they're `objc_retain` and `objc_release`:
/// retain returns the object in `x0`.
macro_rules! register_variants {
    ($table:ident: $($reg:literal => $retain:ident, $release:ident;)*) => {
        $(
            pub(crate) fn $retain(m: &mut dyn Machine) -> Result<()> {
                let v = retain(m.x($reg));
                ret(m, v)
            }
            pub(crate) fn $release(m: &mut dyn Machine) -> Result<()> {
                let obj = m.x($reg);
                release(m, obj)
            }
        )*
        /// The register variants, by import name.
        pub(crate) const $table: &[(&str, cerise_abi::HostFn)] = &[
            $(
                (concat!("_objc_retain_x", $reg), $retain),
                (concat!("_objc_release_x", $reg), $release),
            )*
        ];
    };
}

register_variants! {
    RETAIN_RELEASE_REGISTER_VARIANTS:
    1 => objc_retain_x1, objc_release_x1;
    2 => objc_retain_x2, objc_release_x2;
    3 => objc_retain_x3, objc_release_x3;
    4 => objc_retain_x4, objc_release_x4;
    5 => objc_retain_x5, objc_release_x5;
    6 => objc_retain_x6, objc_release_x6;
    7 => objc_retain_x7, objc_release_x7;
    8 => objc_retain_x8, objc_release_x8;
    9 => objc_retain_x9, objc_release_x9;
    10 => objc_retain_x10, objc_release_x10;
    11 => objc_retain_x11, objc_release_x11;
    12 => objc_retain_x12, objc_release_x12;
    13 => objc_retain_x13, objc_release_x13;
    14 => objc_retain_x14, objc_release_x14;
    15 => objc_retain_x15, objc_release_x15;
    19 => objc_retain_x19, objc_release_x19;
    20 => objc_retain_x20, objc_release_x20;
    21 => objc_retain_x21, objc_release_x21;
    22 => objc_retain_x22, objc_release_x22;
    23 => objc_retain_x23, objc_release_x23;
    24 => objc_retain_x24, objc_release_x24;
    25 => objc_retain_x25, objc_release_x25;
    26 => objc_retain_x26, objc_release_x26;
    27 => objc_retain_x27, objc_release_x27;
    28 => objc_retain_x28, objc_release_x28;
}

pub(crate) fn objc_autorelease(m: &mut dyn Machine) -> Result<()> {
    let v = autorelease(m.x(0));
    ret(m, v)
}

pub(crate) fn objc_retain_autorelease(m: &mut dyn Machine) -> Result<()> {
    let v = autorelease(retain(m.x(0)));
    ret(m, v)
}

pub(crate) fn objc_pool_push(m: &mut dyn Machine) -> Result<()> {
    ret(m, pool_push())
}

pub(crate) fn objc_pool_pop(m: &mut dyn Machine) -> Result<()> {
    let token = m.x(0);
    pool_pop(m, token)
}

pub(crate) fn objc_store_strong(m: &mut dyn Machine) -> Result<()> {
    let (loc, obj) = (m.x(0), m.x(1));
    // SAFETY: x0 is the address of a strong object pointer.
    let old: u64 = unsafe { mem::read(loc) };
    if old == obj {
        return Ok(());
    }
    retain(obj);
    // SAFETY: as above.
    unsafe { mem::write(loc, obj) };
    release(m, old)
}

// Weak references: the runtime does not zero them yet; it treats them as
// unretained pointers. Good enough until an app depends on zeroing.
pub(crate) fn objc_retain_block(m: &mut dyn Machine) -> Result<()> {
    let b = m.x(0);
    let c = crate::blocks::copy(m, b)?;
    ret(m, c)
}

pub(crate) fn objc_get_property(m: &mut dyn Machine) -> Result<()> {
    // id objc_getProperty(id self, SEL _cmd, ptrdiff_t offset, BOOL atomic)
    let (obj, off) = (m.x(0), m.x(2));
    // SAFETY: the compiler passes the offset of an object ivar.
    let v: u64 = unsafe { mem::read(obj + off) };
    ret(m, autorelease(retain(v)))
}

fn set_property(m: &mut dyn Machine, copy: bool) -> Result<()> {
    // void objc_setProperty_*(id self, SEL _cmd, id newValue, ptrdiff_t offset)
    let (obj, value, off) = (m.x(0), m.x(2), m.x(3));
    let value = if copy && value != 0 {
        send(m, value, "copy", &[])?
    } else {
        retain(value)
    };
    // SAFETY: as in objc_get_property.
    let old: u64 = unsafe { mem::read(obj + off) };
    unsafe { mem::write(obj + off, value) };
    release(m, old)
}

pub(crate) fn objc_set_property(m: &mut dyn Machine) -> Result<()> {
    set_property(m, false)
}

pub(crate) fn objc_set_property_copy(m: &mut dyn Machine) -> Result<()> {
    set_property(m, true)
}

pub(crate) fn object_get_class(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    ret(m, if obj == 0 { 0 } else { isa(obj) })
}

fn leaked_name(cls: Class) -> u64 {
    // SAFETY: every class structure has a class_ro with a name.
    unsafe { mem::read::<u64>((mem::read::<u64>(cls + 32) & DATA_MASK) + 24) }
}

pub(crate) fn class_get_name(m: &mut dyn Machine) -> Result<()> {
    let cls = m.x(0);
    ret(m, if cls == 0 { 0 } else { leaked_name(cls) })
}

pub(crate) fn object_get_class_name(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    ret(m, if obj == 0 { 0 } else { leaked_name(isa(obj)) })
}

pub(crate) fn sel_get_name(m: &mut dyn Machine) -> Result<()> {
    let v = m.x(0);
    ret(m, v)
}

pub(crate) fn sel_register_name(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: x0 is a C string.
    let name = unsafe { mem::cstr(m.x(0)) };
    ret(m, sel(&name))
}

pub(crate) fn objc_enumeration_mutation(_: &mut dyn Machine) -> Result<()> {
    Err(Trap::Crash(
        "collection was mutated while being enumerated".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::{retain, retain_if_live, swift_deiniting, swift_mangled_name, swift_native};

    /// A Swift object (its class's data word has the "is Swift" bit and
    /// its flags UsesSwiftRefcounting) counts its references in its
    /// header, where retain adds to the strong extra count.
    #[test]
    fn swift_objects_count_their_own_references() {
        let class = [0, 0, 0, 0, 0x1000u64 | 2, 2, 0, 0];
        let mut object = [class.as_ptr() as u64, 0];
        let obj = object.as_mut_ptr() as u64;
        assert!(swift_native(obj));
        assert_eq!(retain(obj), obj);
        assert_eq!(object[1], 1 << 33);

        // An Objective-C class (no "is Swift" bit) is counted by cerise.
        let objc_class = [0, 0, 0, 0, 0x1000u64, 2, 0, 0];
        let objc_object = [objc_class.as_ptr() as u64, 0];
        assert!(!swift_native(objc_object.as_ptr() as u64));
    }

    /// Once a Swift object has weak references, its count lives in a side
    /// table entry: the object pointer, then the 16-byte-aligned count
    /// word and weak count. Retains land on that word, and the deinit flag
    /// is read from it.
    #[test]
    fn swift_side_table_counts_start_16_bytes_in() {
        #[repr(C, align(16))]
        struct Entry([u64; 4]);
        let class = [0, 0, 0, 0, 0x1000u64 | 2, 2, 0, 0];
        let mut entry = Entry([0; 4]);
        let side = entry.0.as_mut_ptr() as u64;
        let mut object = [class.as_ptr() as u64, (3 << 62) | (side >> 3)];
        let obj = object.as_mut_ptr() as u64;
        entry.0[0] = obj;
        assert_eq!(retain(obj), obj);
        assert_eq!(entry.0[2], 1 << 33);
        assert_eq!(entry.0[1], 0, "the padding after the object pointer");
        assert!(!swift_deiniting(obj));

        // SAFETY: the count word of `entry`, which outlives this write.
        unsafe { *(side as *mut u64).add(2) |= 1 << 32 };
        assert!(swift_deiniting(obj));
        assert_eq!(retain_if_live(obj), 0);
        assert_eq!(object[1], (3 << 62) | (side >> 3));
    }

    #[test]
    fn mangles_swift_class_names() {
        assert_eq!(
            swift_mangled_name("HelloSwift.SceneDelegate").as_deref(),
            Some("_TtC10HelloSwift13SceneDelegate")
        );
        assert_eq!(
            swift_mangled_name("M.Outer.Inner").as_deref(),
            Some("_TtCC1M5Outer5Inner")
        );
        assert_eq!(swift_mangled_name("UIView"), None);
    }
}
