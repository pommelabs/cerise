//! Small Foundation classes: NSCache, NSUUID and NSFileManager, plus a few
//! NSBundle and NSURLProtocol class methods.

use cerise_abi::{HostFn, Machine, Result};

use super::{props, string, string_value};
use crate::objc::{self, Class, Id, Payload};

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

// ---- NSCache ----------------------------------------------------------------------

/// The cache's dictionary, made on first use.
fn cache_dict(m: &mut dyn Machine, obj: Id) -> Result<Id> {
    let d = props::get(obj, "_dict");
    if d != 0 {
        return Ok(d);
    }
    let cls = objc::class_named("NSMutableDictionary").unwrap_or(0);
    let d = objc::send(m, cls, "new", &[])?;
    props::set_object(m, obj, "_dict", d)?;
    objc::release(m, d)?;
    Ok(d)
}

/// Forwards the message to the cache's dictionary as `sel`, with the
/// receiver's arguments from x2 on.
fn forward(m: &mut dyn Machine, sel: &str, nargs: usize) -> Result<()> {
    let obj = m.x(0);
    let args: Vec<u64> = (0..nargs).map(|i| m.x(2 + i)).collect();
    let d = cache_dict(m, obj)?;
    let v = objc::send(m, d, sel, &args)?;
    ret(m, v)
}

fn setup_cache(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let cls = define_class("NSCache", Some(nsobject), true);
    props::copies(cls, &["name"]);
    props::objects(cls, &["delegate"]);
    props::scalars(
        cls,
        &[
            ("countLimit", 0),
            ("totalCostLimit", 0),
            ("evictsObjectsWithDiscardedContent", 1),
        ],
    );
    for (sel, f) in [
        (
            "objectForKey:",
            (|m: &mut dyn Machine| forward(m, "objectForKey:", 1)) as HostFn,
        ),
        ("setObject:forKey:", |m| {
            if m.x(2) == 0 {
                return Ok(());
            }
            forward(m, "setObject:forKey:", 2)
        }),
        ("setObject:forKey:cost:", |m| {
            if m.x(2) == 0 {
                return Ok(());
            }
            forward(m, "setObject:forKey:", 2)
        }),
        ("removeObjectForKey:", |m| {
            forward(m, "removeObjectForKey:", 1)
        }),
        ("removeAllObjects", |m| forward(m, "removeAllObjects", 0)),
    ] {
        im(cls, sel, f);
    }
}

// ---- NSUUID -----------------------------------------------------------------------

#[derive(Default)]
struct Uuid([u8; 16]);

impl Payload for Uuid {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn random_uuid() -> [u8; 16] {
    let (a, b) = (
        crate::libsystem::process::random(),
        crate::libsystem::process::random(),
    );
    let mut u = [0u8; 16];
    u[..8].copy_from_slice(&a.to_le_bytes());
    u[8..].copy_from_slice(&b.to_le_bytes());
    // Version 4, RFC 4122 variant.
    u[6] = (u[6] & 0x0f) | 0x40;
    u[8] = (u[8] & 0x3f) | 0x80;
    u
}

fn format_uuid(u: &[u8; 16]) -> String {
    let h: Vec<String> = u.iter().map(|b| format!("{b:02X}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        h[0..4].concat(),
        h[4..6].concat(),
        h[6..8].concat(),
        h[8..10].concat(),
        h[10..16].concat()
    )
}

fn parse_uuid(s: &str) -> Option<[u8; 16]> {
    let hex: String = s.chars().filter(|&c| c != '-').collect();
    if hex.len() != 32 || s.len() != 36 {
        return None;
    }
    let mut u = [0u8; 16];
    for (i, b) in u.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(u)
}

fn uuid_of(obj: Id) -> [u8; 16] {
    objc::try_payload(obj, |u: &mut Uuid| u.0).unwrap_or_default()
}

fn set_uuid(obj: Id, v: [u8; 16]) {
    objc::payload(obj, |u: &mut Uuid| u.0 = v);
}

fn setup_uuid(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSUUID", Some(nsobject), true);
    cm(cls, "UUID", |m| {
        let cls = m.x(0);
        let obj = objc::send(m, cls, "new", &[])?;
        ret(m, objc::autorelease(obj))
    });
    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                set_uuid(obj, random_uuid());
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithUUIDString:", |m| {
            let obj = m.x(0);
            match string_value(m.x(2)).as_deref().and_then(parse_uuid) {
                Some(u) => {
                    set_uuid(obj, u);
                    ret(m, obj)
                }
                None => {
                    objc::release(m, obj)?;
                    ret(m, 0)
                }
            }
        }),
        ("initWithUUIDBytes:", |m| {
            let (obj, p) = (m.x(0), m.x(2));
            let mut u = [0u8; 16];
            if p != 0 {
                for (i, b) in u.iter_mut().enumerate() {
                    // SAFETY: the caller passes 16 bytes.
                    *b = unsafe { crate::mem::read::<u8>(p + i as u64) };
                }
            }
            set_uuid(obj, u);
            ret(m, obj)
        }),
        ("getUUIDBytes:", |m| {
            let (obj, p) = (m.x(0), m.x(2));
            if p != 0 {
                for (i, b) in uuid_of(obj).iter().enumerate() {
                    // SAFETY: the caller passes room for 16 bytes.
                    unsafe { crate::mem::write(p + i as u64, *b) };
                }
            }
            Ok(())
        }),
        ("UUIDString", |m| {
            let s = format_uuid(&uuid_of(m.x(0)));
            ret(m, string(&s))
        }),
        ("description", |m| {
            let s = format_uuid(&uuid_of(m.x(0)));
            ret(m, string(&s))
        }),
        ("isEqual:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            let v = b != 0 && objc::is_kind_of(b, "NSUUID") && uuid_of(a) == uuid_of(b);
            ret(m, v as u64)
        }),
        ("hash", |m| {
            let u = uuid_of(m.x(0));
            let v = u64::from_le_bytes(u[..8].try_into().unwrap_or_default());
            ret(m, v)
        }),
        ("copyWithZone:", |m| {
            let v = objc::retain(m.x(0));
            ret(m, v)
        }),
    ] {
        im(cls, sel, f);
    }
}

// ---- NSFileManager -----------------------------------------------------------------

crate::process_local! {
    static DEFAULT_MANAGER: crate::process::Cell<Id> = const { crate::process::Cell::new(0) };
}

fn path_arg(m: &dyn Machine, i: usize) -> Option<String> {
    string_value(m.x(i))
}

// NSDirectoryEnumerationOptions.
const SKIPS_SUBDIRECTORY_DESCENDANTS: u64 = 1 << 0;
const SKIPS_PACKAGE_DESCENDANTS: u64 = 1 << 1;
const SKIPS_HIDDEN_FILES: u64 = 1 << 2;
const INCLUDES_DIRECTORIES_POST_ORDER: u64 = 1 << 3;
const PRODUCES_RELATIVE_PATH_URLS: u64 = 1 << 4;

/// One item a directory enumerator returns.
#[derive(Clone, Debug, PartialEq)]
struct Walked {
    path: String,
    /// Its path under the root.
    relative: String,
    /// How deep it is: 1 for the root's own entries.
    level: u64,
    is_dir: bool,
    /// A directory returned again after its contents.
    post_order: bool,
}

/// The entries under `root`, depth first in name order, as a directory
/// enumerator lists them with `options`.
fn walk(root: &str, options: u64) -> Vec<Walked> {
    fn visit(dir: &std::path::Path, rel: &str, level: u64, options: u64, out: &mut Vec<Walked>) {
        let Ok(rd) = crate::host::files().read_dir(dir) else {
            return;
        };
        let mut names: Vec<String> = rd.into_iter().map(|e| e.name).collect();
        names.sort();
        for name in names {
            if options & SKIPS_HIDDEN_FILES != 0 && name.starts_with('.') {
                continue;
            }
            let p = crate::host::names::join(dir, &name);
            let relative = if rel.is_empty() {
                name.clone()
            } else {
                format!("{rel}/{name}")
            };
            let is_dir = crate::host::files::is_dir(&p);
            let entry = Walked {
                path: p.display().to_string(),
                relative,
                level,
                is_dir,
                post_order: false,
            };
            out.push(entry.clone());
            let package = p
                .extension()
                .is_some_and(|e| ["app", "framework", "bundle"].contains(&&*e.to_string_lossy()));
            if is_dir
                && options & SKIPS_SUBDIRECTORY_DESCENDANTS == 0
                && !(options & SKIPS_PACKAGE_DESCENDANTS != 0 && package)
            {
                visit(&p, &entry.relative, level + 1, options, out);
                if options & INCLUDES_DIRECTORIES_POST_ORDER != 0 {
                    out.push(Walked {
                        post_order: true,
                        ..entry
                    });
                }
            }
        }
    }
    let mut out = Vec::new();
    visit(std::path::Path::new(root), "", 1, options, &mut out);
    out
}

/// An NSDirectoryEnumerator's entries, the objects it returns for them
/// (paths or URLs, retained) and where it is.
#[derive(Default)]
struct DirEnumData {
    entries: Vec<Walked>,
    objects: Vec<Id>,
    next: usize,
    /// The entry last returned.
    current: Option<usize>,
}

impl Payload for DirEnumData {
    fn references(&self) -> Vec<Id> {
        self.objects.clone()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// An autoreleased NSDirectoryEnumerator over `entries`, returning
/// `objects`, one for each.
fn directory_enumerator(entries: Vec<Walked>, objects: Vec<Id>) -> Id {
    let cls = objc::class_named("NSDirectoryEnumerator").expect("NSDirectoryEnumerator is set up");
    let obj = objc::create_instance(cls);
    for &o in &objects {
        objc::retain(o);
    }
    objc::payload(obj, |d: &mut DirEnumData| {
        d.entries = entries;
        d.objects = objects;
    });
    objc::autorelease(obj)
}

/// Moves to the next entry: its object, or 0 at the end.
fn directory_next(obj: Id) -> Id {
    objc::try_payload(obj, |d: &mut DirEnumData| {
        let i = d.next;
        if i >= d.objects.len() {
            d.current = None;
            return 0;
        }
        d.next += 1;
        d.current = Some(i);
        d.objects[i]
    })
    .unwrap_or(0)
}

fn directory_current(obj: Id) -> Option<Walked> {
    objc::try_payload(obj, |d: &mut DirEnumData| {
        d.current.map(|i| d.entries[i].clone())
    })
    .flatten()
}

fn setup_directory_enumerator() {
    use objc::{add_method as im, define_class};
    let superclass = objc::class_named("NSEnumerator");
    let cls = define_class("NSDirectoryEnumerator", superclass, true);
    im(cls, "nextObject", |m| {
        let v = directory_next(m.x(0));
        ret(m, v)
    });
    im(cls, "allObjects", |m| {
        let obj = m.x(0);
        let mut rest = Vec::new();
        loop {
            let v = directory_next(obj);
            if v == 0 {
                break;
            }
            rest.push(v);
        }
        ret(m, super::collections::array(&rest))
    });
    // One object at a time, so that `level` and
    // `isEnumeratingDirectoryPostOrder` describe the object just returned.
    im(cls, "countByEnumeratingWithState:objects:count:", |m| {
        let (obj, state, buffer, capacity) = (m.x(0), m.x(2), m.x(3), m.x(4));
        let v = if capacity == 0 {
            0
        } else {
            directory_next(obj)
        };
        // SAFETY: x2 points at an NSFastEnumerationState and x3 at room
        // for x4 objects.
        unsafe {
            if v != 0 {
                crate::mem::write(buffer, v);
            }
            crate::mem::write(state, 1u64);
            crate::mem::write(state + 8, buffer);
            crate::mem::write(state + 16, state + 24);
        }
        ret(m, (v != 0) as u64)
    });
    im(cls, "isEnumeratingDirectoryPostOrder", |m| {
        let v = directory_current(m.x(0)).is_some_and(|e| e.post_order);
        ret(m, v as u64)
    });
    im(cls, "level", |m| {
        let v = directory_current(m.x(0)).map_or(0, |e| e.level);
        ret(m, v)
    });
    // Skips what's under the directory just returned.
    im(cls, "skipDescendants", |m| {
        objc::try_payload(m.x(0), |d: &mut DirEnumData| {
            let Some(cur) = d.current.map(|i| d.entries[i].clone()) else {
                return;
            };
            if !cur.is_dir || cur.post_order {
                return;
            }
            let prefix = format!("{}/", cur.relative);
            while d.next < d.entries.len() {
                let e = &d.entries[d.next];
                let under = e.relative.starts_with(&prefix);
                let own_post = e.post_order && e.relative == cur.relative;
                if !(under || own_post) {
                    break;
                }
                d.next += 1;
            }
        });
        Ok(())
    });
    im(cls, "skipDescendents", |m| {
        let obj = m.x(0);
        objc::send(m, obj, "skipDescendants", &[])?;
        Ok(())
    });
    for sel in ["fileAttributes", "directoryAttributes"] {
        im(cls, sel, |m| {
            let obj = m.x(0);
            let Some(e) = directory_current(obj) else {
                return ret(m, 0);
            };
            let fm = objc::class_named("NSFileManager").unwrap_or(0);
            let fm = objc::send(m, fm, "defaultManager", &[])?;
            let path = string(&e.path);
            let v = objc::send(m, fm, "attributesOfItemAtPath:error:", &[path, 0])?;
            ret(m, v)
        });
    }
}

fn setup_file_manager(nsobject: Class) {
    use crate::host::files::Kind;
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSFileManager", Some(nsobject), true);
    props::objects(cls, &["delegate"]);
    cm(cls, "defaultManager", |m| {
        let existing = DEFAULT_MANAGER.with(|c| c.get());
        if existing != 0 {
            return ret(m, existing);
        }
        let cls = m.x(0);
        let obj = objc::make_immortal(objc::send(m, cls, "new", &[])?);
        DEFAULT_MANAGER.with(|c| c.set(obj));
        ret(m, obj)
    });
    for (sel, f) in [
        (
            "fileExistsAtPath:",
            (|m: &mut dyn Machine| {
                let v = path_arg(m, 2).is_some_and(|p| crate::host::files::exists(p.as_ref()));
                ret(m, v as u64)
            }) as HostFn,
        ),
        ("fileExistsAtPath:isDirectory:", |m| {
            let (p, out) = (path_arg(m, 2), m.x(3));
            let meta = p.and_then(|p| crate::host::files().stat(p.as_ref()).ok());
            if let (Some(md), true) = (&meta, out != 0) {
                // SAFETY: a `BOOL *`.
                unsafe { crate::mem::write(out, (md.kind == Kind::Directory) as u8) };
            }
            ret(m, meta.is_some() as u64)
        }),
        // The file's name: there is no Finder setting here that hides
        // extensions, and no localized folder names.
        ("displayNameAtPath:", |m| {
            let name = path_arg(m, 2)
                .map(|p| {
                    let t = p.trim_end_matches('/');
                    t.rsplit('/').next().unwrap_or(t).to_string()
                })
                .unwrap_or_default();
            ret(m, super::string(&name))
        }),
        ("isReadableFileAtPath:", |m| {
            let v = path_arg(m, 2).is_some_and(|p| crate::host::files::exists(p.as_ref()));
            ret(m, v as u64)
        }),
        ("contentsAtPath:", |m| {
            let v = path_arg(m, 2).and_then(|p| crate::host::files().read(p.as_ref()).ok());
            let d = v.map(|b| super::data::data(&b)).unwrap_or(0);
            ret(m, d)
        }),
        ("createFileAtPath:contents:attributes:", |m| {
            let (p, contents) = (path_arg(m, 2), m.x(3));
            let bytes = if contents == 0 {
                Vec::new()
            } else {
                super::data::bytes(m, contents)?
            };
            let ok = p.is_some_and(|p| crate::host::files().write(p.as_ref(), &bytes).is_ok());
            ret(m, ok as u64)
        }),
        (
            "createDirectoryAtPath:withIntermediateDirectories:attributes:error:",
            |m| {
                let (p, all) = (path_arg(m, 2), crate::uikit::bool_arg(m, 3));
                let ok = p.is_some_and(|p| {
                    if all {
                        crate::host::files().create_dir_all(p.as_ref()).is_ok()
                    } else {
                        crate::host::files().create_dir(p.as_ref()).is_ok()
                    }
                });
                ret(m, ok as u64)
            },
        ),
        ("removeItemAtPath:error:", |m| {
            let ok = path_arg(m, 2).is_some_and(|p| {
                let path = std::path::Path::new(&p);
                let files = crate::host::files();
                if crate::host::files::is_dir(path) {
                    files.remove_dir_all(path).is_ok()
                } else {
                    files.remove_file(path).is_ok()
                }
            });
            ret(m, ok as u64)
        }),
        ("contentsOfDirectoryAtPath:error:", |m| {
            let names: Option<Vec<String>> = path_arg(m, 2).and_then(|p| {
                let rd = crate::host::files().read_dir(p.as_ref()).ok()?;
                let mut v: Vec<String> = rd.into_iter().map(|e| e.name).collect();
                v.sort();
                Some(v)
            });
            let arr = match names {
                Some(v) => {
                    let items: Vec<Id> = v.iter().map(|s| string(s)).collect();
                    super::collections::array(&items)
                }
                None => 0,
            };
            ret(m, arr)
        }),
        (
            "enumeratorAtURL:includingPropertiesForKeys:options:errorHandler:",
            |m| {
                let (url, options) = (m.x(2), m.x(4));
                let Some(root) = super::url::file_path(url) else {
                    return ret(m, 0);
                };
                let entries = walk(&root, options);
                let urls_cls = objc::class_named("NSURL").unwrap_or(0);
                // A relative URL's base is the root, as a directory.
                let base = if options & PRODUCES_RELATIVE_PATH_URLS != 0 {
                    let dir = format!("{}/", root.trim_end_matches('/'));
                    super::url::file_url_relative_to(&dir, true, 0)
                } else {
                    0
                };
                let mut urls = Vec::new();
                for e in &entries {
                    let u = if base != 0 {
                        super::url::file_url_relative_to(&e.relative, e.is_dir, base)
                    } else {
                        let s = string(&e.path);
                        let d = e.is_dir as u64;
                        objc::send(m, urls_cls, "fileURLWithPath:isDirectory:", &[s, d])?
                    };
                    urls.push(u);
                }
                ret(m, directory_enumerator(entries, urls))
            },
        ),
        ("enumeratorAtPath:", |m| {
            let Some(root) = path_arg(m, 2) else {
                return ret(m, 0);
            };
            if !crate::host::files::is_dir(root.as_ref()) {
                return ret(m, 0);
            }
            let entries = walk(&root, 0);
            let items: Vec<Id> = entries.iter().map(|e| string(&e.relative)).collect();
            ret(m, directory_enumerator(entries, items))
        }),
        ("changeCurrentDirectoryPath:", |m| {
            let ok = path_arg(m, 2).is_some_and(|p| crate::libsystem::cwd::change(&p).is_ok());
            ret(m, ok as u64)
        }),
        ("currentDirectoryPath", |m| {
            let p = crate::libsystem::cwd::display();
            ret(m, string(&p))
        }),
    ] {
        im(cls, sel, f);
    }
}

// ---- NSBundle and NSURLProtocol extras ----------------------------------------------

fn bundle_subdir(m: &mut dyn Machine, sub: &str) -> Result<()> {
    let dir = crate::env::with(|e| e.bundle_path.join(sub));
    let path = string(&dir.display().to_string());
    let cls = objc::class_named("NSURL").unwrap_or(0);
    let url = objc::send(m, cls, "fileURLWithPath:", &[path])?;
    ret(m, url)
}

/// Where an NSSearchPathDirectory lives in the app's data container
/// (`HOME`), for the user domain: iOS apps have no others.
fn search_path(directory: u64) -> Option<String> {
    let sub = match directory {
        9 => "Documents",                    // NSDocumentDirectory
        5 => "Library",                      // NSLibraryDirectory
        13 => "Library/Caches",              // NSCachesDirectory
        14 => "Library/Application Support", // NSApplicationSupportDirectory
        _ => return None,
    };
    let home = crate::libsystem::process::env_var("HOME").unwrap_or_else(|| "/".into());
    Some(format!("{}/{sub}", home.trim_end_matches('/')))
}

/// `NSString *NSHomeDirectory(void)`: the app's container (HOME).
pub(crate) fn ns_home_directory(m: &mut dyn Machine) -> Result<()> {
    let home = crate::libsystem::process::env_var("HOME").unwrap_or_else(|| "/".into());
    let home = home.trim_end_matches('/');
    ret(m, string(if home.is_empty() { "/" } else { home }))
}

/// `NSString *NSTemporaryDirectory(void)`: the container's tmp folder,
/// with a trailing slash as on iOS, made if it isn't there yet.
pub(crate) fn ns_temporary_directory(m: &mut dyn Machine) -> Result<()> {
    let home = crate::libsystem::process::env_var("HOME").unwrap_or_else(|| "/".into());
    let p = format!("{}/tmp", home.trim_end_matches('/'));
    let _ = crate::host::files().create_dir_all(std::path::Path::new(&p));
    ret(m, string(&format!("{p}/")))
}

/// `NSArray<NSString *> *NSSearchPathForDirectoriesInDomains(directory,
/// domainMask, expandTilde)`: the user-domain path, with `~` for the home
/// folder unless `expandTilde` is set.
pub(crate) fn ns_search_path_for_directories_in_domains(m: &mut dyn Machine) -> Result<()> {
    let (dir, domains, expand) = (m.x(0), m.x(1), m.x(2) & 0xff != 0);
    let mut paths = Vec::new();
    if let (Some(p), true) = (search_path(dir), domains & 1 != 0) {
        let p = if expand {
            p
        } else {
            let home = crate::libsystem::process::env_var("HOME").unwrap_or_else(|| "/".into());
            let home = home.trim_end_matches('/');
            p.strip_prefix(home)
                .map(|rest| format!("~{rest}"))
                .unwrap_or(p.clone())
        };
        paths.push(string(&p));
    }
    ret(m, super::collections::array(&paths))
}

fn search_path_url(m: &mut dyn Machine, path: &str) -> Result<Id> {
    let s = string(path);
    let cls = objc::class_named("NSURL").unwrap_or(0);
    objc::send(m, cls, "fileURLWithPath:isDirectory:", &[s, 1])
}

fn setup_search_paths() {
    let Some(cls) = objc::class_named("NSFileManager") else {
        return;
    };
    // -URLsForDirectory:inDomains:
    objc::add_method(cls, "URLsForDirectory:inDomains:", |m| {
        let (dir, domains) = (m.x(2), m.x(3));
        let mut urls = Vec::new();
        if let (Some(p), true) = (search_path(dir), domains & 1 != 0) {
            urls.push(search_path_url(m, &p)?);
        }
        ret(m, super::collections::array(&urls))
    });
    // -URLForDirectory:inDomain:appropriateForURL:create:error:
    objc::add_method(
        cls,
        "URLForDirectory:inDomain:appropriateForURL:create:error:",
        |m| {
            let (dir, create, error) = (m.x(2), m.x(5) & 0xff != 0, m.x(6));
            let path = if dir == 99 {
                // NSItemReplacementDirectory: a fresh folder in tmp.
                let home = crate::libsystem::process::env_var("HOME").unwrap_or_else(|| "/".into());
                Some(format!(
                    "{}/tmp/{}",
                    home.trim_end_matches('/'),
                    format_uuid(&random_uuid())
                ))
            } else {
                search_path(dir)
            };
            let Some(p) = path else {
                if error != 0 {
                    // SAFETY: an `NSError **`.
                    unsafe { crate::mem::write::<u64>(error, 0) };
                }
                return ret(m, 0);
            };
            if create || dir == 99 {
                let _ = crate::host::files().create_dir_all(std::path::Path::new(&p));
            }
            let url = search_path_url(m, &p)?;
            ret(m, url)
        },
    );
}

/// `-containerURLForSecurityApplicationGroupIdentifier:`: an app group's
/// shared folder, beside the app's data container as the Simulator keeps
/// them, created on first use.
fn setup_group_containers() {
    let Some(cls) = objc::class_named("NSFileManager") else {
        return;
    };
    objc::add_method(
        cls,
        "containerURLForSecurityApplicationGroupIdentifier:",
        |m| {
            let Some(group) = super::string_value(m.x(2))
                .filter(|g| !g.is_empty() && !g.contains('/') && g != "." && g != "..")
            else {
                return ret(m, 0);
            };
            let home = crate::libsystem::process::env_var("HOME").unwrap_or_else(|| "/".into());
            let home = std::path::Path::new(&home);
            let base = home.parent().unwrap_or(home);
            let path = base.join("Shared/AppGroup").join(&group);
            if crate::host::files().create_dir_all(&path).is_err() {
                return ret(m, 0);
            }
            let url = search_path_url(m, &path.to_string_lossy())?;
            ret(m, url)
        },
    );
}

/// `path` of an NSURL argument.
fn url_path(m: &mut dyn Machine, url: Id) -> Result<Id> {
    if url == 0 {
        return Ok(0);
    }
    objc::send(m, url, "path", &[])
}

/// Sends `path_sel` with the URL arguments at `urls` replaced by paths.
fn via_paths(m: &mut dyn Machine, path_sel: &str, urls: &[usize], nargs: usize) -> Result<()> {
    // Read the registers before any message overwrites them.
    let recv = m.x(0);
    let mut args: Vec<u64> = (2..2 + nargs).map(|i| m.x(i)).collect();
    for &i in urls {
        args[i - 2] = url_path(m, args[i - 2])?;
    }
    let v = objc::send(m, recv, path_sel, &args)?;
    ret(m, v)
}

/// The file manager's URL methods, its moves, copies and attributes.
fn setup_file_operations() {
    use crate::host::files::Kind;
    let Some(cls) = objc::class_named("NSFileManager") else {
        return;
    };
    let im = |sel, f: HostFn| objc::add_method(cls, sel, f);
    im(
        "createDirectoryAtURL:withIntermediateDirectories:attributes:error:",
        |m| {
            via_paths(
                m,
                "createDirectoryAtPath:withIntermediateDirectories:attributes:error:",
                &[2],
                4,
            )
        },
    );
    im("removeItemAtURL:error:", |m| {
        via_paths(m, "removeItemAtPath:error:", &[2], 2)
    });
    im("moveItemAtURL:toURL:error:", |m| {
        via_paths(m, "moveItemAtPath:toPath:error:", &[2, 3], 3)
    });
    im("copyItemAtURL:toURL:error:", |m| {
        via_paths(m, "copyItemAtPath:toPath:error:", &[2, 3], 3)
    });
    im("attributesOfItemAtURL:error:", |m| {
        via_paths(m, "attributesOfItemAtPath:error:", &[2], 2)
    });
    im("moveItemAtPath:toPath:error:", |m| {
        let (from, to) = (path_arg(m, 2), path_arg(m, 3));
        let ok = match (from, to) {
            (Some(a), Some(b)) => {
                let (a, b) = (std::path::Path::new(&a), std::path::Path::new(&b));
                // Moving onto an existing item fails, as on iOS.
                !crate::host::files::exists(b) && crate::host::files().rename(a, b).is_ok()
            }
            _ => false,
        };
        ret(m, ok as u64)
    });
    im("copyItemAtPath:toPath:error:", |m| {
        fn copy(from: &std::path::Path, to: &std::path::Path) -> bool {
            let files = crate::host::files();
            if crate::host::files::is_dir(from) {
                if files.create_dir(to).is_err() {
                    return false;
                }
                let Ok(entries) = files.read_dir(from) else {
                    return false;
                };
                entries
                    .iter()
                    .all(|e| copy(&from.join(&e.name), &to.join(&e.name)))
            } else {
                files.read(from).and_then(|b| files.write(to, &b)).is_ok()
            }
        }
        let (from, to) = (path_arg(m, 2), path_arg(m, 3));
        let ok = match (from, to) {
            (Some(a), Some(b)) => {
                let (a, b) = (std::path::Path::new(&a), std::path::Path::new(&b));
                crate::host::files::exists(a) && !crate::host::files::exists(b) && copy(a, b)
            }
            _ => false,
        };
        ret(m, ok as u64)
    });
    im("attributesOfItemAtPath:error:", |m| {
        let Some(st) = path_arg(m, 2).and_then(|p| crate::host::files().stat(p.as_ref()).ok())
        else {
            return ret(m, 0);
        };
        let date = |t: crate::host::files::Time| {
            super::date::date(t.0 as f64 + t.1 as f64 / 1e9 - super::date::UNIX_TO_REFERENCE)
        };
        let kind = match st.kind {
            Kind::Directory => "NSFileTypeDirectory",
            Kind::Symlink => "NSFileTypeSymbolicLink",
            _ => "NSFileTypeRegular",
        };
        let n = |v: i64| super::value::number(super::value::Number::int(v));
        let pairs = [
            (string("NSFileSize"), n(st.len as i64)),
            (string("NSFileType"), string(kind)),
            (string("NSFileModificationDate"), date(st.modified)),
            (string("NSFileCreationDate"), date(st.changed)),
            (string("NSFilePosixPermissions"), n(st.mode as i64)),
            (string("NSFileReferenceCount"), n(st.links as i64)),
            (string("NSFileSystemFileNumber"), n(st.inode as i64)),
        ];
        let d = super::collections::dictionary(m, &pairs)?;
        ret(m, d)
    });
    im("setAttributes:ofItemAtPath:error:", |m| {
        let ok = path_arg(m, 3).is_some_and(|p| crate::host::files::exists(p.as_ref()));
        ret(m, ok as u64)
    });
    for sel in [
        "isWritableFileAtPath:",
        "isDeletableFileAtPath:",
        "isExecutableFileAtPath:",
    ] {
        im(sel, |m| {
            let v = path_arg(m, 2).is_some_and(|p| crate::host::files::exists(p.as_ref()));
            ret(m, v as u64)
        });
    }
    im(
        "contentsOfDirectoryAtURL:includingPropertiesForKeys:options:error:",
        |m| {
            let (url, options) = (m.x(2), m.x(4));
            let Some(dir) = string_value(url_path(m, url)?) else {
                return ret(m, 0);
            };
            let Ok(entries) = crate::host::files().read_dir(dir.as_ref()) else {
                return ret(m, 0);
            };
            let mut names: Vec<String> = entries
                .into_iter()
                .map(|e| e.name)
                // NSDirectoryEnumerationSkipsHiddenFiles.
                .filter(|n| options & 4 == 0 || !n.starts_with('.'))
                .collect();
            names.sort();
            let mut urls = Vec::new();
            let cls = objc::class_named("NSURL").unwrap_or(0);
            for n in names {
                let p = std::path::Path::new(&dir).join(n);
                let s = string(&p.to_string_lossy());
                urls.push(objc::send(m, cls, "fileURLWithPath:", &[s])?);
            }
            ret(m, super::collections::array(&urls))
        },
    );
    im("temporaryDirectory", |m| {
        let home = crate::libsystem::process::env_var("HOME").unwrap_or_else(|| "/".into());
        let p = format!("{}/tmp", home.trim_end_matches('/'));
        let _ = crate::host::files().create_dir_all(std::path::Path::new(&p));
        let url = search_path_url(m, &p)?;
        ret(m, url)
    });
}

fn setup_extras(nsobject: Class) {
    setup_search_paths();
    setup_file_operations();
    setup_group_containers();
    if let Some(bundle) = objc::class_named("NSBundle") {
        for (sel, f) in [
            (
                "privateFrameworksURL",
                (|m: &mut dyn Machine| bundle_subdir(m, "Frameworks")) as HostFn,
            ),
            ("sharedFrameworksURL", |m| {
                bundle_subdir(m, "SharedFrameworks")
            }),
            ("builtInPlugInsURL", |m| bundle_subdir(m, "PlugIns")),
            ("sharedSupportURL", |m| bundle_subdir(m, "SharedSupport")),
            ("executableURL", |m| {
                let name = crate::env::info()
                    .get("CFBundleExecutable")
                    .and_then(|v| v.as_string())
                    .map(str::to_owned)
                    .unwrap_or_default();
                bundle_subdir(m, &name)
            }),
        ] {
            objc::add_method(bundle, sel, f);
        }
    }
    {
        let proto = objc::class_named("NSURLProtocol")
            .unwrap_or_else(|| objc::define_class("NSURLProtocol", Some(nsobject), true));
        // Properties ride on the request object, keyed by name.
        objc::add_class_method(proto, "propertyForKey:inRequest:", |m| {
            let key = string_value(m.x(2)).unwrap_or_default();
            let v = props::get(m.x(3), &format!("_urlprop:{key}"));
            ret(m, v)
        });
        objc::add_class_method(proto, "setProperty:forKey:inRequest:", |m| {
            let (v, key, req) = (m.x(2), string_value(m.x(3)).unwrap_or_default(), m.x(4));
            if req == 0 {
                return Ok(());
            }
            props::set_object(m, req, &format!("_urlprop:{key}"), v)
        });
        objc::add_class_method(proto, "removePropertyForKey:inRequest:", |m| {
            let (key, req) = (string_value(m.x(2)).unwrap_or_default(), m.x(3));
            if req == 0 {
                return Ok(());
            }
            props::set_object(m, req, &format!("_urlprop:{key}"), 0)
        });
        objc::add_class_method(proto, "registerClass:", |m| ret(m, 1));
        objc::add_class_method(proto, "unregisterClass:", |_| Ok(()));
    }
}

/// NSDateFormatter keeps its settings, but doesn't format or parse yet:
/// `dateFromString:` finds no date (as for text that doesn't match) and
/// `stringFromDate:` gives an empty string. React Native's image loader
/// sets one up for HTTP `Date` headers, and copes with a nil date.
fn setup_date_formatter(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let formatter = objc::class_named("NSFormatter")
        .unwrap_or_else(|| define_class("NSFormatter", Some(nsobject), true));
    let cls = define_class("NSDateFormatter", Some(formatter), true);
    props::copies(cls, &["dateFormat", "localizedDateFormatFromTemplate"]);
    props::objects(cls, &["locale", "timeZone", "calendar", "defaultDate"]);
    props::scalars(
        cls,
        &[
            ("dateStyle", 0),
            ("timeStyle", 0),
            ("isLenient", 0),
            ("formattingContext", 0),
            ("formatterBehavior", 0),
        ],
    );
    im(cls, "setLenient:", |m| {
        let (obj, v) = (m.x(0), m.x(2) & 0xff);
        props::set_raw(obj, "isLenient", v);
        Ok(())
    });
    im(cls, "setLocalizedDateFormatFromTemplate:", |m| {
        let (obj, t) = (m.x(0), m.x(2));
        let t = if t == 0 {
            0
        } else {
            objc::send(m, t, "copy", &[])?
        };
        props::set_object(m, obj, "dateFormat", t)?;
        objc::release(m, t)
    });
    im(cls, "dateFromString:", |m| ret(m, 0));
    im(cls, "stringFromDate:", |m| ret(m, string("")));
    // The format for a template in the en_US locale, the Simulator's
    // default. Flutter's engine asks for "j" (the locale's hour) to tell
    // whether the clock is 12- or 24-hour.
    objc::add_class_method(cls, "dateFormatFromTemplate:options:locale:", |m| {
        let Some(t) = string_value(m.x(2)) else {
            return ret(m, 0);
        };
        ret(m, string(&format_from_template(&t)))
    });
}

/// A date format for a template's fields, as en_US orders them: only the
/// hour skeleton `j` differs from the template, as `h a` (12-hour).
fn format_from_template(template: &str) -> String {
    let mut out = String::new();
    let mut am_pm = false;
    for c in template.chars() {
        if c == 'j' {
            out.push('h');
            am_pm = true;
        } else {
            out.push(c);
        }
    }
    if am_pm {
        out.push_str(" a");
    }
    out
}

/// NSNumberFormatter for plain numbers, whatever its style: `numberFromString:`
/// parses a decimal number (surrounding white space allowed) and
/// `stringFromNumber:` writes one without grouping, as in the "en_US_POSIX"
/// locale. React Native's `textTransform: capitalize` asks it whether each
/// word starts with a digit.
fn setup_number_formatter(nsobject: Class) {
    use super::value::{number, number_value, Number};
    use objc::{add_method as im, define_class};
    let formatter = objc::class_named("NSFormatter")
        .unwrap_or_else(|| define_class("NSFormatter", Some(nsobject), true));
    let cls = define_class("NSNumberFormatter", Some(formatter), true);
    props::objects(cls, &["locale"]);
    props::copies(
        cls,
        &[
            "positiveFormat",
            "negativeFormat",
            "decimalSeparator",
            "groupingSeparator",
        ],
    );
    props::scalars(
        cls,
        &[
            ("numberStyle", 0),
            ("minimumFractionDigits", 0),
            ("maximumFractionDigits", 0),
            ("minimumIntegerDigits", 0),
            ("usesGroupingSeparator", 0),
            ("isLenient", 0),
            ("formatterBehavior", 0),
            ("roundingMode", 0),
        ],
    );
    im(cls, "setLenient:", |m| {
        let (obj, v) = (m.x(0), m.x(2) & 0xff);
        props::set_raw(obj, "isLenient", v);
        Ok(())
    });
    im(cls, "numberFromString:", |m| {
        let text = string_value(m.x(2)).unwrap_or_default();
        let t = text.trim();
        let plain = !t.is_empty()
            && t.chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'))
            && t.chars().any(|c| c.is_ascii_digit());
        let n = match (plain, t.parse::<i64>(), t.parse::<f64>()) {
            (true, Ok(i), _) => number(Number::int(i)),
            (true, _, Ok(d)) => number(Number::double(d)),
            _ => 0,
        };
        ret(m, n)
    });
    im(cls, "stringFromNumber:", |m| {
        let s = match number_value(m.x(2)) {
            Some(n) if n.is_float() => format!("{}", n.as_f64()),
            Some(n) => format!("{}", n.as_f64() as i64),
            None => return ret(m, 0),
        };
        ret(m, string(&s))
    });
}

/// NSTimeZone as fixed offsets from GMT. The device's own zone is GMT,
/// so named zones other than GMT and UTC aren't known yet.
fn setup_time_zone(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let cls = define_class("NSTimeZone", Some(nsobject), true);
    props::copies(cls, &["name"]);
    props::scalars(cls, &[("secondsFromGMT", 0)]);
    fn make(m: &mut dyn Machine, cls: Class, seconds: i64, name: &str) -> Result<Id> {
        let obj = objc::create_instance(cls);
        props::set_raw(obj, "secondsFromGMT", seconds as u64);
        props::set_object(m, obj, "name", string(name))?;
        Ok(objc::autorelease(obj))
    }
    fn offset_name(seconds: i64) -> String {
        if seconds == 0 {
            return "GMT".into();
        }
        let sign = if seconds < 0 { '-' } else { '+' };
        let s = seconds.unsigned_abs();
        format!("GMT{sign}{:02}{:02}", s / 3600, s % 3600 / 60)
    }
    cm(cls, "timeZoneForSecondsFromGMT:", |m| {
        let (cls, seconds) = (m.x(0), m.x(2) as i64);
        let tz = make(m, cls, seconds, &offset_name(seconds))?;
        ret(m, tz)
    });
    for sel in ["timeZoneWithName:", "timeZoneWithAbbreviation:"] {
        cm(cls, sel, |m| {
            let (cls, name) = (m.x(0), string_value(m.x(2)).unwrap_or_default());
            if !matches!(name.as_str(), "GMT" | "UTC" | "Etc/UTC" | "Etc/GMT") {
                return ret(m, 0);
            }
            let tz = make(m, cls, 0, &name)?;
            ret(m, tz)
        });
    }
    for sel in ["localTimeZone", "systemTimeZone", "defaultTimeZone"] {
        cm(cls, sel, |m| {
            let cls = m.x(0);
            let tz = make(m, cls, 0, "GMT")?;
            ret(m, tz)
        });
    }
    im(cls, "secondsFromGMTForDate:", |m| {
        let v = props::get(m.x(0), "secondsFromGMT");
        ret(m, v)
    });
    im(cls, "abbreviation", |m| {
        let s = offset_name(props::get(m.x(0), "secondsFromGMT") as i64);
        ret(m, string(&s))
    });
    im(cls, "isDaylightSavingTime", |m| ret(m, 0));
    im(cls, "copyWithZone:", |m| {
        let v = objc::retain(m.x(0));
        ret(m, v)
    });
}

pub(crate) fn setup(nsobject: Class) {
    setup_time_zone(nsobject);
    setup_date_formatter(nsobject);
    setup_number_formatter(nsobject);
    setup_cache(nsobject);
    setup_uuid(nsobject);
    setup_file_manager(nsobject);
    setup_directory_enumerator();
    setup_extras(nsobject);
    setup_user_activity(nsobject);
}

/// `NSUserActivity`: a record of what the user is doing, for Handoff,
/// Spotlight and state restoration. There is no other device or index
/// here, so the activity keeps its properties and becoming current only
/// marks it; `invalidate` ends that.
fn setup_user_activity(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let cls = objc::class_named("NSUserActivity")
        .unwrap_or_else(|| define_class("NSUserActivity", Some(nsobject), true));
    props::copies(
        cls,
        &[
            "activityType",
            "title",
            "userInfo",
            "requiredUserInfoKeys",
            "keywords",
            "targetContentIdentifier",
            "persistentIdentifier",
        ],
    );
    props::objects(
        cls,
        &[
            "webpageURL",
            "referrerURL",
            "expirationDate",
            "contentAttributeSet",
        ],
    );
    props::scalars(
        cls,
        &[
            ("delegate", 0),
            ("needsSave", 0),
            ("isEligibleForHandoff", 1),
            ("isEligibleForSearch", 0),
            ("isEligibleForPublicIndexing", 0),
            ("isEligibleForPrediction", 0),
            ("supportsContinuationStreams", 0),
            ("_current", 0),
        ],
    );
    for (sel, f) in [
        (
            "initWithActivityType:",
            (|m: &mut dyn Machine| {
                let (obj, ty) = (m.x(0), m.x(2));
                let ty = objc::send(m, ty, "copy", &[])?;
                props::set_object(m, obj, "activityType", ty)?;
                objc::release(m, ty)?;
                ret(m, obj)
            }) as HostFn,
        ),
        ("becomeCurrent", |m| {
            props::set_raw(m.x(0), "_current", 1);
            Ok(())
        }),
        // The `eligibleFor…` properties' getters are `isEligibleFor…`, so
        // their setters drop the "is".
        ("setEligibleForHandoff:", |m| {
            let v = m.x(2) & 0xff;
            props::set_raw(m.x(0), "isEligibleForHandoff", v);
            Ok(())
        }),
        ("setEligibleForSearch:", |m| {
            let v = m.x(2) & 0xff;
            props::set_raw(m.x(0), "isEligibleForSearch", v);
            Ok(())
        }),
        ("setEligibleForPublicIndexing:", |m| {
            let v = m.x(2) & 0xff;
            props::set_raw(m.x(0), "isEligibleForPublicIndexing", v);
            Ok(())
        }),
        ("setEligibleForPrediction:", |m| {
            let v = m.x(2) & 0xff;
            props::set_raw(m.x(0), "isEligibleForPrediction", v);
            Ok(())
        }),
        ("resignCurrent", |m| {
            props::set_raw(m.x(0), "_current", 0);
            Ok(())
        }),
        ("invalidate", |m| {
            props::set_raw(m.x(0), "_current", 0);
            Ok(())
        }),
        ("addUserInfoEntriesFromDictionary:", |m| {
            let (obj, extra) = (m.x(0), m.x(2));
            let cls = objc::class_named("NSMutableDictionary").unwrap();
            let merged = objc::send(m, cls, "new", &[])?;
            let old = props::get(obj, "userInfo");
            if old != 0 {
                objc::send(m, merged, "addEntriesFromDictionary:", &[old])?;
            }
            if extra != 0 {
                objc::send(m, merged, "addEntriesFromDictionary:", &[extra])?;
            }
            let copy = objc::send(m, merged, "copy", &[])?;
            objc::release(m, merged)?;
            props::set_object(m, obj, "userInfo", copy)?;
            objc::release(m, copy)
        }),
    ] {
        im(cls, sel, f);
    }
    // Spotlight is not here, so there is nothing saved to delete.
    objc::add_class_method(
        cls,
        "deleteAllSavedUserActivitiesWithCompletionHandler:",
        |m| done(m, 2),
    );
    objc::add_class_method(
        cls,
        "deleteSavedUserActivitiesWithPersistentIdentifiers:completionHandler:",
        |m| done(m, 3),
    );
    fn done(m: &mut dyn Machine, reg: usize) -> Result<()> {
        let block = m.x(reg);
        if block != 0 {
            crate::blocks::invoke(m, block, &[])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn hour_template_is_twelve_hour() {
        assert_eq!(super::format_from_template("j"), "h a");
        assert_eq!(super::format_from_template("jmm"), "hmm a");
        assert_eq!(super::format_from_template("yMMMd"), "yMMMd");
    }

    use super::*;

    #[test]
    fn uuids_format_and_parse() {
        let u = random_uuid();
        let s = format_uuid(&u);
        assert_eq!(s.len(), 36);
        assert_eq!(&s[14..15], "4");
        assert_eq!(parse_uuid(&s), Some(u));
        assert_eq!(parse_uuid("nope"), None);
    }
}

#[cfg(test)]
mod walk_tests {
    use super::*;

    #[test]
    fn walks_depth_first_with_post_order_and_hidden_files_skipped() {
        let root = std::env::temp_dir().join(format!("cerise-walk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("b/c")).unwrap();
        std::fs::write(root.join("a"), b"").unwrap();
        std::fs::write(root.join("b/c/d"), b"").unwrap();
        std::fs::write(root.join(".hidden"), b"").unwrap();
        let root_s = root.display().to_string();
        let got: Vec<(String, u64, bool)> = walk(
            &root_s,
            SKIPS_HIDDEN_FILES | INCLUDES_DIRECTORIES_POST_ORDER,
        )
        .into_iter()
        .map(|e| (e.relative, e.level, e.post_order))
        .collect();
        let want = [
            ("a", 1, false),
            ("b", 1, false),
            ("b/c", 2, false),
            ("b/c/d", 3, false),
            ("b/c", 2, true),
            ("b", 1, true),
        ];
        let want: Vec<(String, u64, bool)> =
            want.iter().map(|&(p, l, o)| (p.to_owned(), l, o)).collect();
        assert_eq!(got, want);
        let plain: Vec<String> = walk(&root_s, 0).into_iter().map(|e| e.relative).collect();
        assert_eq!(plain, [".hidden", "a", "b", "b/c", "b/c/d"]);
        std::fs::remove_dir_all(&root).unwrap();
    }
}

// ---- CFUUID ----------------------------------------------------------------------------
//
// A CFUUID is an NSUUID here.

fn new_uuid(u: [u8; 16]) -> Id {
    let Some(cls) = objc::class_named("NSUUID") else {
        return 0;
    };
    let obj = objc::create_instance(cls);
    set_uuid(obj, u);
    obj
}

/// The 16 bytes of a `CFUUIDBytes` passed by value, in `x{first}` and the
/// register after it.
fn bytes_in_registers(m: &dyn Machine, first: usize) -> [u8; 16] {
    let mut u = [0u8; 16];
    u[..8].copy_from_slice(&m.x(first).to_le_bytes());
    u[8..].copy_from_slice(&m.x(first + 1).to_le_bytes());
    u
}

/// The 16 `UInt8` arguments after the allocator, as
/// `CFUUIDGetConstantUUIDWithBytes` and `CFUUIDCreateWithBytes` take them:
/// seven in `x1`..`x7`, the rest packed a byte each on the stack.
fn byte_arguments(m: &dyn Machine) -> [u8; 16] {
    let mut u = [0u8; 16];
    for (i, b) in u.iter_mut().enumerate() {
        *b = if i < 7 {
            m.x(i + 1) as u8
        } else {
            // SAFETY: the caller pushed the remaining arguments.
            unsafe { crate::mem::read::<u8>(m.sp() + (i - 7) as u64) }
        };
    }
    u
}

/// `CFUUIDGetConstantUUIDWithBytes`: one immortal UUID per value.
fn constant_uuid(m: &mut dyn Machine) -> Result<()> {
    crate::process_local! {
        static CONSTANTS: std::sync::Mutex<std::collections::HashMap<[u8; 16], Id>> =
            std::sync::Mutex::new(std::collections::HashMap::new());
    }
    let u = byte_arguments(m);
    let obj = CONSTANTS.with(|c| {
        *c.lock()
            .unwrap()
            .entry(u)
            .or_insert_with(|| objc::make_immortal(new_uuid(u)))
    });
    ret(m, obj)
}

pub(crate) fn cf_uuid_functions() -> Vec<(&'static str, HostFn)> {
    vec![
        ("_CFUUIDGetTypeID", |m| {
            ret(m, crate::corefoundation::TYPE_UUID)
        }),
        ("_CFUUIDCreate", |m| ret(m, new_uuid(random_uuid()))),
        ("_CFUUIDCreateWithBytes", |m| {
            let u = byte_arguments(m);
            ret(m, new_uuid(u))
        }),
        ("_CFUUIDCreateFromUUIDBytes", |m| {
            let u = bytes_in_registers(m, 1);
            ret(m, new_uuid(u))
        }),
        ("_CFUUIDCreateFromString", |m| {
            match string_value(m.x(1)).as_deref().and_then(parse_uuid) {
                Some(u) => ret(m, new_uuid(u)),
                None => ret(m, 0),
            }
        }),
        ("_CFUUIDCreateString", |m| {
            let s = format_uuid(&uuid_of(m.x(1)));
            ret(m, super::new_string(&s))
        }),
        ("_CFUUIDGetConstantUUIDWithBytes", constant_uuid),
        // A 16-byte struct comes back in x0 and x1.
        ("_CFUUIDGetUUIDBytes", |m| {
            let u = uuid_of(m.x(0));
            m.set_x(1, u64::from_le_bytes(u[8..].try_into().unwrap()));
            ret(m, u64::from_le_bytes(u[..8].try_into().unwrap()))
        }),
    ]
}
