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

/// The paths under `root`, depth first in name order, as a directory
/// enumerator lists them. `options` are NSDirectoryEnumerationOptions:
/// skip descendants (1), package descendants (2) and hidden files (4).
fn walk(root: Option<String>, options: u64) -> Vec<String> {
    fn visit(dir: &std::path::Path, options: u64, out: &mut Vec<String>) {
        let Ok(rd) = crate::host::files().read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = rd
            .into_iter()
            .map(|e| crate::host::names::join(dir, &e.name))
            .collect();
        entries.sort();
        for p in entries {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if options & 4 != 0 && name.starts_with('.') {
                continue;
            }
            out.push(p.display().to_string());
            let package = p
                .extension()
                .is_some_and(|e| ["app", "framework", "bundle"].contains(&&*e.to_string_lossy()));
            if crate::host::files::is_dir(&p) && options & 1 == 0 && !(options & 2 != 0 && package)
            {
                visit(&p, options, out);
            }
        }
    }
    let mut out = Vec::new();
    if let Some(r) = root {
        visit(std::path::Path::new(&r), options, &mut out);
    }
    out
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
                super::data::bytes_of(contents)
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
                let path = objc::send(m, url, "path", &[])?;
                let paths = walk(string_value(path), options);
                let urls_cls = objc::class_named("NSURL").unwrap_or(0);
                let mut urls = Vec::new();
                for p in paths {
                    let s = string(&p);
                    urls.push(objc::send(m, urls_cls, "fileURLWithPath:", &[s])?);
                }
                let array = super::collections::array(&urls);
                let e = objc::send(m, array, "objectEnumerator", &[])?;
                ret(m, e)
            },
        ),
        ("enumeratorAtPath:", |m| {
            let root = path_arg(m, 2);
            let Some(root) = root else {
                return ret(m, 0);
            };
            let items: Vec<Id> = walk(Some(root.clone()), 0)
                .iter()
                .map(|p| {
                    let rel = std::path::Path::new(p)
                        .strip_prefix(&root)
                        .map(|r| r.display().to_string())
                        .unwrap_or_default();
                    string(&rel)
                })
                .collect();
            let array = super::collections::array(&items);
            let e = objc::send(m, array, "objectEnumerator", &[])?;
            ret(m, e)
        }),
        ("currentDirectoryPath", |m| {
            let p = std::env::current_dir()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "/".into());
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

fn setup_extras(nsobject: Class) {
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

pub(crate) fn setup(nsobject: Class) {
    setup_cache(nsobject);
    setup_uuid(nsobject);
    setup_file_manager(nsobject);
    setup_extras(nsobject);
}

#[cfg(test)]
mod tests {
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
