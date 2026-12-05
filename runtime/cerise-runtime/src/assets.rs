//! Compiled asset catalogs (`Assets.car` in a bundle), read with banane's
//! `assets-car` crate. `UIColor` and `UIImage` look up named assets here,
//! in the main bundle's catalog or in another bundle's (a Swift package's
//! resource bundle, for example).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc as Rc;
use std::sync::Arc;

use assets_car::{attr, Car};

use crate::env;
use crate::graphics::{Bitmap, Color};

/// Rendition idioms that apply on an iPhone: universal and phone.
const IDIOMS: [u16; 2] = [0, 1];

crate::process_local! {
    /// Each bundle's catalog, by the bundle's folder, once read (`None` for
    /// a bundle without one that parses).
    static CATALOGS: crate::process::RefCell<Option<HashMap<PathBuf, Option<Rc<Car>>>>> = const { crate::process::RefCell::new(None) };
}

/// Forgets the catalogs, for a new app.
pub(crate) fn reset() {
    CATALOGS.with(|c| *c.borrow_mut() = None);
}

/// The catalog of the bundle at `bundle`, or of the main bundle.
fn catalog(bundle: Option<&Path>) -> Option<Rc<Car>> {
    let dir = match bundle {
        Some(b) => b.to_path_buf(),
        None => env::with(|e| e.bundle_path.clone()),
    };
    CATALOGS.with(|c| {
        c.borrow_mut()
            .get_or_insert_with(HashMap::new)
            .entry(dir.clone())
            .or_insert_with(|| {
                let path = dir.join("Assets.car");
                let data = crate::host::files().read(&path).ok()?;
                match Car::parse(&data) {
                    Ok(car) => Some(Rc::new(car)),
                    Err(e) => {
                        env::log(&format!("cerise: cannot read {}: {e:#}", path.display()));
                        None
                    }
                }
            })
            .clone()
    })
}

fn idiom_ok(r: &assets_car::Rendition) -> bool {
    IDIOMS.contains(&r.attribute(attr::IDIOM).unwrap_or(0))
}

/// The colour asset called `name`, in the main bundle.
pub fn color(name: &str) -> Option<Color> {
    color_in(None, name)
}

/// The colour asset called `name`, in the bundle at `bundle` or the main
/// bundle.
pub fn color_in(bundle: Option<&Path>, name: &str) -> Option<Color> {
    let car = catalog(bundle)?;
    let r = car
        .renditions_of(name)
        .filter(|r| idiom_ok(r) && r.data_tag == "COLR")
        // Phone-specific renditions win over universal ones.
        .max_by_key(|r| r.attribute(attr::IDIOM))?;
    match r.color() {
        Ok((_, [red, green, blue, alpha])) => Some(Color::rgba(red, green, blue, alpha)),
        Err(e) => {
            env::log(&format!("cerise: colour {name}: {e:#}"));
            None
        }
    }
}

/// The image asset called `name` in the main bundle, as pixels and their
/// scale, picking the rendition closest to `scale` (preferring larger ones).
pub fn image(name: &str, scale: f64) -> Option<(Arc<Bitmap>, f64)> {
    image_in(None, name, scale)
}

/// Like [`image`], in the bundle at `bundle` or the main bundle.
pub fn image_in(bundle: Option<&Path>, name: &str, scale: f64) -> Option<(Arc<Bitmap>, f64)> {
    let car = catalog(bundle)?;
    let want = scale.round() as i64;
    let r = car
        .renditions_of(name)
        .filter(|r| idiom_ok(r) && r.data_tag == "CELM" && r.scale > 0)
        .min_by_key(|r| {
            let s = (r.scale / 100) as i64;
            // Exact first, then larger scales, then smaller, phone before
            // universal.
            let distance = if s >= want {
                (s - want) * 2
            } else {
                (want - s) * 2 + 1
            };
            (distance, std::cmp::Reverse(r.attribute(attr::IDIOM)))
        })?;
    match r.image() {
        Ok(img) => Some((
            Arc::new(Bitmap {
                width: img.width,
                height: img.height,
                rgba: img.rgba,
            }),
            r.scale as f64 / 100.0,
        )),
        Err(e) => {
            env::log(&format!("cerise: image {name}: {e:#}"));
            None
        }
    }
}
