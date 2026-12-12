//! What dyld answers at run time: the loaded images, their sections and
//! symbols (`dladdr`, `dlsym`, `getsectiondata`), image-load callbacks and
//! thread-local variables.
//!
//! The loader (pomme) maps the images and tells the runtime about each one
//! with [`add_image`], before any of their code runs.

use crate::process::RefCell;
use std::collections::HashMap;

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::mem;
use crate::objc::Section;

/// A mapped image, as the loader describes it.
#[derive(Debug, Clone)]
pub struct Image {
    /// The names the image can be opened by: its install name and its file
    /// path. The first is what `dladdr` reports.
    pub names: Vec<String>,
    /// Address of the Mach-O header.
    pub header: u64,
    /// How far the image moved from its preferred address.
    pub slide: u64,
    pub sections: Vec<Section>,
    /// Exported symbols (with their leading underscore) and addresses.
    pub exports: HashMap<String, u64>,
}

struct Entry {
    image: Image,
    /// One past the image's last mapped section.
    end: u64,
    /// `names[0]` as a C string.
    name: u64,
    /// The thread data key holding each thread's block of the image's
    /// thread-local variables, once one is used; 0 before.
    tlv_key: u64,
}

#[derive(Default)]
struct Registry {
    images: Vec<Entry>,
    error: Option<u64>,
}

thread_local! {
    /// This thread's block of thread-local variables for each image it has
    /// used one in: the image's address range, and the block.
    static TLV: std::cell::RefCell<Vec<(u64, u64, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
}

crate::process_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
    /// The handle `dlopen` returns for libraries cerise implements.
    static CERISE: u64 = mem::leak(16);
}

/// Maps an image from a file at run time (`dlopen` of an image that isn't
/// loaded yet) and returns its header, after telling the runtime about it
/// and running its initialisers. The loader (pomme) provides it.
pub type ImageLoader = dyn Fn(&mut dyn Machine, &str) -> Option<u64> + Send + Sync;

crate::process_local! {
    static LOADER: RefCell<Option<std::sync::Arc<ImageLoader>>> = RefCell::new(None);
}

/// Lets `dlopen` load images from files.
pub fn set_image_loader(loader: std::sync::Arc<ImageLoader>) {
    LOADER.with(|l| *l.borrow_mut() = Some(loader));
}

/// Tells the runtime about a mapped image.
pub fn add_image(image: Image) {
    let end = image
        .sections
        .iter()
        .map(|s| s.addr + s.size)
        .max()
        .unwrap_or(image.header)
        .max(image.header + 1);
    let name = mem::leak_cstr(image.names.first().map_or("", |s| s.as_str()));
    REGISTRY.with(|r| {
        r.borrow_mut().images.push(Entry {
            image,
            end,
            name,
            tlv_key: 0,
        })
    });
}

/// `addr` as `image+offset`, with the nearest export before it, for crash
/// reports.
pub fn symbolize(addr: u64) -> String {
    with(|r| {
        let Some(e) = r
            .images
            .iter()
            .find(|e| (e.image.header..e.end).contains(&addr))
        else {
            return format!("{addr:#x}");
        };
        let image = e
            .image
            .names
            .first()
            .and_then(|n| n.rsplit('/').next())
            .unwrap_or("?");
        match e
            .image
            .exports
            .iter()
            .filter(|&(_, &a)| a <= addr)
            .max_by_key(|&(_, &a)| a)
        {
            Some((name, &a)) => format!(
                "{image}+{:#x} ({name}+{:#x})",
                addr - e.image.header,
                addr - a
            ),
            None => format!("{image}+{:#x}", addr - e.image.header),
        }
    })
}

pub(super) fn reset() {
    REGISTRY.with(|r| *r.borrow_mut() = Registry::default());
}

fn with<R>(f: impl FnOnce(&mut Registry) -> R) -> R {
    REGISTRY.with(|r| f(&mut r.borrow_mut()))
}

pub(super) fn functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_dlopen", dlopen),
        ("_dlclose", |m| ret(m, 0)),
        ("_dlsym", dlsym),
        ("_dlerror", dlerror),
        ("_dladdr", dladdr),
        ("_getsectiondata", getsectiondata),
        ("__dyld_image_count", |m| {
            ret(m, with(|r| r.images.len() as u64))
        }),
        ("__dyld_get_image_header", |m| {
            let i = m.x(0) as usize;
            ret(m, with(|r| r.images.get(i).map_or(0, |e| e.image.header)))
        }),
        ("__dyld_get_image_name", |m| {
            let i = m.x(0) as usize;
            ret(m, with(|r| r.images.get(i).map_or(0, |e| e.name)))
        }),
        ("__dyld_get_image_vmaddr_slide", |m| {
            let i = m.x(0) as usize;
            ret(m, with(|r| r.images.get(i).map_or(0, |e| e.image.slide)))
        }),
        ("__dyld_register_func_for_add_image", register_add_image),
        ("__dyld_register_func_for_remove_image", |_| Ok(())),
        ("__dyld_find_unwind_sections", find_unwind_sections),
        ("_objc_addLoadImageFunc", add_load_image_func),
        ("__tlv_atexit", |_| Ok(())),
    ]
}

const RTLD_NEXT: u64 = -1i64 as u64;
const RTLD_DEFAULT: u64 = -2i64 as u64;
const RTLD_SELF: u64 = -3i64 as u64;
const RTLD_MAIN_ONLY: u64 = -5i64 as u64;

fn set_error(message: &str) {
    let p = mem::leak_cstr(message);
    with(|r| r.error = Some(p));
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The bundle file a path relative to the app names. Apps (and Dart's
/// native assets) open their frameworks by `@rpath`, which for an iOS app
/// is `@executable_path/Frameworks`.
fn resolve(path: &str) -> String {
    let bundle = || crate::env::with(|e| e.bundle_path.clone());
    let rest = path
        .strip_prefix("@executable_path/")
        .or_else(|| path.strip_prefix("@loader_path/"));
    if let Some(rest) = rest {
        return bundle().join(rest).display().to_string();
    }
    // `@rpath/…`, and a relative path such as `Foo.framework/Foo`, which
    // dyld looks for along the app's run paths before the working
    // directory.
    let relative = path
        .strip_prefix("@rpath/")
        .or_else(|| (!path.starts_with('/') && !path.starts_with('@')).then_some(path));
    if let Some(rest) = relative {
        let b = bundle();
        let candidates = [b.join("Frameworks").join(rest), b.join(rest)];
        if let Some(found) = candidates
            .iter()
            .find(|c| crate::host::files::is_file(c.as_ref()))
        {
            return found.display().to_string();
        }
        if !path.starts_with('@') {
            return super::cwd::absolute(path);
        }
    }
    path.to_owned()
}

fn dlopen(m: &mut dyn Machine) -> Result<()> {
    let p = m.x(0);
    if p == 0 {
        return ret(m, RTLD_DEFAULT);
    }
    // SAFETY: a C string.
    let path = resolve(&unsafe { mem::cstr(p) });
    let found = with(|r| {
        r.images
            .iter()
            .find(|e| {
                e.image
                    .names
                    .iter()
                    .any(|n| *n == path || file_name(n) == file_name(&path))
            })
            .map(|e| e.image.header)
    });
    let handle = match found {
        Some(h) => h,
        // Libraries cerise implements as host code (but not Swift's, which
        // are real images when present).
        None if (path.starts_with("/usr/lib/") && !path.starts_with("/usr/lib/swift/"))
            || path.starts_with("/System/Library/") =>
        {
            CERISE.with(|c| *c)
        }
        None => {
            let loader = LOADER.with(|l| l.borrow().clone());
            let loaded = match loader {
                Some(load) if crate::host::files::is_file(path.as_ref()) => load(m, &path),
                _ => None,
            };
            loaded.unwrap_or_else(|| {
                set_error(&format!("dlopen({path}): image not found"));
                0
            })
        }
    };
    ret(m, handle)
}

/// The address of an exported symbol (with its leading underscore) in a
/// loaded image, for calling app-side libraries such as libc++abi.
pub fn image_symbol(symbol: &str) -> Option<u64> {
    with(|r| {
        r.images
            .iter()
            .find_map(|e| e.image.exports.get(symbol).copied())
    })
}

fn dlsym(m: &mut dyn Machine) -> Result<()> {
    let handle = m.x(0);
    // SAFETY: a C string.
    let symbol = format!("_{}", unsafe { mem::cstr(m.x(1)) });
    let everywhere = matches!(
        handle,
        RTLD_NEXT | RTLD_DEFAULT | RTLD_SELF | RTLD_MAIN_ONLY
    );
    let in_images = with(|r| {
        r.images
            .iter()
            .filter(|e| everywhere || e.image.header == handle)
            .find_map(|e| e.image.exports.get(&symbol).copied())
    });
    // Then what cerise implements as host code.
    let addr = in_images.or_else(|| crate::exports::lookup(&symbol).map(|e| e.address()));
    if addr.is_none() {
        set_error(&format!("dlsym: symbol not found: {}", &symbol[1..]));
    }
    ret(m, addr.unwrap_or(0))
}

fn dlerror(m: &mut dyn Machine) -> Result<()> {
    let e = with(|r| r.error.take());
    ret(m, e.unwrap_or(0))
}

/// The file path of the image containing `addr`, if one does.
pub fn image_path_containing(addr: u64) -> Option<String> {
    with(|r| {
        r.images
            .iter()
            .find(|e| (e.image.header..e.end).contains(&addr))
            .and_then(|e| e.image.names.last().cloned())
    })
}

fn dladdr(m: &mut dyn Machine) -> Result<()> {
    // int dladdr(const void *addr, Dl_info *info)
    // Dl_info { const char *dli_fname; void *dli_fbase; const char *dli_sname; void *dli_saddr; }
    let (addr, info) = (m.x(0), m.x(1));
    let found = with(|r| {
        r.images
            .iter()
            .find(|e| (e.image.header..e.end).contains(&addr))
            .map(|e| {
                let symbol = e
                    .image
                    .exports
                    .iter()
                    .filter(|(_, &a)| a <= addr)
                    .max_by_key(|(_, &a)| a)
                    .map(|(n, &a)| (n.clone(), a));
                (e.name, e.image.header, symbol)
            })
    });
    let Some((name, header, symbol)) = found else {
        return ret(m, 0);
    };
    let (sname, saddr) = match symbol {
        Some((n, a)) => (mem::leak_cstr(n.strip_prefix('_').unwrap_or(&n)), a),
        None => (0, 0),
    };
    // SAFETY: the caller passes a `Dl_info` to fill in.
    unsafe {
        mem::write(info, name);
        mem::write(info + 8, header);
        mem::write(info + 16, sname);
        mem::write(info + 24, saddr);
    }
    ret(m, 1)
}

fn getsectiondata(m: &mut dyn Machine) -> Result<()> {
    // uint8_t *getsectiondata(const struct mach_header_64 *mh, const char *segname,
    //                         const char *sectname, unsigned long *size)
    let (header, size_out) = (m.x(0), m.x(3));
    // SAFETY: C strings.
    let (segment, section) = unsafe { (mem::cstr(m.x(1)), mem::cstr(m.x(2))) };
    let found = with(|r| {
        r.images
            .iter()
            .find(|e| e.image.header == header)
            .and_then(|e| {
                e.image
                    .sections
                    .iter()
                    .find(|s| s.segment == segment && s.name == section)
                    .map(|s| (s.addr, s.size))
            })
    });
    let (addr, size) = found.unwrap_or((0, 0));
    if size_out != 0 {
        // SAFETY: the caller passes an `unsigned long` to fill in.
        unsafe { mem::write(size_out, size) };
    }
    ret(m, addr)
}

/// `_dyld_find_unwind_sections(void *addr, struct dyld_unwind_sections *info)`:
/// the unwind tables of the image holding `addr`, for libunwind. The
/// structure is `{ mh, dwarf_section, dwarf_section_length,
/// compact_unwind_section, compact_unwind_section_length }`.
fn find_unwind_sections(m: &mut dyn Machine) -> Result<()> {
    let (addr, info) = (m.x(0), m.x(1));
    let found = with(|r| {
        let e = r
            .images
            .iter()
            .find(|e| (e.image.header..e.end).contains(&addr))?;
        let section = |name: &str| {
            e.image
                .sections
                .iter()
                .find(|s| s.segment == "__TEXT" && s.name == name)
                .map_or((0, 0), |s| (s.addr, s.size))
        };
        Some((
            e.image.header,
            section("__eh_frame"),
            section("__unwind_info"),
        ))
    });
    let Some((header, dwarf, compact)) = found else {
        return ret(m, 0);
    };
    // SAFETY: the caller passes the structure to fill in.
    unsafe {
        mem::write(info, header);
        mem::write(info + 8, dwarf.0);
        mem::write(info + 16, dwarf.1);
        mem::write(info + 24, compact.0);
        mem::write(info + 32, compact.1);
    }
    ret(m, 1)
}

fn headers() -> Vec<(u64, u64)> {
    with(|r| {
        r.images
            .iter()
            .map(|e| (e.image.header, e.image.slide))
            .collect()
    })
}

/// `objc_addLoadImageFunc(void (*func)(const struct mach_header *))`: calls
/// `func` for every image. All images are registered before any code runs,
/// so there are none to report later.
fn add_load_image_func(m: &mut dyn Machine) -> Result<()> {
    let func = m.x(0);
    for (header, _) in headers() {
        m.call(func, &[header], &[])?;
    }
    Ok(())
}

/// `_dyld_register_func_for_add_image(void (*func)(const struct mach_header *, intptr_t slide))`.
fn register_add_image(m: &mut dyn Machine) -> Result<()> {
    let func = m.x(0);
    for (header, slide) in headers() {
        m.call(func, &[header, slide], &[])?;
    }
    Ok(())
}

/// The slow path of the thunk of every thread-local variable descriptor
/// (`{ thunk, key, offset }`, see `fast.rs`): returns the variable's
/// address in `x0`, leaving every other register alone. Each thread has
/// its own block of an image's variables, set up from the image's
/// `__thread_data` template on the thread's first use. The block goes in
/// the thread data slot of the image's key, and the key in the
/// descriptor, so later reads find it without calling the runtime.
pub(super) fn tlv_bootstrap(m: &mut dyn Machine) -> Result<()> {
    let descriptor = m.x(0);
    // SAFETY: the caller passes its descriptor.
    let offset: u64 = unsafe { mem::read(descriptor + 16) };
    let key = with(|r| {
        let e = r
            .images
            .iter_mut()
            .find(|e| (e.image.header..e.end).contains(&descriptor))?;
        if e.tlv_key == 0 {
            e.tlv_key = super::thread::new_key();
        }
        Some(e.tlv_key)
    });
    let slot = key.and_then(super::thread::thread_slot);
    // SAFETY: the slot is inside the thread's data array.
    let cached = slot.map_or(0, |p| unsafe { mem::read::<u64>(p) });
    let block = if cached != 0 {
        cached
    } else {
        // Without a slot (a thread data array too short for the key), the
        // block is found again in this thread's own list each time.
        let known = TLV.with(|t| {
            t.borrow()
                .iter()
                .find(|&&(start, end, _)| (start..end).contains(&descriptor))
                .map(|&(_, _, block)| block)
        });
        match known {
            Some(b) => b,
            None => new_tlv_block(descriptor).ok_or_else(|| {
                cerise_abi::Trap::Crash(format!(
                    "thread-local variable {descriptor:#x} is in no loaded image"
                ))
            })?,
        }
    };
    if let (Some(key), Some(p)) = (key, slot) {
        // SAFETY: as above, and the descriptor is the image's writable data.
        unsafe {
            mem::write(p, block);
            (*((descriptor + 8) as *const std::sync::atomic::AtomicU64))
                .store(key, std::sync::atomic::Ordering::Release);
        }
    }
    ret(m, block + offset)
}

/// Sets up this thread's block of the variables of the image holding
/// `descriptor`, from the image's `__thread_data` template.
fn new_tlv_block(descriptor: u64) -> Option<u64> {
    let (header, end, data, bss) = with(|r| {
        r.images
            .iter()
            .find(|e| (e.image.header..e.end).contains(&descriptor))
            .map(|e| {
                let section = |name: &str| {
                    e.image
                        .sections
                        .iter()
                        .find(|s| s.name == name)
                        .map(|s| (s.addr, s.size))
                };
                (
                    e.image.header,
                    e.end,
                    section("__thread_data"),
                    section("__thread_bss"),
                )
            })
    })?;
    let start = data.or(bss).map_or(0, |s| s.0);
    let stop = [data, bss]
        .iter()
        .flatten()
        .map(|s| s.0 + s.1)
        .max()
        .unwrap_or(start);
    // Zeroed, so `__thread_bss` starts out zero.
    let block = mem::alloc((stop - start) as usize + 16);
    if let Some((addr, size)) = data {
        // SAFETY: the template is mapped; the block has room for it.
        unsafe {
            std::ptr::copy_nonoverlapping(
                addr as *const u8,
                (block + addr - start) as *mut u8,
                size as usize,
            )
        };
    }
    TLV.with(|t| t.borrow_mut().push((header, end, block)));
    Some(block)
}
