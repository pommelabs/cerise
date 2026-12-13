//! Where map tiles come from, and the tiles drawn so far.
//!
//! Tiles are vector tiles in the OpenMapTiles schema. By default they come
//! from OpenFreeMap (openfreemap.org: free, with no key or sign-up), whose
//! TileJSON names the current tile set. The `CERISE_MAP_TILES` setting
//! picks another source:
//!
//! - a folder of `{z}/{x}/{y}.pbf` files, read as they're needed and
//!   without the network, as tests and CI use;
//! - a URL template with `{z}`, `{x}` and `{y}`, or a TileJSON URL;
//! - `off`, for no tiles: the map shows its background only.
//!
//! Satellite and hybrid maps draw imagery under the map's roads and
//! names: by default EOX's Sentinel-2 cloudless mosaic (cloudless.eox.at:
//! free, with no key, for non-commercial use under CC BY-NC-SA 4.0). The
//! `CERISE_MAP_IMAGERY` setting picks another: a folder of
//! `{z}/{x}/{y}.jpg` (or `.png`) files, a URL template, or `off`.
//!
//! Downloaded tiles are kept on disk (OpenFreeMap's never change, and say
//! so), so a map is fetched once per machine. At most four downloads run
//! at a time, as OpenFreeMap asks of clients. Tiles are decoded and drawn
//! into bitmaps off the app's thread, except from a folder, where they are
//! drawn as soon as they're asked for, so a run's frames don't depend on
//! timing.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

use super::mvt;
use super::style;
use crate::graphics::Bitmap;

/// OpenFreeMap's TileJSON for its whole-planet tile set.
const OPENFREEMAP: &str = "https://tiles.openfreemap.org/planet";
/// The attribution OpenFreeMap asks maps to show.
pub const OPENFREEMAP_ATTRIBUTION: &str = "OpenFreeMap © OpenMapTiles Data from OpenStreetMap";
/// The deepest zoom OpenMapTiles tile sets have; maps zoomed further in
/// draw parts of these.
const MAX_ZOOM: u8 = 14;
/// Downloads running at once.
const MAX_DOWNLOADS: usize = 4;
/// EOX's Sentinel-2 cloudless imagery of 2024, in Web Mercator tiles.
const EOX_IMAGERY: &str = "https://tiles.maps.eox.at/wmts/1.0.0/s2cloudless-2024_3857/default/GoogleMapsCompatible/{z}/{y}/{x}.jpg";
/// The attribution EOX's licence asks for, in two lines.
pub const EOX_ATTRIBUTION: &str = "EOxCloudless https://cloudless.eox.at by EOX IT Services GmbH\n(Contains modified Copernicus Sentinel data 2024)";
/// Sentinel-2's pixels are 10 m: past zoom 14 its tiles are only larger.
const EOX_MAX_ZOOM: u8 = 14;
/// The deepest zoom of other imagery sources.
const IMAGERY_MAX_ZOOM: u8 = 18;

/// What a tile shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    /// The standard map.
    Map,
    /// Satellite imagery.
    Imagery,
    /// Borders and roads on a clear background, over imagery.
    Roads,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileKey {
    pub z: u8,
    pub x: u32,
    pub y: u32,
}

impl TileKey {
    pub fn parent(self) -> Option<TileKey> {
        (self.z > 0).then(|| TileKey {
            z: self.z - 1,
            x: self.x / 2,
            y: self.y / 2,
        })
    }

    /// The ancestor `levels` up.
    fn ancestor(self, levels: u8) -> TileKey {
        TileKey {
            z: self.z - levels,
            x: self.x >> levels,
            y: self.y >> levels,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Source {
    Folder(PathBuf),
    /// A URL template, or the TileJSON that names one.
    Template(String),
    TileJson(String),
    Off,
}

fn parse_source(s: &str, default: Source) -> Source {
    let s = s.trim();
    if s.is_empty() {
        default
    } else if s == "off" || s == "none" {
        Source::Off
    } else if s.starts_with("http://") || s.starts_with("https://") {
        if s.contains("{z}") {
            Source::Template(s.to_owned())
        } else {
            Source::TileJson(s.to_owned())
        }
    } else {
        Source::Folder(PathBuf::from(s.strip_prefix("file://").unwrap_or(s)))
    }
}

fn source() -> &'static Source {
    static SOURCE: OnceLock<Source> = OnceLock::new();
    SOURCE.get_or_init(|| {
        let s = crate::host::setting("CERISE_MAP_TILES").unwrap_or_default();
        parse_source(&s, Source::TileJson(OPENFREEMAP.to_owned()))
    })
}

fn imagery_source() -> &'static Source {
    static SOURCE: OnceLock<Source> = OnceLock::new();
    SOURCE.get_or_init(|| {
        let s = crate::host::setting("CERISE_MAP_IMAGERY").unwrap_or_default();
        match parse_source(&s, Source::Template(EOX_IMAGERY.to_owned())) {
            // A URL without {z} can't be TileJSON here: imagery takes templates.
            Source::TileJson(url) => Source::Template(url),
            other => other,
        }
    })
}

fn source_for(layer: Layer) -> &'static Source {
    match layer {
        Layer::Imagery => imagery_source(),
        Layer::Map | Layer::Roads => source(),
    }
}

/// The attribution to show on maps, for the tile source in use.
pub fn attribution() -> Option<&'static str> {
    match source() {
        Source::TileJson(url) if url == OPENFREEMAP => Some(OPENFREEMAP_ATTRIBUTION),
        Source::Template(url) if url.contains("openfreemap.org") => Some(OPENFREEMAP_ATTRIBUTION),
        _ => None,
    }
}

/// The attribution to show over imagery, for the imagery source in use.
pub fn imagery_attribution() -> Option<&'static str> {
    match imagery_source() {
        Source::Template(url) if url.contains("cloudless") => Some(EOX_ATTRIBUTION),
        _ => None,
    }
}

/// A tile's data: the decoded tile, or nothing (none exists there, or it
/// couldn't be had).
type Data = Option<Arc<mvt::Tile>>;

/// A drawn tile: its bitmap, how many pixels wide it was drawn, and the
/// labels on it.
#[derive(Clone)]
pub struct Drawn {
    pub bitmap: Arc<Bitmap>,
    pub px: u32,
    pub labels: Arc<Vec<style::Label>>,
}

/// A tile of one layer.
type Key = (Layer, TileKey);

#[derive(Default)]
struct Cache {
    data: HashMap<TileKey, Data>,
    data_order: Vec<TileKey>,
    drawn: HashMap<Key, Drawn>,
    drawn_order: Vec<Key>,
    /// Tiles being fetched or drawn off the app's thread.
    busy: HashSet<Key>,
    /// Tiles that couldn't be fetched, and when: they're tried again
    /// after [`RETRY`] seconds.
    failed: HashMap<Key, f64>,
}

const RETRY: f64 = 15.0;

fn now() -> f64 {
    crate::host::platform::since_epoch().as_secs_f64()
}

/// Decoded tiles kept, and drawn tiles kept.
const KEEP_DATA: usize = 24;
const KEEP_DRAWN: usize = 160;

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Default::default);
static DOWNLOADS: AtomicUsize = AtomicUsize::new(0);

fn remember<K: Copy + Eq + std::hash::Hash, T>(
    map: &mut HashMap<K, T>,
    order: &mut Vec<K>,
    keep: usize,
    k: K,
    v: T,
) {
    if map.insert(k, v).is_none() {
        order.push(k);
    }
    while order.len() > keep {
        let old = order.remove(0);
        map.remove(&old);
    }
}

/// The deepest zoom a layer's source has tiles for.
fn max_zoom(layer: Layer) -> u8 {
    match (layer, imagery_source()) {
        (Layer::Imagery, Source::Template(url)) if url == EOX_IMAGERY => EOX_MAX_ZOOM,
        (Layer::Imagery, _) => IMAGERY_MAX_ZOOM,
        _ => MAX_ZOOM,
    }
}

/// The layers a map draws.
fn wanted(layer: &str) -> bool {
    matches!(
        layer,
        "water"
            | "waterway"
            | "landcover"
            | "landuse"
            | "park"
            | "boundary"
            | "transportation"
            | "building"
            | "place"
            | "water_name"
            | "aeroway"
    )
}

fn tile_json_template(url: &str) -> Option<String> {
    static TEMPLATES: LazyLock<Mutex<HashMap<String, Option<String>>>> =
        LazyLock::new(Default::default);
    if let Some(t) = TEMPLATES.lock().unwrap().get(url) {
        return t.clone();
    }
    let t = fetch(url).and_then(|body| {
        let s = String::from_utf8_lossy(&body).into_owned();
        // The first entry of "tiles": [ "..." ].
        let at = s.find("\"tiles\"")?;
        let rest = &s[at..];
        let open = rest.find('[')?;
        let q1 = rest[open..].find('"')? + open + 1;
        let q2 = rest[q1..].find('"')? + q1;
        Some(rest[q1..q2].replace("\\/", "/"))
    });
    // A failed lookup is tried again next time; a found one is kept.
    if t.is_some() {
        TEMPLATES.lock().unwrap().insert(url.to_owned(), t.clone());
    }
    t
}

fn fetch(url: &str) -> Option<Vec<u8>> {
    use crate::host::http::{Cancel, Event, Request};
    let request = Request {
        method: "GET".into(),
        url: url.to_owned(),
        headers: vec![(
            "User-Agent".into(),
            "cerise-mapkit/1.0 (+https://github.com/pommelabs/cerise)".into(),
        )],
        body: None,
        timeout: 30.0,
    };
    let mut status = 0;
    let mut body = Vec::new();
    let r = crate::host::current()
        .http()
        .run(&request, &Cancel::default(), &mut |e| match e {
            Event::Head(h) => status = h.status,
            Event::Data(d) => body.extend_from_slice(&d),
            _ => {}
        });
    (r.is_ok() && status == 200).then_some(body)
}

fn cache_dir() -> PathBuf {
    crate::host::current()
        .environment()
        .temp_dir()
        .join("pomme")
        .join("map-tiles")
}

/// A tile's bytes from a layer's source: `Some(empty)` where the source
/// has no tile, `None` when it couldn't be reached.
fn load(layer: Layer, key: TileKey) -> Option<Vec<u8>> {
    let files = crate::host::files();
    let extensions: &[&str] = match layer {
        Layer::Imagery => &["jpg", "jpeg", "png"],
        _ => &["pbf"],
    };
    match source_for(layer) {
        Source::Off => Some(Vec::new()),
        Source::Folder(dir) => {
            let at = dir.join(key.z.to_string()).join(key.x.to_string());
            Some(
                extensions
                    .iter()
                    .find_map(|e| files.read(&at.join(format!("{}.{e}", key.y))).ok())
                    .unwrap_or_default(),
            )
        }
        Source::Template(t) => fetch_cached(t, key),
        Source::TileJson(url) => {
            let t = tile_json_template(url)?;
            fetch_cached(&t, key)
        }
    }
}

fn fetch_cached(template: &str, key: TileKey) -> Option<Vec<u8>> {
    let files = crate::host::files();
    // Tile sets are versioned by their URL, so the cache is too.
    let set = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        template.hash(&mut h);
        format!("{:016x}", h.finish())
    };
    let path = cache_dir()
        .join(set)
        .join(key.z.to_string())
        .join(key.x.to_string())
        .join(format!("{}.tile", key.y));
    if let Ok(b) = files.read(&path) {
        return Some(b);
    }
    let url = template
        .replace("{z}", &key.z.to_string())
        .replace("{x}", &key.x.to_string())
        .replace("{y}", &key.y.to_string());
    let body = fetch(&url)?;
    if let Some(dir) = path.parent() {
        let _ = files.create_dir_all(dir);
        let tmp = path.with_extension("part");
        if files.write(&tmp, &body).is_ok() {
            let _ = files.rename(&tmp, &path);
        }
    }
    Some(body)
}

/// The decoded data for `key` (at most at the source's deepest zoom),
/// loading it if it isn't cached. `None` when it couldn't be had.
fn data(key: TileKey) -> Option<Data> {
    if let Some(d) = CACHE.lock().unwrap().data.get(&key) {
        return Some(d.clone());
    }
    let bytes = load(Layer::Map, key)?;
    let d = (!bytes.is_empty()).then(|| Arc::new(mvt::decode(&bytes, &wanted)));
    let mut c = CACHE.lock().unwrap();
    let Cache {
        data, data_order, ..
    } = &mut *c;
    remember(data, data_order, KEEP_DATA, key, d.clone());
    Some(d)
}

/// Draws `key` at `px` pixels wide. Past the source's deepest zoom, or
/// where a folder of tiles has none, it draws the part of the nearest
/// ancestor tile it covers.
fn draw(layer: Layer, key: TileKey, px: u32) -> Option<Drawn> {
    if layer == Layer::Imagery {
        return draw_imagery(key, px);
    }
    let mut levels = key.z.saturating_sub(max_zoom(layer));
    let (source_key, d) = loop {
        let k = key.ancestor(levels);
        let d = data(k)?;
        let sparse = matches!(source(), Source::Folder(_));
        if d.is_some() || !sparse || k.z == 0 {
            break (k, d);
        }
        levels += 1;
    };
    let window = window(key, source_key, levels);
    let (bitmap, labels) = style::render(d.as_deref(), window, px, key.z, layer == Layer::Roads);
    Some(Drawn {
        bitmap: Arc::new(bitmap),
        px,
        labels: Arc::new(labels),
    })
}

/// The part of `source_key`, `levels` above `key`, that `key` covers: its
/// left, top and size as fractions.
fn window(key: TileKey, source_key: TileKey, levels: u8) -> (f64, f64, f64) {
    let n = 1u32 << levels;
    (
        (key.x - (source_key.x << levels)) as f64 / n as f64,
        (key.y - (source_key.y << levels)) as f64 / n as f64,
        1.0 / n as f64,
    )
}

/// An imagery tile, from the deepest ancestor the source has. Where it has
/// none (the sea, past the edge of a folder), a dark blue.
fn draw_imagery(key: TileKey, px: u32) -> Option<Drawn> {
    let mut levels = key.z.saturating_sub(max_zoom(Layer::Imagery));
    let sparse = matches!(imagery_source(), Source::Folder(_));
    let image = loop {
        let k = key.ancestor(levels);
        let bytes = load(Layer::Imagery, k)?;
        let image = if bytes.is_empty() {
            None
        } else {
            crate::uikit::image::decode_image(&bytes)
        };
        if image.is_some() || !sparse || k.z == 0 {
            break image;
        }
        levels += 1;
    };
    let window = window(key, key.ancestor(levels), levels);
    Some(Drawn {
        bitmap: Arc::new(crop(image.as_ref(), window, px)),
        px,
        labels: Arc::new(Vec::new()),
    })
}

/// The part `window` of `image`, scaled to `px` pixels square.
fn crop(image: Option<&Bitmap>, window: (f64, f64, f64), px: u32) -> Bitmap {
    use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
    let mut out = Pixmap::new(px, px).expect("a tile's size");
    out.fill(tiny_skia::Color::from_rgba8(0x0B, 0x1E, 0x3A, 255));
    if let Some(img) = image {
        let mut rgba = img.rgba.clone();
        // tiny-skia takes premultiplied colour.
        for p in rgba.as_chunks_mut::<4>().0 {
            let a = p[3] as u32;
            if a != 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * a + 127) / 255) as u8;
                }
            }
        }
        if let Some(src) = tiny_skia::IntSize::from_wh(img.width, img.height)
            .and_then(|size| Pixmap::from_vec(rgba, size))
        {
            let (w, h) = (img.width as f64, img.height as f64);
            let (sx, sy) = (px as f64 / (w * window.2), px as f64 / (h * window.2));
            let t = Transform::from_row(
                sx as f32,
                0.0,
                0.0,
                sy as f32,
                (-window.0 * w * sx) as f32,
                (-window.1 * h * sy) as f32,
            );
            let paint = PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..PixmapPaint::default()
            };
            out.draw_pixmap(0, 0, src.as_ref(), &paint, t, None);
        }
    }
    Bitmap {
        width: px,
        height: px,
        rgba: out.data().to_vec(),
    }
}

fn store(key: Key, drawn: Drawn) {
    let mut c = CACHE.lock().unwrap();
    let Cache {
        drawn: map,
        drawn_order,
        ..
    } = &mut *c;
    remember(map, drawn_order, KEEP_DRAWN, key, drawn);
}

/// What's drawn for `key` of `layer`, drawing it at `px` pixels wide (or
/// more sharply, if it was drawn with fewer) now or in the background.
/// Until it's ready, `None`: draw an ancestor's instead.
pub fn tile(layer: Layer, key: TileKey, px: u32) -> Option<Drawn> {
    let k = (layer, key);
    let (have, busy) = {
        let c = CACHE.lock().unwrap();
        let failed = c.failed.get(&k).is_some_and(|&t| now() - t < RETRY);
        (c.drawn.get(&k).cloned(), c.busy.contains(&k) || failed)
    };
    if let Some(d) = &have {
        if d.px >= px || busy {
            return have;
        }
    }
    if busy {
        return None;
    }
    if matches!(source_for(layer), Source::Folder(_) | Source::Off) {
        let d = draw(layer, key, px)?;
        store(k, d.clone());
        return Some(d);
    }
    // Fetch and draw in the background; a later frame finds it.
    if DOWNLOADS.load(Ordering::SeqCst) >= MAX_DOWNLOADS {
        return have;
    }
    DOWNLOADS.fetch_add(1, Ordering::SeqCst);
    CACHE.lock().unwrap().busy.insert(k);
    crate::host::platform::spawn("cerise.mapkit.tile", move || {
        let d = draw(layer, key, px);
        let mut c = CACHE.lock().unwrap();
        c.busy.remove(&k);
        match d {
            Some(d) => {
                drop(c);
                store(k, d);
            }
            None => {
                c.failed.insert(k, now());
            }
        }
        DOWNLOADS.fetch_sub(1, Ordering::SeqCst);
    });
    have
}

/// The nearest ancestor of `key` of `layer` that's drawn, if any.
pub fn drawn_ancestor(layer: Layer, key: TileKey) -> Option<(TileKey, Drawn)> {
    let c = CACHE.lock().unwrap();
    let mut k = key;
    while let Some(p) = k.parent() {
        if let Some(d) = c.drawn.get(&(layer, p)) {
            return Some((p, d.clone()));
        }
        k = p;
    }
    None
}

/// Whether tiles are still being fetched or drawn.
pub fn loading() -> bool {
    !CACHE.lock().unwrap().busy.is_empty()
}
