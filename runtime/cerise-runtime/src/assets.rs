//! The app's compiled asset catalog (`Assets.car` in the bundle), read with
//! banane's `assets-car` crate. `UIColor` and `UIImage` look up named assets
//! here.

use std::sync::Arc as Rc;
use std::sync::Arc;

use assets_car::{attr, Car};

use crate::env;
use crate::graphics::{Bitmap, Color};

/// Rendition idioms that apply on an iPhone: universal and phone.
const IDIOMS: [u16; 2] = [0, 1];

crate::process_local! {
    /// `None` until first read.
    static CATALOG: crate::process::RefCell<Option<Option<Rc<Car>>>> = const { crate::process::RefCell::new(None) };
}

/// Forgets the catalog, for a new app.
pub(crate) fn reset() {
    CATALOG.with(|c| *c.borrow_mut() = None);
}

/// The main bundle's catalog, if it has one that parses.
fn catalog() -> Option<Rc<Car>> {
    CATALOG.with(|c| {
        c.borrow_mut()
            .get_or_insert_with(|| {
                let path = env::with(|e| e.bundle_path.join("Assets.car"));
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

/// The colour asset called `name`.
pub fn color(name: &str) -> Option<Color> {
    let car = catalog()?;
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

/// The image asset called `name`, as pixels and their scale, picking the
/// rendition closest to `scale` (preferring larger ones).
pub fn image(name: &str, scale: f64) -> Option<(Arc<Bitmap>, f64)> {
    let car = catalog()?;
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
