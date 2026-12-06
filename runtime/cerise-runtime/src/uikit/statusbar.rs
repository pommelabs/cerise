//! The status bar: the system draws it over the app in the top safe-area
//! inset, as iOS does. It shows what a Simulator screenshot shows (the
//! time 9:41, full signal and Wi-Fi, a charging battery), in dark or light
//! content as the app's view controllers prefer.
//!
//! The shapes are drawn from their positions and sizes in a Simulator
//! screenshot of an iPhone 16 Pro (402 × 874 points), measured in points
//! from the screen's left and right edges and the top safe-area inset, so
//! they follow other screen widths.

use crate::graphics::{Color, DrawOp, PathEl, Point, Rect};
use crate::text::{self, Face, Weight};

/// The text and glyph colour of `UIStatusBarStyleDarkContent`.
const DARK: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};
const LIGHT: Color = Color {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};
/// The charging battery's fill: the system green.
const GREEN: Color = Color {
    r: 52.0 / 255.0,
    g: 199.0 / 255.0,
    b: 89.0 / 255.0,
    a: 1.0,
};

/// How the status bar looks: hidden, or with light content (on a dark
/// background) or dark content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
    Hidden,
}

crate::process_local! {
    static APPEARANCE: crate::process::Cell<Appearance> = const { crate::process::Cell::new(Appearance::Dark) };
}

/// Sets how the status bar looks from now on.
pub(crate) fn set_appearance(a: Appearance) {
    APPEARANCE.with(|c| c.set(a));
}

fn appearance() -> Appearance {
    APPEARANCE.with(|c| c.get())
}

/// `UIStatusBarStyle` as the bar draws it: light content (1) is light,
/// default (0) and dark content (3) are dark in light mode.
pub(crate) fn appearance_for_style(style: u64) -> Appearance {
    if style == 1 {
        Appearance::Light
    } else {
        Appearance::Dark
    }
}

fn rect_path(r: Rect, radius: f64) -> Vec<PathEl> {
    let k = 0.552_284_75 * radius;
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.width, r.y + r.height);
    let p = |x, y| Point { x, y };
    vec![
        PathEl::MoveTo(p(x0 + radius, y0)),
        PathEl::LineTo(p(x1 - radius, y0)),
        PathEl::CubicTo(
            p(x1 - radius + k, y0),
            p(x1, y0 + radius - k),
            p(x1, y0 + radius),
        ),
        PathEl::LineTo(p(x1, y1 - radius)),
        PathEl::CubicTo(
            p(x1, y1 - radius + k),
            p(x1 - radius + k, y1),
            p(x1 - radius, y1),
        ),
        PathEl::LineTo(p(x0 + radius, y1)),
        PathEl::CubicTo(
            p(x0 + radius - k, y1),
            p(x0, y1 - radius + k),
            p(x0, y1 - radius),
        ),
        PathEl::LineTo(p(x0, y0 + radius)),
        PathEl::CubicTo(
            p(x0, y0 + radius - k),
            p(x0 + radius - k, y0),
            p(x0 + radius, y0),
        ),
        PathEl::Close,
    ]
}

fn fill(path: Vec<PathEl>, color: Color, clip: Rect) -> DrawOp {
    DrawOp::Path {
        path,
        color,
        stroke: None,
        clip: Some(clip),
    }
}

/// Appends an arc around `c` of radius `r` from angle `a0` to `a1`
/// (radians, y down) as cubic Béziers, from wherever the path is.
fn arc(path: &mut Vec<PathEl>, c: Point, r: f64, a0: f64, a1: f64) {
    let at = |a: f64| Point {
        x: c.x + r * a.cos(),
        y: c.y + r * a.sin(),
    };
    let n = 4;
    let step = (a1 - a0) / n as f64;
    let k = 4.0 / 3.0 * (step / 4.0).tan() * r;
    for i in 0..n {
        let (s, e) = (a0 + step * i as f64, a0 + step * (i + 1) as f64);
        let (ps, pe) = (at(s), at(e));
        path.push(PathEl::CubicTo(
            Point {
                x: ps.x - k * s.sin(),
                y: ps.y + k * s.cos(),
            },
            Point {
                x: pe.x + k * e.sin(),
                y: pe.y - k * e.cos(),
            },
            pe,
        ));
    }
}

/// A band of a fan around `c` between radii `inner` and `outer`, from
/// angle `a0` to `a1`; with no inner radius, a sector.
fn band(c: Point, outer: f64, inner: f64, a0: f64, a1: f64) -> Vec<PathEl> {
    let at = |r: f64, a: f64| Point {
        x: c.x + r * a.cos(),
        y: c.y + r * a.sin(),
    };
    let mut path = vec![PathEl::MoveTo(at(outer, a0))];
    arc(&mut path, c, outer, a0, a1);
    if inner > 0.0 {
        path.push(PathEl::LineTo(at(inner, a1)));
        arc(&mut path, c, inner, a1, a0);
    } else {
        path.push(PathEl::LineTo(c));
    }
    path.push(PathEl::Close);
    path
}

/// The ops that draw the status bar over a screen `width` points wide
/// whose top safe-area inset is `top`, or none while it's hidden or there
/// is no inset to draw it in.
pub(crate) fn ops(width: f64, top: f64) -> Vec<DrawOp> {
    let fg = match appearance() {
        Appearance::Hidden => return Vec::new(),
        Appearance::Dark => DARK,
        Appearance::Light => LIGHT,
    };
    if top < 20.0 || width < 200.0 {
        return Vec::new();
    }
    let clip = Rect::new(0.0, 0.0, width, top);
    // Everything sits on one baseline, measured from the Simulator's.
    let base = 38.7 / 62.0 * top;
    let mut out = Vec::new();

    // The time, centred in the left ear.
    let size = 17.0;
    let face = Face::system(Weight::Semibold, size);
    let line = text::shape_line(face, size, "9:41");
    let x = 72.7 - line.width / 2.0;
    out.push(DrawOp::Text {
        face,
        size,
        color: fg,
        glyphs: line
            .glyphs
            .iter()
            .map(|g| crate::graphics::Glyph {
                id: g.id,
                x: g.x + x,
                y: base,
            })
            .collect(),
        clip: Some(clip),
    });

    // Measured from the right edge.
    let right = |d: f64| width - d;
    // Four signal bars, 3.33 points wide and rising to the right.
    for (i, h) in [6.0, 8.0, 10.3, 12.7].into_iter().enumerate() {
        let x = right(114.0) + 5.33 * i as f64;
        out.push(fill(
            rect_path(Rect::new(x, base - 0.3 - h, 3.33, h), 1.0),
            fg,
            clip,
        ));
    }

    // Wi-Fi: a dot and two bands of a fan, opening upwards.
    let centre = Point {
        x: right(79.2),
        y: base - 0.3,
    };
    let (a0, a1) = (
        -std::f64::consts::FRAC_PI_4 * 3.0,
        -std::f64::consts::FRAC_PI_4,
    );
    // The two outer bands are round-capped strokes; the dot a sector.
    for r in [11.4, 6.9] {
        let (s0, s1) = (a0 + 0.06, a1 - 0.06);
        let mut path = vec![PathEl::MoveTo(Point {
            x: centre.x + r * s0.cos(),
            y: centre.y + r * s0.sin(),
        })];
        arc(&mut path, centre, r, s0, s1);
        out.push(DrawOp::Path {
            path,
            color: fg,
            stroke: Some(crate::graphics::Stroke {
                width: 3.0,
                dash: None,
                round_cap: true,
            }),
            clip: Some(clip),
        });
    }
    out.push(fill(band(centre, 3.9, 0.0, a0, a1), fg, clip));

    // The battery: a full green body with its terminal, and the bolt.
    let body = Rect::new(right(63.0), base - 12.7, 25.0, 13.3);
    out.push(fill(rect_path(body, 4.0), GREEN, clip));
    out.push(fill(
        rect_path(
            Rect::new(body.x + body.width + 0.7, body.y + 4.3, 1.7, 4.7),
            0.8,
        ),
        GREEN,
        clip,
    ));
    let p = |x: f64, y: f64| Point {
        x: body.x + x,
        y: body.y + y,
    };
    // The bolt, grey, cut out of the green by a thin light outline.
    let bolt = vec![
        PathEl::MoveTo(p(16.2, 0.6)),
        PathEl::LineTo(p(8.4, 7.8)),
        PathEl::LineTo(p(12.4, 7.8)),
        PathEl::LineTo(p(9.2, 12.8)),
        PathEl::LineTo(p(17.0, 5.6)),
        PathEl::LineTo(p(13.0, 5.6)),
        PathEl::Close,
    ];
    out.push(DrawOp::Path {
        path: bolt.clone(),
        color: Color::rgba(0.97, 0.965, 0.985, 1.0),
        stroke: Some(crate::graphics::Stroke {
            width: 1.6,
            dash: None,
            round_cap: false,
        }),
        clip: Some(clip),
    });
    out.push(fill(bolt, Color::rgba(0.68, 0.675, 0.69, 1.0), clip));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_draws_in_the_top_inset_and_not_when_hidden() {
        let text_color = |drawn: &[DrawOp]| {
            drawn.iter().find_map(|op| match op {
                DrawOp::Text { glyphs, color, .. } => Some((glyphs.len(), *color)),
                _ => None,
            })
        };
        set_appearance(Appearance::Dark);
        let drawn = ops(402.0, 62.0);
        assert_eq!(text_color(&drawn), Some((4, DARK)));
        for op in &drawn {
            if let DrawOp::Path { clip, .. } | DrawOp::Text { clip, .. } = op {
                assert_eq!(*clip, Some(Rect::new(0.0, 0.0, 402.0, 62.0)));
            }
        }
        assert!(ops(402.0, 0.0).is_empty(), "no inset, no bar");
        set_appearance(appearance_for_style(1));
        assert_eq!(text_color(&ops(402.0, 62.0)), Some((4, LIGHT)));
        set_appearance(Appearance::Hidden);
        assert!(ops(402.0, 62.0).is_empty());
        set_appearance(Appearance::Dark);
    }
}
