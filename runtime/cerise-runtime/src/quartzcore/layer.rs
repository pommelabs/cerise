//! CALayer and its relatives: what a view's appearance is made of.
//!
//! Every UIView has a layer. A view's layer shares the view's geometry,
//! background colour, opacity, visibility and clipping, so setting either
//! side changes both, as on iOS. Layers added with `addSublayer:` are drawn
//! above their layer's content and below the view's subviews.
//!
//! Drawn so far: background colour, corner radius with masked corners,
//! borders, sublayers' own backgrounds and borders, and shape layers'
//! paths. Shadows, contents images, transforms and masks are kept but not
//! drawn yet. Animations
//! don't animate: a change takes its final value at once and completion
//! callbacks run at the end of the transaction.

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::{self, props};
use crate::graphics::{rounded_rect, Color, DrawOp, Point, Rect, Size, Stroke};
use crate::objc::{self, Class, Id};
use crate::uikit::{self, style, view};

use super::gradient;

/// `kCALayerMinXMinYCorner | ... | kCALayerMaxXMaxYCorner`.
const ALL_CORNERS: u64 = 15;

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

fn f(obj: Id, key: &str) -> f64 {
    props::get_f64(obj, key)
}

fn set_f(obj: Id, key: &str, v: f64) {
    props::set_raw(obj, key, v.to_bits());
}

/// The view a layer backs, if any.
fn view_of(layer: Id) -> Id {
    props::get(layer, "_view")
}

/// `-[UIView layer]`: made on first use from `+layerClass`. The view owns
/// it; the layer points back at the view without retaining it.
pub(crate) fn layer_of(m: &mut dyn Machine, view: Id) -> Result<Id> {
    let existing = props::get(view, "_layer");
    if existing != 0 {
        return Ok(existing);
    }
    let cls = objc::send(m, objc::isa(view), "layerClass", &[])?;
    let layer = objc::send(m, cls, "alloc", &[])?;
    let layer = objc::send(m, layer, "init", &[])?;
    props::set_raw(layer, "_view", view);
    props::set_raw(layer, "delegate", view);
    props::set_object(m, view, "_layer", layer)?;
    objc::release(m, layer)?;
    Ok(layer)
}

// ---- Geometry ------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Geometry {
    position: Point,
    anchor: Point,
    bounds: Rect,
}

/// The width and height of a layer's bounds.
pub(crate) fn bounds_size(layer: Id) -> (f64, f64) {
    let b = geometry(layer).bounds;
    (b.width, b.height)
}

fn geometry(layer: Id) -> Geometry {
    let v = view_of(layer);
    let anchor = Point {
        x: f(layer, "_anchorX"),
        y: f(layer, "_anchorY"),
    };
    if v != 0 {
        let (frame, origin) = view::view(v, |d| (d.frame, d.bounds_origin));
        return Geometry {
            position: Point {
                x: frame.x + frame.width * anchor.x,
                y: frame.y + frame.height * anchor.y,
            },
            anchor,
            bounds: Rect::new(origin.x, origin.y, frame.width, frame.height),
        };
    }
    Geometry {
        position: Point {
            x: f(layer, "_px"),
            y: f(layer, "_py"),
        },
        anchor,
        bounds: Rect::new(
            f(layer, "_bx"),
            f(layer, "_by"),
            f(layer, "_bw"),
            f(layer, "_bh"),
        ),
    }
}

/// A layer's frame in its superlayer's bounds.
pub(crate) fn frame_in_superlayer(layer: Id) -> Rect {
    frame_of(geometry(layer))
}

fn frame_of(g: Geometry) -> Rect {
    Rect::new(
        g.position.x - g.bounds.width * g.anchor.x,
        g.position.y - g.bounds.height * g.anchor.y,
        g.bounds.width,
        g.bounds.height,
    )
}

fn set_geometry(m: &mut dyn Machine, layer: Id, g: Geometry) -> Result<()> {
    set_f(layer, "_anchorX", g.anchor.x);
    set_f(layer, "_anchorY", g.anchor.y);
    let v = view_of(layer);
    if v != 0 {
        let frame = frame_of(g);
        view::view(v, |d| {
            d.bounds_origin = Point {
                x: g.bounds.x,
                y: g.bounds.y,
            }
        });
        return view::set_frame(m, v, frame);
    }
    for (k, x) in [
        ("_px", g.position.x),
        ("_py", g.position.y),
        ("_bx", g.bounds.x),
        ("_by", g.bounds.y),
        ("_bw", g.bounds.width),
        ("_bh", g.bounds.height),
    ] {
        set_f(layer, k, x);
    }
    Ok(())
}

// ---- Sublayers -------------------------------------------------------------------

fn sublayers(layer: Id) -> Vec<Id> {
    match props::get(layer, "sublayers") {
        0 => Vec::new(),
        a => foundation::collections::items(a),
    }
}

fn store_sublayers(m: &mut dyn Machine, layer: Id, list: &[Id]) -> Result<()> {
    let v = if list.is_empty() {
        0
    } else {
        foundation::collections::array(list)
    };
    props::set_object(m, layer, "sublayers", v)
}

fn remove_from_superlayer(m: &mut dyn Machine, layer: Id) -> Result<()> {
    let sup = props::get(layer, "superlayer");
    if sup == 0 {
        return Ok(());
    }
    objc::retain(layer);
    let mut list = sublayers(sup);
    list.retain(|&l| l != layer);
    store_sublayers(m, sup, &list)?;
    props::set_raw(layer, "superlayer", 0);
    objc::release(m, layer)
}

/// Where a sublayer goes among its superlayer's sublayers.
#[derive(Clone, Copy)]
enum At {
    End,
    Index(usize),
    Above(Id),
    Below(Id),
}

/// One of the layers a layer draws above its own content, in order: a
/// sublayer added to it, or the layer of one of its view's subviews. On iOS
/// both are in one `sublayers` list; here a view's subviews are kept by the
/// view, and each sublayer added to a view's layer remembers, as
/// `_afterView`, the subview it was added directly above (0: below all).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Layered {
    Layer(Id),
    View(Id),
}

/// `layer`'s sublayers and its view's subviews, back to front.
pub fn layered(layer: Id) -> Vec<Layered> {
    let own = sublayers(layer);
    let host = view_of(layer);
    if host == 0 {
        return own.into_iter().map(Layered::Layer).collect();
    }
    let subviews = view::view(host, |v| v.subviews.clone());
    let after = |s: Id| {
        let a = props::get(s, "_afterView");
        if subviews.contains(&a) {
            a
        } else {
            0
        }
    };
    let mut out: Vec<Layered> = own
        .iter()
        .filter(|&&s| after(s) == 0)
        .map(|&s| Layered::Layer(s))
        .collect();
    for &v in &subviews {
        out.push(Layered::View(v));
        out.extend(
            own.iter()
                .filter(|&&s| after(s) == v)
                .map(|&s| Layered::Layer(s)),
        );
    }
    out
}

fn insert_sublayer(m: &mut dyn Machine, layer: Id, sub: Id, at: At) -> Result<()> {
    if sub == 0 || sub == layer {
        return Ok(());
    }
    objc::retain(sub);
    remove_from_superlayer(m, sub)?;
    let all = layered(layer);
    let find = |other: Id| {
        all.iter().position(|e| match *e {
            Layered::Layer(s) => s == other,
            Layered::View(v) => props::get(v, "_layer") == other,
        })
    };
    let i = match at {
        At::End => all.len(),
        At::Index(i) => i,
        At::Above(other) => find(other).map_or(all.len(), |p| p + 1),
        At::Below(other) => find(other).unwrap_or(0),
    }
    .min(all.len());
    let after = all[..i]
        .iter()
        .rev()
        .find_map(|e| match *e {
            Layered::View(v) => Some(v),
            Layered::Layer(_) => None,
        })
        .unwrap_or(0);
    let mut list = sublayers(layer);
    let k = all[..i]
        .iter()
        .filter(|e| matches!(e, Layered::Layer(_)))
        .count()
        .min(list.len());
    list.insert(k, sub);
    store_sublayers(m, layer, &list)?;
    props::set_raw(sub, "superlayer", layer);
    props::set_raw(sub, "_afterView", after);
    objc::release(m, sub)
}

// ---- Drawing ---------------------------------------------------------------------

/// The corner radii a layer draws with: top-left, top-right, bottom-right,
/// bottom-left. On iOS the MinY corners of `maskedCorners` are the top ones.
fn radii(layer: Id) -> [f64; 4] {
    // A view's corner configuration (iOS 26), such as a capsule, wins.
    let size = geometry(layer).bounds;
    if let Some(configured) = uikit::corners::layer_radii(layer, size.width, size.height) {
        return configured;
    }
    let r = f(layer, "cornerRadius").max(0.0);
    // A floating sheet's bottom corners follow the screen's, rounder than
    // its top ones.
    let bottom = match props::get(layer, "_bottomCornerRadius") {
        0 => r,
        bits => f64::from_bits(bits),
    };
    let mask = props::get(layer, "maskedCorners");
    [(1u64, r), (2, r), (8, bottom), (4, bottom)]
        .map(|(bit, r)| if mask & bit != 0 { r } else { 0.0 })
}

fn cg(obj: Id) -> Option<Color> {
    style::any_color_value(obj)
}

/// Draws a layer's background and border into `rect` (screen points).
fn draw_box(
    layer: Id,
    rect: Rect,
    background: Option<Color>,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let radii = if layer == 0 { [0.0; 4] } else { radii(layer) };
    let rounded = radii.iter().any(|&r| r > 0.0);
    if layer != 0 {
        if let Some(op) = shadow(layer, rect, radii, background, alpha, clip) {
            ops.push(op);
        }
    }
    // A glass or material view's layer blurs what is behind it first.
    if layer != 0 && alpha > 0.0 {
        let blur = f(layer, "_backdropBlur");
        if blur > 0.0 {
            ops.push(DrawOp::Backdrop {
                path: rounded_rect(rect, radii),
                blur,
                saturation: match f(layer, "_backdropSaturation") {
                    s if s > 0.0 => s,
                    _ => 1.0,
                },
                clip,
            });
        }
    }
    if let Some(c) = background.filter(|c| c.a > 0.0) {
        let color = c.with_alpha_scaled(alpha);
        if rounded {
            ops.push(DrawOp::Path {
                path: rounded_rect(rect, radii),
                color,
                stroke: None,
                clip,
            });
        } else {
            ops.push(DrawOp::Fill { rect, color, clip });
        }
    }
    if layer == 0 {
        return;
    }
    if props::get(layer, "_glassRim") != 0 && alpha > 0.0 {
        let host = view_of(layer);
        let dark =
            host != 0 && crate::uikit::traits::interface_style(host) == crate::uikit::traits::DARK;
        glass_rim(rect, radii, alpha, dark, clip, ops);
    }
    // Contents rendered with Metal into an IOSurface.
    let contents = props::get(layer, "contents");
    if let Some(bitmap) = crate::metal::surface::contents_bitmap(contents) {
        ops.push(DrawOp::Image {
            rect,
            bitmap,
            alpha,
            clip,
        });
    }
    // A CGImage (in cerise, a UIImage), such as the borders React Native
    // draws itself, stretched by `contentsCenter`.
    if contents != 0 && objc::is_kind_of(contents, "UIImage") {
        draw_contents_image(layer, contents, rect, alpha, clip, ops);
    }
    let width = f(layer, "borderWidth");
    let border = props::get(layer, "borderColor");
    // The default border colour is opaque black.
    let color = if border == 0 {
        Color::rgba(0.0, 0.0, 0.0, 1.0)
    } else {
        cg(border).unwrap_or_default()
    };
    // A pattern colour's border shows its image, tiled from the layer's
    // top left, through the band the border covers.
    let pattern = if border == 0 {
        0
    } else {
        props::get(border, "_patternImage")
    };
    if width > 0.0 && pattern != 0 {
        let inner = Rect::new(
            rect.x + width,
            rect.y + width,
            (rect.width - 2.0 * width).max(0.0),
            (rect.height - 2.0 * width).max(0.0),
        );
        let mut band = rounded_rect(rect, radii);
        band.extend(rounded_rect(inner, radii.map(|r| (r - width).max(0.0))));
        let mut tiles = Vec::new();
        let origin = Point {
            x: rect.x,
            y: rect.y + rect.height,
        };
        if tile_pattern_from(pattern, origin, rect, alpha, clip, true, &mut tiles) {
            ops.push(DrawOp::PushClip {
                path: band,
                even_odd: true,
            });
            ops.extend(tiles);
            ops.push(DrawOp::PopClip);
            return;
        }
    }
    if width > 0.0 && color.a > 0.0 {
        // Core Animation draws the border inside the bounds.
        let inset = Rect::new(
            rect.x + width / 2.0,
            rect.y + width / 2.0,
            rect.width - width,
            rect.height - width,
        );
        let radii = radii.map(|r| (r - width / 2.0).max(0.0));
        ops.push(DrawOp::Path {
            path: rounded_rect(inset, radii),
            color: color.with_alpha_scaled(alpha),
            stroke: Some(Stroke::solid(width)),
            clip,
        });
    }
}

/// A layer's shadow, drawn at `rect` (its frame on the screen): the
/// `shadowPath` when it has one, else its rounded rectangle when it has a
/// background or border (Core Animation shadows the layer's drawn alpha,
/// which for those is the rounded rectangle), moved by `shadowOffset`.
/// The blur's standard deviation is half the `shadowRadius`.
fn shadow(
    layer: Id,
    rect: Rect,
    radii: [f64; 4],
    background: Option<Color>,
    alpha: f64,
    clip: Option<Rect>,
) -> Option<DrawOp> {
    let opacity = f(layer, "shadowOpacity");
    if opacity <= 0.0 {
        return None;
    }
    let color = props::get(layer, "shadowColor");
    let color = if color == 0 {
        Color::rgba(0.0, 0.0, 0.0, 1.0)
    } else {
        cg(color)?
    };
    let color = color.with_alpha_scaled(opacity * alpha);
    if color.a <= 0.0 {
        return None;
    }
    let (dx, dy) = if props::get(layer, "_shadowSet") == 0 {
        (0.0, -3.0)
    } else {
        (f(layer, "_shadowW"), f(layer, "_shadowH"))
    };
    let shape = props::get(layer, "shadowPath");
    let path = if shape != 0 {
        let b = geometry(layer).bounds;
        let p = crate::graphics::Placement::translate(rect.x - b.x + dx, rect.y - b.y + dy);
        crate::coregraphics::path::data(shape)
            .els
            .iter()
            .map(|el| el.placed(&p))
            .collect()
    } else if background.is_some_and(|c| c.a > 0.0) || f(layer, "borderWidth") > 0.0 {
        rounded_rect(rect.offset(dx, dy), radii)
    } else {
        return None;
    };
    Some(DrawOp::Shadow {
        path,
        color,
        blur: f(layer, "shadowRadius").max(0.0) / 2.0,
        clip,
    })
}

/// The affine part of a layer's `transform` (or of its view's
/// `transform`), about its anchor point, as a [`DrawOp::PushTransform`]
/// matrix for a layer whose frame on the screen is `rect`; `None` for the
/// identity.
pub(crate) fn screen_transform(layer: Id, rect: Rect) -> Option<[f64; 6]> {
    if layer == 0 {
        return None;
    }
    let v = view_of(layer);
    let [a, b, c, d, tx, ty] = if v != 0 && props::get(v, "_tset") != 0 {
        view::view_transform(v)
    } else {
        let t = stored_transform(layer, "_transform");
        [t[0], t[1], t[4], t[5], t[12], t[13]]
    };
    if [a, b, c, d, tx, ty] == [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] {
        return None;
    }
    let anchor = geometry(layer).anchor;
    let (px, py) = (
        rect.x + rect.width * anchor.x,
        rect.y + rect.height * anchor.y,
    );
    // Translate the anchor to the origin, transform, translate back.
    Some([
        a,
        b,
        c,
        d,
        px + tx - (a * px + c * py),
        py + ty - (b * px + d * py),
    ])
}

/// Draws a view's background (through its layer, if it has one) into
/// `rect`.
pub(crate) fn draw_view_background(
    view: Id,
    rect: Rect,
    background: Id,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let layer = props::get(view, "_layer");
    match style::pattern_image(background) {
        // The tiles, then the layer's contents and border over them.
        Some(img) if tile_pattern(img, rect, alpha, clip, ops) => {
            draw_box(layer, rect, None, alpha, clip, ops)
        }
        _ => draw_box(layer, rect, cg(background), alpha, clip, ops),
    }
    // A view whose `layerClass` is CAGradientLayer draws its gradient over
    // the background, inside the layer's rounded corners.
    if layer != 0 && objc::is_kind_of(layer, "CAGradientLayer") {
        if let Some(op) = gradient::draw(layer, rect, alpha, clip) {
            let round = rounded_clip(layer, rect);
            if let Some(path) = &round {
                ops.push(DrawOp::PushClip {
                    path: path.clone(),
                    even_odd: false,
                });
            }
            ops.push(op);
            if round.is_some() {
                ops.push(DrawOp::PopClip);
            }
        }
    }
}

/// The most tiles a pattern background draws; more falls back to its
/// average colour.
const MAX_TILES: f64 = 4096.0;

/// Tiles `img` across `rect` from its top left, as a pattern colour
/// fills. Returns false, drawing nothing, when there would be too many
/// tiles.
fn tile_pattern(
    img: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) -> bool {
    let origin = Point {
        x: rect.x,
        y: rect.y,
    };
    tile_pattern_from(img, origin, rect, alpha, clip, false, ops)
}

/// Tiles `img` across `area`, with tiles placed from `origin` (the
/// pattern's phase, which may lie outside `area`). `flipped` draws each
/// tile upside down: Core Animation draws a pattern `CGColor` in Core
/// Graphics' space, whose y axis points up, so a layer's border or stroke
/// in one shows its image mirrored, with `origin` at the layer's bottom.
/// An op of a tile drawn upside down: `Placement` already puts it in its
/// flipped place, standardised, so only an image's pixels are left to
/// flip.
fn upright(op: DrawOp) -> DrawOp {
    match op {
        DrawOp::Image {
            rect,
            bitmap,
            alpha,
            clip,
        } => DrawOp::Image {
            rect,
            bitmap: uikit::image::flipped(&bitmap),
            alpha,
            clip,
        },
        op => op,
    }
}

fn tile_pattern_from(
    img: Id,
    origin: Point,
    area: Rect,
    alpha: f64,
    clip: Option<Rect>,
    flipped: bool,
    ops: &mut Vec<DrawOp>,
) -> bool {
    let s = uikit::image::image_size(img);
    if s.width <= 0.0 || s.height <= 0.0 {
        return false;
    }
    let (col0, row0) = (
        ((area.x - origin.x) / s.width).floor(),
        ((area.y - origin.y) / s.height).floor(),
    );
    let (col1, row1) = (
        ((area.x + area.width - origin.x) / s.width).ceil(),
        ((area.y + area.height - origin.y) / s.height).ceil(),
    );
    let (cols, rows) = (col1 - col0, row1 - row0);
    if cols * rows > MAX_TILES {
        return false;
    }
    let clip = Some(clip.map_or(area, |c| c.intersection(&area).unwrap_or_default()));
    for row in 0..rows as usize {
        for col in 0..cols as usize {
            let tile = Rect::new(
                origin.x + (col0 + col as f64) * s.width,
                origin.y + (row0 + row as f64) * s.height,
                s.width,
                s.height,
            );
            // A tile Core Animation draws upside down is placed flipped,
            // rather than drawn through a flipping transform: a transform
            // draws the tile at its unflipped place first, which loses it
            // where that falls outside the screen. Firefox's selected tab
            // lost the top of its gradient border that way, which the
            // tile above the cell draws.
            let p = if flipped {
                crate::graphics::Placement {
                    sx: 1.0,
                    sy: -1.0,
                    dx: 0.0,
                    dy: 2.0 * tile.y + tile.height,
                }
            } else {
                crate::graphics::Placement::translate(0.0, 0.0)
            };
            ops.extend(uikit::image::image_ops(img, tile).iter().map(|op| {
                let op = op.placed(&p, alpha, clip);
                if flipped {
                    upright(op)
                } else {
                    op
                }
            }));
        }
    }
    true
}

/// Draws a sublayer added to a view's layer, in the view's bounds
/// coordinates whose origin is at `inner` on the screen.
pub(crate) fn draw_view_sublayer(
    sub: Id,
    inner: Point,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    draw_layer(sub, inner, alpha, clip, ops);
}

fn draw_layer(layer: Id, origin: Point, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    if props::get(layer, "isHidden") != 0 {
        return;
    }
    let alpha = alpha * f(layer, "opacity");
    if alpha <= 0.0 {
        return;
    }
    let g = geometry(layer);
    let rect = frame_of(g).offset(origin.x, origin.y);
    let transform = screen_transform(layer, rect);
    if let Some(matrix) = transform {
        ops.push(DrawOp::PushTransform { matrix });
    }
    let background = props::get(layer, "backgroundColor");
    let shape_mask = mask_clip(layer, rect);
    if let Some(op) = &shape_mask {
        ops.push(op.clone());
    }
    draw_box(layer, rect, cg(background), alpha, clip, ops);
    let masks = props::get(layer, "masksToBounds") != 0;
    let round = if masks {
        rounded_clip(layer, rect)
    } else {
        None
    };
    if let Some(path) = &round {
        ops.push(DrawOp::PushClip {
            path: path.clone(),
            even_odd: false,
        });
    }
    if objc::is_kind_of(layer, "CAGradientLayer") {
        if let Some(op) = gradient::draw(layer, rect, alpha, clip) {
            ops.push(op);
        }
    }
    if objc::is_kind_of(layer, "CAShapeLayer") {
        draw_shape(layer, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(layer, "CATextLayer") {
        crate::uikit::view::text_layer_ops(layer, rect, alpha, clip, ops);
    }
    let clip = if masks {
        Some(clip.map_or(rect, |c| c.intersection(&rect).unwrap_or_default()))
    } else {
        clip
    };
    let inner = Point {
        x: rect.x - g.bounds.x,
        y: rect.y - g.bounds.y,
    };
    // A replicator draws its sublayers `instanceCount` times, each copy
    // moved by `instanceTransform` from the last; only its translation is
    // applied.
    let copies = if objc::is_kind_of(layer, "CAReplicatorLayer") {
        props::get(layer, "instanceCount") as i64
    } else {
        1
    };
    let step = stored_transform(layer, "_instanceTransform");
    for k in 0..copies.max(0) {
        let at = Point {
            x: inner.x + step[12] * k as f64,
            y: inner.y + step[13] * k as f64,
        };
        for sub in sublayers(layer) {
            draw_layer(sub, at, alpha, clip, ops);
        }
    }
    if round.is_some() {
        ops.push(DrawOp::PopClip);
    }
    if shape_mask.is_some() {
        ops.push(DrawOp::PopClip);
    }
    if transform.is_some() {
        ops.push(DrawOp::PopTransform);
    }
}

/// A shape layer's path, in its bounds at `rect` on the screen: filled
/// with `fillColor`, then stroked with
/// `strokeColor` `lineWidth` points wide, dashed by `lineDashPattern`.
/// `strokeStart` and `strokeEnd` aren't applied yet.
fn draw_shape(layer: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let path = props::get(layer, "path");
    if path == 0 {
        return;
    }
    let g = geometry(layer);
    let p = crate::graphics::Placement::translate(rect.x - g.bounds.x, rect.y - g.bounds.y);
    let els: Vec<_> = crate::coregraphics::path::data(path)
        .els
        .iter()
        .map(|el| el.placed(&p))
        .collect();
    if let Some(fill) = cg(props::get(layer, "fillColor")) {
        ops.push(DrawOp::Path {
            path: els.clone(),
            color: fill.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
    let width = f(layer, "lineWidth");
    let stroke_color = props::get(layer, "strokeColor");
    let pattern = if stroke_color == 0 {
        0
    } else {
        props::get(stroke_color, "_patternImage")
    };
    let dashed = props::get(layer, "lineDashPattern") != 0;
    if width > 0.0 && pattern != 0 && !dashed {
        // A pattern colour's stroke shows its image, tiled from the
        // layer's origin, through the area the stroke covers.
        let data = crate::coregraphics::path::PathData {
            els: els.clone(),
            ..Default::default()
        };
        let outline = crate::coregraphics::path::stroked(&data, width);
        let points: Vec<Point> = outline.flatten().into_iter().flatten().collect();
        if let Some(area) = bounds_of(&points) {
            let origin = Point {
                x: rect.x - g.bounds.x,
                y: rect.y - g.bounds.y + g.bounds.height,
            };
            let mut tiles = Vec::new();
            if tile_pattern_from(pattern, origin, area, alpha, clip, true, &mut tiles) {
                ops.push(DrawOp::PushClip {
                    path: outline.els,
                    even_odd: false,
                });
                ops.extend(tiles);
                ops.push(DrawOp::PopClip);
                return;
            }
        }
    }
    if let Some(color) = cg(stroke_color).filter(|_| width > 0.0) {
        let mut stroke = Stroke::solid(width);
        stroke.round_cap =
            foundation::string_value(props::get(layer, "lineCap")).as_deref() == Some("round");
        // The first on and off lengths of the dash pattern.
        let pattern: Vec<f64> =
            foundation::collections::items(props::get(layer, "lineDashPattern"))
                .into_iter()
                .filter_map(foundation::value::number_value)
                .map(|n| n.as_f64())
                .collect();
        if let Some(&on) = pattern.first() {
            stroke.dash = Some(crate::graphics::Dash {
                on,
                off: pattern.get(1).copied().unwrap_or(on),
                phase: f(layer, "lineDashPhase"),
            });
        }
        ops.push(DrawOp::Path {
            path: els,
            color: color.with_alpha_scaled(alpha),
            stroke: Some(stroke),
            clip,
        });
    }
}

/// The smallest rectangle holding `points`.
fn bounds_of(points: &[Point]) -> Option<Rect> {
    let first = points.first()?;
    let (mut x0, mut y0, mut x1, mut y1) = (first.x, first.y, first.x, first.y);
    for p in points {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    Some(Rect::new(x0, y0, x1 - x0, y1 - y0))
}

/// The clip for a layer whose `mask` is a `CAShapeLayer`: the shape's path,
/// placed in the masked layer's bounds at `rect` on the screen. Other masks
/// aren't drawn yet.
pub(crate) fn mask_clip(layer: Id, rect: Rect) -> Option<DrawOp> {
    let mask = props::get(layer, "mask");
    if mask == 0 {
        return None;
    }
    if objc::is_kind_of(mask, "CAGradientLayer") {
        let g = geometry(layer);
        let origin = Point {
            x: rect.x - g.bounds.x,
            y: rect.y - g.bounds.y,
        };
        return gradient::mask_op(mask, origin);
    }
    if !objc::is_kind_of(mask, "CAShapeLayer") {
        return None;
    }
    let path = props::get(mask, "path");
    if path == 0 {
        return None;
    }
    let g = geometry(layer);
    let at = frame_of(geometry(mask));
    let p = crate::graphics::Placement::translate(
        rect.x - g.bounds.x + at.x,
        rect.y - g.bounds.y + at.y,
    );
    let els = crate::coregraphics::path::data(path).els;
    let even_odd =
        foundation::string_value(props::get(mask, "fillRule")).as_deref() == Some("even-odd");
    Some(DrawOp::PushClip {
        path: els.iter().map(|el| el.placed(&p)).collect(),
        even_odd,
    })
}

/// The outline that a layer with rounded corners clips its contents to
/// when it masks to its bounds (or its view clips to bounds), in screen
/// points: `None` without rounded corners, where the rectangle clip is
/// enough.
pub(crate) fn rounded_clip(layer: Id, rect: Rect) -> Option<Vec<crate::graphics::PathEl>> {
    if layer == 0 {
        return None;
    }
    let r = radii(layer);
    r.iter().any(|&x| x > 0.0).then(|| rounded_rect(rect, r))
}

/// `contentsCenter`, in the unit coordinates of the contents image; the
/// whole image (so it all stretches) by default.
fn contents_center(layer: Id) -> Rect {
    if props::get(layer, "_ccSet") == 0 {
        return Rect::new(0.0, 0.0, 1.0, 1.0);
    }
    Rect::new(
        f(layer, "_ccX"),
        f(layer, "_ccY"),
        f(layer, "_ccW"),
        f(layer, "_ccH"),
    )
}

/// Draws a contents image into `rect` as a nine-part image: the parts
/// outside `contentsCenter` keep their size in points (at the image's own
/// scale) and the centre stretches, as with `kCAGravityResize`.
fn draw_contents_image(
    layer: Id,
    image: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let size = uikit::image::image_size(image);
    if size.width <= 0.0 || size.height <= 0.0 || rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    let source = uikit::image::image_ops(image, Rect::new(0.0, 0.0, size.width, size.height));
    let c = contents_center(layer);
    // Column and row edges, in the image and on the screen.
    let edges = |len: f64, start: f64, span: f64, out_start: f64, out_len: f64| {
        let (a, b) = (
            (start * len).clamp(0.0, len),
            ((start + span) * len).clamp(0.0, len),
        );
        // The fixed parts shrink together when the destination is too small.
        let fixed = a + (len - b);
        let k = if fixed > out_len && fixed > 0.0 {
            out_len / fixed
        } else {
            1.0
        };
        (
            [0.0, a, b, len],
            [
                out_start,
                out_start + a * k,
                out_start + out_len - (len - b) * k,
                out_start + out_len,
            ],
        )
    };
    let (sx, dx) = edges(size.width, c.x, c.width, rect.x, rect.width);
    let (sy, dy) = edges(size.height, c.y, c.height, rect.y, rect.height);
    for j in 0..3 {
        for i in 0..3 {
            let (sw, sh) = (sx[i + 1] - sx[i], sy[j + 1] - sy[j]);
            let cell = Rect::new(dx[i], dy[j], dx[i + 1] - dx[i], dy[j + 1] - dy[j]);
            if cell.width <= 0.0 || cell.height <= 0.0 {
                continue;
            }
            // A zero-size source part (a one-pixel centre at the edge)
            // stretches the line next to it.
            let (scale_x, scale_y) = (
                if sw > 0.0 { cell.width / sw } else { 1.0 },
                if sh > 0.0 { cell.height / sh } else { 1.0 },
            );
            let p = crate::graphics::Placement {
                sx: scale_x,
                sy: scale_y,
                dx: cell.x - sx[i] * scale_x,
                dy: cell.y - sy[j] * scale_y,
            };
            let cell_clip = crate::graphics::clip_intersection(Some(cell), clip);
            ops.extend(source.iter().map(|op| op.placed(&p, alpha, cell_clip)));
        }
    }
}

// ---- Methods -----------------------------------------------------------------------

fn init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    set_f(obj, "_anchorX", 0.5);
    set_f(obj, "_anchorY", 0.5);
    ret(m, obj)
}

/// Getters and setters that a view-backed layer shares with its view.
fn background(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let v = view_of(obj);
    if v == 0 {
        let c = props::get(obj, "backgroundColor");
        return ret(m, c);
    }
    let ui = view::view(v, |d| d.background);
    if ui == 0 {
        return ret(m, 0);
    }
    let c = objc::send(m, ui, "CGColor", &[])?;
    ret(m, c)
}

fn set_background(m: &mut dyn Machine) -> Result<()> {
    let (obj, c) = (m.x(0), m.x(2));
    let v = view_of(obj);
    if v == 0 {
        return props::set_object(m, obj, "backgroundColor", c);
    }
    let ui = match cg(c) {
        Some(color) => style::new_color(color),
        None => 0,
    };
    let old = view::view(v, |d| std::mem::replace(&mut d.background, ui));
    objc::release(m, old)
}

fn opacity(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let v = view_of(obj);
    let a = if v == 0 {
        f(obj, "opacity")
    } else {
        view::view(v, |d| d.alpha)
    };
    // `opacity` is a float.
    m.set_d(0, props::as_float_reg(a));
    Ok(())
}

fn set_opacity(m: &mut dyn Machine) -> Result<()> {
    let (obj, a) = (m.x(0), props::float_bits(m.d(0)));
    let v = view_of(obj);
    if v == 0 {
        set_f(obj, "opacity", a);
    } else {
        view::view(v, |d| d.alpha = a.clamp(0.0, 1.0));
    }
    Ok(())
}

fn shared_bool(m: &mut dyn Machine, set: bool) -> Result<()> {
    let obj = m.x(0);
    let sel = objc::sel_name(m.x(1));
    let hidden = sel.contains("idden");
    let key = if hidden { "isHidden" } else { "masksToBounds" };
    let v = view_of(obj);
    if set {
        let b = uikit::bool_arg(m, 2);
        if v == 0 {
            props::set_raw(obj, key, b as u64);
        } else {
            view::view(v, |d| if hidden { d.hidden = b } else { d.clips = b });
        }
        return Ok(());
    }
    let b = if v == 0 {
        props::get(obj, key) != 0
    } else {
        view::view(v, |d| if hidden { d.hidden } else { d.clips })
    };
    ret(m, b as u64)
}

/// `CATransform3D` is 16 doubles, passed by reference and returned through
/// `x8`.
fn ret_transform(m: &mut dyn Machine, t: &[f64; 16]) -> Result<()> {
    let out = m.x(8);
    for (i, v) in t.iter().enumerate() {
        // SAFETY: the caller passes room for a CATransform3D in x8.
        unsafe { crate::mem::write(out + 8 * i as u64, *v) };
    }
    Ok(())
}

fn identity3d() -> [f64; 16] {
    std::array::from_fn(|i| if i % 5 == 0 { 1.0 } else { 0.0 })
}

/// The transform stored under `key`, or the identity.
fn stored_transform(obj: Id, key: &str) -> [f64; 16] {
    let p = props::get(obj, key);
    if p == 0 {
        identity3d()
    } else {
        // SAFETY: `key` holds a 128-byte buffer this module made.
        std::array::from_fn(|i| unsafe { crate::mem::read(p + 8 * i as u64) })
    }
}

fn store_transform(obj: Id, key: &str, src: u64) {
    let mut p = props::get(obj, key);
    if p == 0 {
        p = crate::mem::leak(128);
        props::set_raw(obj, key, p);
    }
    // SAFETY: the caller passes a CATransform3D by reference; `p` holds 128 bytes.
    unsafe { std::ptr::copy_nonoverlapping(src as *const u8, p as *mut u8, 128) };
}

fn transform(m: &mut dyn Machine) -> Result<()> {
    let t = stored_transform(m.x(0), "_transform");
    ret_transform(m, &t)
}

fn set_transform(m: &mut dyn Machine) -> Result<()> {
    let (obj, src) = (m.x(0), m.x(2));
    let mut p = props::get(obj, "_transform");
    if p == 0 {
        p = crate::mem::leak(128);
        props::set_raw(obj, "_transform", p);
    }
    // SAFETY: the caller passes a CATransform3D by reference; `p` holds 128 bytes.
    unsafe { std::ptr::copy_nonoverlapping(src as *const u8, p as *mut u8, 128) };
    Ok(())
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let layer = define_class("CALayer", Some(nsobject), true);
    super::animation::extra_keys(layer);
    props::scalars(
        layer,
        &[
            ("delegate", 0),
            ("maskedCorners", ALL_CORNERS),
            ("shouldRasterize", 0),
            ("allowsEdgeAntialiasing", 0),
            ("allowsGroupOpacity", 1),
            ("isOpaque", 0),
            ("isDoubleSided", 1),
            ("isGeometryFlipped", 0),
            ("needsDisplayOnBoundsChange", 0),
            ("drawsAsynchronously", 0),
            ("edgeAntialiasingMask", 15),
            ("superlayer", 0),
        ],
    );
    props::doubles(
        layer,
        &[
            ("borderWidth", 0.0),
            ("cornerRadius", 0.0),
            ("shadowRadius", 3.0),
            ("contentsScale", 1.0),
            ("rasterizationScale", 1.0),
            ("zPosition", 0.0),
            ("anchorPointZ", 0.0),
            ("timeOffset", 0.0),
            ("beginTime", 0.0),
            ("duration", 0.0),
        ],
    );
    // These are floats, not CGFloats.
    props::floats(
        layer,
        &[
            ("opacity", 1.0),
            ("shadowOpacity", 0.0),
            ("speed", 1.0),
            ("repeatCount", 0.0),
        ],
    );
    props::objects(
        layer,
        &[
            "borderColor",
            "shadowColor",
            "shadowPath",
            "contents",
            "mask",
            "actions",
            "style",
            "filters",
            "backgroundFilters",
            "compositingFilter",
            "sublayers",
        ],
    );
    props::copies(
        layer,
        &[
            "name",
            "contentsGravity",
            "cornerCurve",
            "minificationFilter",
            "magnificationFilter",
        ],
    );
    cm(layer, "layer", |m| {
        let cls = m.x(0);
        let obj = objc::send(m, cls, "new", &[])?;
        ret(m, objc::autorelease(obj))
    });
    cm(layer, "defaultActionForKey:", |m| ret(m, 0));
    cm(layer, "needsDisplayForKey:", |m| ret(m, 0));
    for sel in ["setOpaque:", "setDoubleSided:", "setGeometryFlipped:"] {
        im(layer, sel, |m| {
            let key = match objc::sel_name(m.x(1)).as_str() {
                "setOpaque:" => "isOpaque",
                "setDoubleSided:" => "isDoubleSided",
                _ => "isGeometryFlipped",
            };
            props::set_raw(m.x(0), key, uikit::bool_arg(m, 2) as u64);
            Ok(())
        });
    }
    for (sel, func) in [
        ("init", init as HostFn),
        ("initWithLayer:", init),
        ("backgroundColor", background),
        ("setBackgroundColor:", set_background),
        ("opacity", opacity),
        ("setOpacity:", set_opacity),
        ("isHidden", |m| shared_bool(m, false)),
        ("setHidden:", |m| shared_bool(m, true)),
        ("masksToBounds", |m| shared_bool(m, false)),
        ("setMasksToBounds:", |m| shared_bool(m, true)),
        ("frame", |m| {
            let r = frame_of(geometry(m.x(0)));
            uikit::ret_rect(m, r)
        }),
        ("setFrame:", |m| {
            let (obj, r) = (m.x(0), uikit::rect_arg(m, 0));
            let mut g = geometry(obj);
            g.bounds.width = r.width;
            g.bounds.height = r.height;
            g.position = Point {
                x: r.x + r.width * g.anchor.x,
                y: r.y + r.height * g.anchor.y,
            };
            set_geometry(m, obj, g)
        }),
        ("bounds", |m| {
            let r = geometry(m.x(0)).bounds;
            uikit::ret_rect(m, r)
        }),
        ("setBounds:", |m| {
            let (obj, r) = (m.x(0), uikit::rect_arg(m, 0));
            let mut g = geometry(obj);
            g.bounds = r;
            set_geometry(m, obj, g)
        }),
        ("position", |m| {
            let p = geometry(m.x(0)).position;
            uikit::ret_point(m, p)
        }),
        ("setPosition:", |m| {
            let (obj, p) = (m.x(0), uikit::point_arg(m, 0));
            let mut g = geometry(obj);
            g.position = p;
            set_geometry(m, obj, g)
        }),
        ("anchorPoint", |m| {
            let p = geometry(m.x(0)).anchor;
            uikit::ret_point(m, p)
        }),
        ("setAnchorPoint:", |m| {
            // The position stays; the frame moves.
            let (obj, p) = (m.x(0), uikit::point_arg(m, 0));
            let mut g = geometry(obj);
            g.anchor = p;
            set_geometry(m, obj, g)
        }),
        ("shadowOffset", |m| {
            let obj = m.x(0);
            let s = if props::get(obj, "_shadowSet") == 0 {
                Size {
                    width: 0.0,
                    height: -3.0,
                }
            } else {
                Size {
                    width: f(obj, "_shadowW"),
                    height: f(obj, "_shadowH"),
                }
            };
            uikit::ret_size(m, s)
        }),
        ("setShadowOffset:", |m| {
            let (obj, s) = (m.x(0), uikit::size_arg(m, 0));
            props::set_raw(obj, "_shadowSet", 1);
            set_f(obj, "_shadowW", s.width);
            set_f(obj, "_shadowH", s.height);
            Ok(())
        }),
        ("contentsRect", |m| {
            uikit::ret_rect(m, Rect::new(0.0, 0.0, 1.0, 1.0))
        }),
        ("setContentsRect:", |_| Ok(())),
        ("contentsCenter", |m| {
            let r = contents_center(m.x(0));
            uikit::ret_rect(m, r)
        }),
        ("setContentsCenter:", |m| {
            let (obj, r) = (m.x(0), uikit::rect_arg(m, 0));
            for (k, v) in [
                ("_ccX", r.x),
                ("_ccY", r.y),
                ("_ccW", r.width),
                ("_ccH", r.height),
            ] {
                set_f(obj, k, v);
            }
            props::set_raw(obj, "_ccSet", 1);
            Ok(())
        }),
        ("transform", transform),
        ("setTransform:", set_transform),
        ("sublayerTransform", |m| ret_transform(m, &identity3d())),
        ("setSublayerTransform:", |_| Ok(())),
        ("affineTransform", |m| {
            let out = m.x(8);
            for (i, v) in [1.0, 0.0, 0.0, 1.0, 0.0, 0.0].into_iter().enumerate() {
                // SAFETY: the caller passes room for a CGAffineTransform.
                unsafe { crate::mem::write(out + 8 * i as u64, v) };
            }
            Ok(())
        }),
        ("setAffineTransform:", |_| Ok(())),
        ("addSublayer:", |m| {
            let (obj, sub) = (m.x(0), m.x(2));
            insert_sublayer(m, obj, sub, At::End)
        }),
        ("insertSublayer:atIndex:", |m| {
            let (obj, sub, i) = (m.x(0), m.x(2), m.x(3) as u32 as usize);
            insert_sublayer(m, obj, sub, At::Index(i))
        }),
        ("insertSublayer:above:", |m| {
            let (obj, sub, other) = (m.x(0), m.x(2), m.x(3));
            insert_sublayer(m, obj, sub, At::Above(other))
        }),
        ("insertSublayer:below:", |m| {
            let (obj, sub, other) = (m.x(0), m.x(2), m.x(3));
            insert_sublayer(m, obj, sub, At::Below(other))
        }),
        ("replaceSublayer:with:", |m| {
            let (obj, old, new) = (m.x(0), m.x(2), m.x(3));
            insert_sublayer(m, obj, new, At::Below(old))?;
            remove_from_superlayer(m, old)
        }),
        ("removeFromSuperlayer", |m| {
            let obj = m.x(0);
            remove_from_superlayer(m, obj)
        }),
        ("setSublayers:", |m| {
            let (obj, list) = (m.x(0), m.x(2));
            for sub in sublayers(obj) {
                remove_from_superlayer(m, sub)?;
            }
            let new = if list == 0 {
                Vec::new()
            } else {
                foundation::collections::items(list)
            };
            for sub in new {
                insert_sublayer(m, obj, sub, At::End)?;
            }
            Ok(())
        }),
        ("setNeedsDisplay", |_| Ok(())),
        ("setNeedsDisplayInRect:", |_| Ok(())),
        ("displayIfNeeded", |_| Ok(())),
        ("needsDisplay", |m| ret(m, 0)),
        ("display", |_| Ok(())),
        ("drawInContext:", |_| Ok(())),
        // Draws the layer's view, with its subviews, into a context in the
        // layer's coordinates. Firefox draws its letter site icons this
        // way: a label's layer rendered into an image context.
        ("renderInContext:", |m| {
            let (obj, ctx) = (m.x(0), m.x(2));
            let v = view_of(obj);
            if v == 0 || ctx == 0 {
                return Ok(());
            }
            let (f, o) = view::view(v, |d| (d.frame, d.bounds_origin));
            let ops = view::snapshot_ops(v, Rect::new(o.x, o.y, f.width, f.height));
            let size = Size {
                width: f.width,
                height: f.height,
            };
            let rect = Rect::new(0.0, 0.0, f.width, f.height);
            crate::coregraphics::context::with(ctx, |d| d.draw_ops(&ops, size, rect));
            Ok(())
        }),
        ("setNeedsLayout", |m| {
            let v = view_of(m.x(0));
            if v != 0 {
                view::view(v, |d| d.needs_layout = true);
            }
            Ok(())
        }),
        ("layoutIfNeeded", |_| Ok(())),
        ("layoutSublayers", |_| Ok(())),
        ("needsLayout", |m| ret(m, 0)),
        ("presentationLayer", |m| {
            let v = m.x(0);
            ret(m, v)
        }),
        ("modelLayer", |m| {
            let v = m.x(0);
            ret(m, v)
        }),
        ("actionForKey:", |m| ret(m, 0)),
        ("addAnimation:forKey:", super::animation::add_animation),
        ("removeAnimationForKey:", |_| Ok(())),
        ("removeAllAnimations", |_| Ok(())),
        ("animationForKey:", |m| ret(m, 0)),
        ("animationKeys", |m| ret(m, 0)),
        ("convertPoint:toLayer:", |m| {
            let p = uikit::point_arg(m, 0);
            uikit::ret_point(m, p)
        }),
        ("convertPoint:fromLayer:", |m| {
            let p = uikit::point_arg(m, 0);
            uikit::ret_point(m, p)
        }),
        ("convertRect:toLayer:", |m| {
            let r = uikit::rect_arg(m, 0);
            uikit::ret_rect(m, r)
        }),
        ("convertRect:fromLayer:", |m| {
            let r = uikit::rect_arg(m, 0);
            uikit::ret_rect(m, r)
        }),
        ("containsPoint:", |m| {
            let (obj, p) = (m.x(0), uikit::point_arg(m, 0));
            let b = geometry(obj).bounds;
            let v = p.x >= b.x && p.y >= b.y && p.x < b.max_x() && p.y < b.max_y();
            ret(m, v as u64)
        }),
        ("hitTest:", |m| ret(m, 0)),
        ("preferredFrameSize", |m| {
            let b = geometry(m.x(0)).bounds;
            uikit::ret_size(
                m,
                Size {
                    width: b.width,
                    height: b.height,
                },
            )
        }),
    ] {
        im(layer, sel, func);
    }

    // Subclasses whose own drawing isn't done yet keep their properties.
    let shape = define_class("CAShapeLayer", Some(layer), true);
    props::objects(
        shape,
        &["path", "fillColor", "strokeColor", "lineDashPattern"],
    );
    props::copies(shape, &["fillRule", "lineCap", "lineJoin"]);
    props::doubles(
        shape,
        &[
            ("lineWidth", 1.0),
            ("miterLimit", 10.0),
            ("lineDashPhase", 0.0),
            ("strokeStart", 0.0),
            ("strokeEnd", 1.0),
        ],
    );
    let gradient = define_class("CAGradientLayer", Some(layer), true);
    props::objects(gradient, &["colors", "locations"]);
    props::copies(gradient, &["type"]);
    gradient::setup(gradient);
    let text = define_class("CATextLayer", Some(layer), true);
    props::objects(text, &["string", "font", "foregroundColor"]);
    props::doubles(text, &[("fontSize", 36.0)]);
    props::copies(text, &["alignmentMode", "truncationMode"]);
    props::scalars(
        text,
        &[("wrapped", 0), ("allowsFontSubpixelQuantization", 0)],
    );
    objc::add_method(text, "isWrapped", |m| {
        let v = props::get(m.x(0), "wrapped");
        ret(m, v)
    });
    let replicator = define_class("CAReplicatorLayer", Some(layer), true);
    props::scalars(replicator, &[("instanceCount", 1)]);
    props::doubles(replicator, &[("instanceDelay", 0.0)]);
    props::objects(replicator, &["instanceColor"]);
    im(replicator, "instanceTransform", |m| {
        let t = stored_transform(m.x(0), "_instanceTransform");
        ret_transform(m, &t)
    });
    im(replicator, "setInstanceTransform:", |m| {
        store_transform(m.x(0), "_instanceTransform", m.x(2));
        Ok(())
    });
    define_class("CATransformLayer", Some(layer), true);
    define_class("CAEmitterLayer", Some(layer), true);
}

/// The rim of a Liquid Glass view: a faint dark edge, darker where the
/// shape turns at its ends, with a thin light line just inside it. In the
/// iOS 27.2 Simulator, Firefox's tab tray selector reads 223 along its
/// top edge and 167 at its round ends over a 247 background, with 255
/// just inside.
fn glass_rim(
    rect: Rect,
    radii: [f64; 4],
    alpha: f64,
    dark: bool,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let inset = |d: f64| {
        let r = Rect::new(
            rect.x + d,
            rect.y + d,
            (rect.width - 2.0 * d).max(0.0),
            (rect.height - 2.0 * d).max(0.0),
        );
        rounded_rect(r, radii.map(|x| (x - d).max(0.0)))
    };
    if dark {
        dark_glass_rim(rect, radii, alpha, clip, ops, &inset);
        return;
    }
    light_glass_rim(rect, radii, alpha, clip, ops, &inset);
}

/// Half-point slices across a capsule: each round end from a point
/// outside it to where its curve meets the straight edge, with `t` from 0
/// at the tip to 1 there, then the straight middle at 1. A rim drawn a
/// slice at a time changes gradually round the ends, with no seam.
fn rim_slices(rect: Rect, radii: [f64; 4], clip: Option<Rect>) -> Vec<(Rect, f64)> {
    const STEP: f64 = 0.5;
    let reach = radii[0].min(rect.width / 2.0);
    let tall = |x: f64, w: f64| Rect::new(x, rect.y - 1.0, w, rect.height + 2.0);
    let mut slices: Vec<(Rect, f64)> = Vec::new();
    if reach > 0.0 {
        let mut d = -1.0;
        while d < reach {
            let t = (d.max(0.0) + STEP / 2.0).min(reach) / reach;
            slices.push((tall(rect.x + d, STEP), t));
            slices.push((tall(rect.x + rect.width - d - STEP, STEP), t));
            d += STEP;
        }
    }
    let middle = (rect.width - 2.0 * reach).max(0.0);
    slices.push((tall(rect.x + reach, middle), 1.0));
    slices
        .into_iter()
        .filter_map(|(band, t)| {
            let band = match clip {
                Some(c) => c.intersection(&band)?,
                None => band,
            };
            (band.width > 0.0).then_some((band, t))
        })
        .collect()
}

/// The light rim, as the iOS 27.2 Simulator shows Firefox's tab tray
/// selector over (247,246,251): along the straight edges a faint line
/// (233 then 223) just outside the view's bounds, with two pixels of
/// white just inside them; round the ends
/// the white fades out and the line darkens to 167 at the tips. Both
/// change a half-point slice at a time, so the ends have no seam.
fn light_glass_rim(
    rect: Rect,
    radii: [f64; 4],
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
    inset: &dyn Fn(f64) -> Vec<crate::graphics::PathEl>,
) {
    const OUTLINE: f64 = 0.1;
    const SHEEN: f64 = 1.0;
    const EDGE: f64 = 0.28;
    ops.push(DrawOp::Path {
        path: inset(-0.33),
        color: Color::rgba(0.0, 0.0, 0.0, OUTLINE * alpha),
        stroke: Some(Stroke::solid(0.5)),
        clip,
    });
    for (band, t) in rim_slices(rect, radii, clip) {
        let sheen = SHEEN * t * t;
        if sheen > 0.01 {
            ops.push(DrawOp::Path {
                path: inset(0.33),
                color: Color::rgba(1.0, 1.0, 1.0, sheen * alpha),
                stroke: Some(Stroke::solid(0.67)),
                clip: Some(band),
            });
        }
        let edge = EDGE * (1.0 - t).powf(1.5);
        if edge > 0.01 {
            ops.push(DrawOp::Path {
                path: inset(-0.25),
                color: Color::rgba(0.0, 0.0, 0.0, edge * alpha),
                stroke: Some(Stroke::solid(0.5)),
                clip: Some(band),
            });
        }
    }
}

/// The glass rim under the dark appearance, as Firefox's private tab tray
/// selector bar shows it in the iOS 27.2 Simulator: a soft sheen a point
/// wide that runs all the way round, fainter around the round ends, and
/// a dark edge just outside the ends that fades in towards their tips.
/// Both change gradually, a half-point slice at a time, so the ends have
/// no visible seam.
fn dark_glass_rim(
    rect: Rect,
    radii: [f64; 4],
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
    inset: &dyn Fn(f64) -> Vec<crate::graphics::PathEl>,
) {
    const SHEEN: f64 = 0.22;
    const EDGE: f64 = 0.8;
    for (band, t) in rim_slices(rect, radii, clip) {
        ops.push(DrawOp::Path {
            path: inset(0.5),
            color: Color::rgba(1.0, 1.0, 1.0, SHEEN * (0.35 + 0.65 * t) * alpha),
            stroke: Some(Stroke::solid(1.0)),
            clip: Some(band),
        });
        let edge = EDGE * (1.0 - t).powi(2);
        if edge > 0.01 {
            ops.push(DrawOp::Path {
                path: inset(-0.4),
                color: Color::rgba(0.0, 0.0, 0.0, edge * alpha),
                stroke: Some(Stroke::solid(0.8)),
                clip: Some(band),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The dark rim's sheen and end edge change a little at a time round
    /// a capsule's ends, with no seam where the curve meets the straight
    /// edge: the selector bar of Firefox's private tab tray.
    #[test]
    fn dark_rim_fades_round_the_ends() {
        let rect = Rect::new(16.0, 727.0, 370.0, 45.0);
        let r = rect.height / 2.0;
        let mut ops = Vec::new();
        glass_rim(rect, [r; 4], 1.0, true, None, &mut ops);
        // Left end first: each slice's sheen, by its left edge.
        let mut sheen: Vec<(f64, f64)> = ops
            .iter()
            .filter_map(|op| match op {
                DrawOp::Path {
                    color,
                    clip: Some(c),
                    ..
                } if color.r == 1.0 && c.x < rect.x + r => Some((c.x, color.a)),
                _ => None,
            })
            .collect();
        sheen.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(sheen.len() > 20, "{sheen:?}");
        let steps = sheen.windows(2).map(|w| (w[1].1 - w[0].1).abs());
        assert!(steps.fold(0.0, f64::max) < 0.02, "{sheen:?}");
        // It brightens towards the straight edge, where the middle's full
        // sheen continues it.
        assert!(sheen[0].1 < sheen.last().unwrap().1);
        let edges: Vec<f64> = ops
            .iter()
            .filter_map(|op| match op {
                DrawOp::Path {
                    color,
                    clip: Some(c),
                    ..
                } if color.r == 0.0 && c.x < rect.x + r => Some(color.a),
                _ => None,
            })
            .collect();
        assert!(
            edges.windows(2).all(|w| (w[1] - w[0]).abs() < 0.1),
            "{edges:?}"
        );
    }

    /// The light rim also changes a little at a time round a capsule's
    /// ends: its white line fades out and its dark edge fades in towards
    /// the tips, with no seam where the curve meets the straight edge
    /// (Firefox's tab tray selector in light mode).
    #[test]
    fn light_rim_fades_round_the_ends() {
        let rect = Rect::new(16.0, 727.0, 370.0, 45.0);
        let r = rect.height / 2.0;
        let mut ops = Vec::new();
        glass_rim(rect, [r; 4], 1.0, false, None, &mut ops);
        let by_x = |white: bool| {
            let mut v: Vec<(f64, f64)> = ops
                .iter()
                .filter_map(|op| match op {
                    DrawOp::Path {
                        color,
                        clip: Some(c),
                        ..
                    } if (color.r == 1.0) == white && c.x < rect.x + r => Some((c.x, color.a)),
                    _ => None,
                })
                .collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            v
        };
        let sheen = by_x(true);
        assert!(sheen.len() > 20, "{sheen:?}");
        assert!(sheen
            .windows(2)
            .all(|w| w[1].1 >= w[0].1 && w[1].1 - w[0].1 < 0.1));
        assert!(sheen.last().unwrap().1 > 0.9);
        let edges = by_x(false);
        assert!(edges.len() > 10, "{edges:?}");
        assert!(edges
            .windows(2)
            .all(|w| w[1].1 <= w[0].1 && w[0].1 - w[1].1 < 0.05));
        assert!(edges[0].1 > 0.2);
    }
}
