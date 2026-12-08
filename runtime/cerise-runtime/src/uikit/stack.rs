//! `UIStackView`: lays out its arranged subviews in a row or a column.
//!
//! UIKit does this with constraints. Here the stack view places its
//! arranged subviews itself when it lays out, from their intrinsic sizes
//! or, where they have constraints of their own, the sizes those give
//! them, following its axis, distribution, alignment
//! and spacing as Apple's documentation describes them. Hidden arranged
//! subviews take no space.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, ret, ret_f, ret_size, view};
use crate::foundation::{self, collections, props};
use crate::graphics::{Rect, Size};
use crate::objc::{self, Id};

// UILayoutConstraintAxis.
const VERTICAL: u64 = 1;

// UIStackViewDistribution.
const FILL_EQUALLY: u64 = 1;
const FILL_PROPORTIONALLY: u64 = 2;
const EQUAL_SPACING: u64 = 3;
const EQUAL_CENTERING: u64 = 4;

// UIStackViewAlignment.
const LEADING: u64 = 1;
const CENTER: u64 = 3;
const TRAILING: u64 = 4;

/// One arranged subview's size along the stack's axis and across it; a
/// negative length means it has none of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Item {
    main: f64,
    cross: f64,
}

/// Lengths along the axis for `items`, filling `avail` the way
/// `distribution` does, with `gaps[i]` after item `i`. Returns each item's
/// start and length.
fn distribute(items: &[Item], gaps: &[f64], avail: f64, distribution: u64) -> Vec<(f64, f64)> {
    let n = items.len();
    if n == 0 {
        return Vec::new();
    }
    let gap_total: f64 = gaps.iter().take(n - 1).sum();
    let natural: Vec<f64> = items.iter().map(|i| i.main.max(0.0)).collect();
    let used: f64 = natural.iter().sum();
    let mut lengths = natural.clone();
    let mut spacing: Vec<f64> = gaps.iter().take(n - 1).copied().collect();
    match distribution {
        FILL_EQUALLY => {
            let each = ((avail - gap_total) / n as f64).max(0.0);
            lengths = vec![each; n];
        }
        FILL_PROPORTIONALLY if used > 0.0 => {
            let room = (avail - gap_total).max(0.0);
            lengths = natural.iter().map(|l| l / used * room).collect();
        }
        EQUAL_SPACING | EQUAL_CENTERING if n > 1 => {
            let extra = (avail - used - gap_total).max(0.0) / (n - 1) as f64;
            for s in &mut spacing {
                *s += extra;
            }
        }
        _ => {
            // Fill: the slack goes to an item without a size of its own,
            // or else to the last one; an overflow shrinks the last one.
            let slack = avail - used - gap_total;
            let flexible = items.iter().rposition(|i| i.main < 0.0).unwrap_or(n - 1);
            lengths[flexible] = (lengths[flexible] + slack).max(0.0);
        }
    }
    let mut out = Vec::with_capacity(n);
    let mut pos = 0.0;
    for (i, &l) in lengths.iter().enumerate() {
        out.push((pos, l));
        pos += l + spacing.get(i).copied().unwrap_or(0.0);
    }
    out
}

/// An item's start and length across the stack.
fn place_across(item: Item, avail: f64, alignment: u64) -> (f64, f64) {
    let l = if item.cross < 0.0 {
        avail
    } else {
        item.cross.min(avail)
    };
    match alignment {
        LEADING => (0.0, l),
        CENTER => ((avail - l) / 2.0, l),
        TRAILING => (avail - l, l),
        // Fill, and the baseline alignments, which sit like leading ones.
        0 => (0.0, avail),
        _ => (0.0, l),
    }
}

fn arranged(obj: Id) -> Vec<Id> {
    collections::items(props::get(obj, "_arranged"))
}

pub(crate) fn visible(m: &mut dyn Machine, obj: Id) -> Result<Vec<Id>> {
    let mut out = Vec::new();
    for v in arranged(obj) {
        if objc::send(m, v, "isHidden", &[])? & 0xff == 0 {
            out.push(v);
        }
    }
    Ok(out)
}

fn intrinsic(m: &mut dyn Machine, v: Id, across: Option<(bool, f64)>) -> Result<Size> {
    objc::send(m, v, "intrinsicContentSize", &[])?;
    let s = Size {
        width: m.d(0),
        height: m.d(1),
    };
    // A view with no intrinsic size, or with constraints of its own (a
    // fixed width, say, which outranks its intrinsic size), takes what
    // they give it: its Auto Layout fitting size. Otherwise it keeps its
    // frame's. Where the stack fills across, the view fits at the stack's
    // size across, just below required, as UIKit's fill alignment holds
    // it: VLC's square artwork, as tall as it is wide, is as tall as its
    // column is wide.
    let constrained = super::autolayout::constrains(v);
    let fit = if constrained || s.width < 0.0 || s.height < 0.0 {
        let p = super::autolayout::FITTING_PRIORITY;
        match across {
            Some((true, w)) => super::autolayout::fitting_size(
                m,
                v,
                Size {
                    width: w,
                    height: 0.0,
                },
                [999.0, p],
            )?,
            Some((false, h)) => super::autolayout::fitting_size(
                m,
                v,
                Size {
                    width: 0.0,
                    height: h,
                },
                [p, 999.0],
            )?,
            None => super::autolayout::fitting_size(m, v, Size::default(), [p, p])?,
        }
    } else {
        Size::default()
    };
    let f = view::view(v, |d| d.frame);
    let pick = |own: f64, fitted: f64, frame: f64| {
        if constrained && fitted > 0.0 {
            fitted
        } else if own >= 0.0 {
            own
        } else if fitted > 0.0 {
            fitted
        } else if frame > 0.0 {
            frame
        } else {
            own
        }
    };
    Ok(Size {
        width: pick(s.width, fit.width, f.width),
        height: pick(s.height, fit.height, f.height),
    })
}

/// The items' sizes along and across the stack, given `room` across it
/// (0 for no limit). In a vertical stack a multi-line label wraps at it.
fn items(m: &mut dyn Machine, obj: Id, views: &[Id], room: f64) -> Result<Vec<Item>> {
    let vertical = props::get(obj, "axis") == VERTICAL;
    let width = if vertical { room } else { 0.0 };
    let across = (props::get(obj, "alignment") == 0 && room > 0.0).then_some((vertical, room));
    let mut out = Vec::new();
    for &v in views {
        let wrapped = if vertical && !super::autolayout::constrains(v) {
            view::wrapping_label_size(v, width)
        } else {
            None
        };
        let s = match wrapped {
            Some(s) => s,
            None => intrinsic(m, v, across)?,
        };
        out.push(if vertical {
            Item {
                main: s.height,
                cross: s.width,
            }
        } else {
            Item {
                main: s.width,
                cross: s.height,
            }
        });
    }
    Ok(out)
}

fn gaps(obj: Id, views: &[Id]) -> Vec<f64> {
    let spacing = props::get_f64(obj, "spacing");
    views
        .iter()
        .map(|&v| {
            let custom = props::get(obj, &format!("_after{v:x}"));
            if custom != 0 {
                f64::from_bits(custom)
            } else {
                spacing
            }
        })
        .collect()
}

fn margins(m: &mut dyn Machine, obj: Id) -> Result<[f64; 4]> {
    if props::get(obj, "isLayoutMarginsRelativeArrangement") & 0xff == 0 {
        return Ok([0.0; 4]);
    }
    objc::send(m, obj, "layoutMargins", &[])?;
    Ok([m.d(0), m.d(1), m.d(2), m.d(3)])
}

fn layout_stack(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let views = visible(m, obj)?;
    let frame = view::view(obj, |v| v.frame);
    let [t, l, b, r] = margins(m, obj)?;
    let inner = Rect::new(
        l,
        t,
        (frame.width - l - r).max(0.0),
        (frame.height - t - b).max(0.0),
    );
    let vertical = props::get(obj, "axis") == VERTICAL;
    let room = if vertical { inner.width } else { inner.height };
    let list = items(m, obj, &views, room)?;
    let (main, cross) = if vertical {
        (inner.height, inner.width)
    } else {
        (inner.width, inner.height)
    };
    let spans = distribute(
        &list,
        &gaps(obj, &views),
        main,
        props::get(obj, "distribution"),
    );
    let alignment = props::get(obj, "alignment");
    for ((&v, &item), (start, len)) in views.iter().zip(&list).zip(spans) {
        let (c0, cl) = place_across(item, cross, alignment);
        let rect = if vertical {
            Rect::new(inner.x + c0, inner.y + start, cl, len)
        } else {
            Rect::new(inner.x + start, inner.y + c0, len, cl)
        };
        view::set_frame(m, v, rect)?;
    }
    Ok(())
}

fn stack_size(m: &mut dyn Machine, obj: Id) -> Result<Size> {
    let views = visible(m, obj)?;
    let [t, l, b, r] = margins(m, obj)?;
    // Labels wrap at the width the stack has, once it has one, and items
    // that fill across fit at its size across.
    let f = view::view(obj, |v| v.frame);
    let room = if props::get(obj, "axis") == VERTICAL {
        f.width - l - r
    } else {
        f.height - t - b
    };
    let list = items(m, obj, &views, room.max(0.0))?;
    let gap_total: f64 = gaps(obj, &views)
        .iter()
        .take(views.len().saturating_sub(1))
        .sum();
    let main: f64 = list.iter().map(|i| i.main.max(0.0)).sum::<f64>() + gap_total;
    let cross = list.iter().map(|i| i.cross).fold(0.0, f64::max);
    Ok(if props::get(obj, "axis") == VERTICAL {
        Size {
            width: cross + l + r,
            height: main + t + b,
        }
    } else {
        Size {
            width: main + l + r,
            height: cross + t + b,
        }
    })
}

fn list(m: &mut dyn Machine, obj: Id) -> Result<Id> {
    let mut l = props::get(obj, "_arranged");
    if l == 0 {
        let cls = objc::class_named("NSMutableArray").unwrap_or(0);
        l = objc::send(m, cls, "new", &[])?;
        props::set_raw(obj, "_arranged", l);
    }
    Ok(l)
}

fn insert(m: &mut dyn Machine, obj: Id, v: Id, index: Option<u64>) -> Result<()> {
    if v == 0 {
        return Ok(());
    }
    let l = list(m, obj)?;
    objc::send(m, l, "removeObjectIdenticalTo:", &[v])?;
    let count = collections::items(l).len() as u64;
    let at = index.unwrap_or(count).min(count);
    objc::send(m, l, "insertObject:atIndex:", &[v, at])?;
    if view::view(v, |d| d.superview) != obj {
        objc::send(m, obj, "addSubview:", &[v])?;
    }
    changed(m, obj)
}

fn changed(m: &mut dyn Machine, obj: Id) -> Result<()> {
    objc::send(m, obj, "setNeedsLayout", &[])?;
    objc::send(m, obj, "invalidateIntrinsicContentSize", &[]).map(drop)
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let stack = define_class("UIStackView", Some(view::view_class()), true);
    props::scalars(
        stack,
        &[
            ("axis", 0),
            ("distribution", 0),
            ("alignment", 0),
            ("isBaselineRelativeArrangement", 0),
            ("isLayoutMarginsRelativeArrangement", 0),
        ],
    );
    props::objects(stack, &["_arranged"]);
    props::doubles(stack, &[("spacing", 0.0)]);
    for (sel, f) in [
        (
            "initWithArrangedSubviews:",
            (|m: &mut dyn Machine| {
                let (obj, views) = (m.x(0), m.x(2));
                let obj = objc::send_f(m, obj, "initWithFrame:", &[], &[0.0; 4])?;
                if obj != 0 {
                    for v in collections::items(views) {
                        insert(m, obj, v, None)?;
                    }
                }
                ret(m, obj)
            }) as HostFn,
        ),
        ("arrangedSubviews", |m| {
            let items = arranged(m.x(0));
            ret(m, foundation::array(&items))
        }),
        ("addArrangedSubview:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            insert(m, obj, v, None)
        }),
        ("insertArrangedSubview:atIndex:", |m| {
            let (obj, v, i) = (m.x(0), m.x(2), m.x(3));
            insert(m, obj, v, Some(i))
        }),
        ("removeArrangedSubview:", |m| {
            // The view stays a subview, as in UIKit.
            let (obj, v) = (m.x(0), m.x(2));
            let l = props::get(obj, "_arranged");
            if l != 0 {
                objc::send(m, l, "removeObjectIdenticalTo:", &[v])?;
            }
            changed(m, obj)
        }),
        ("willRemoveSubview:", |m| {
            // A subview that leaves stops being arranged.
            let (obj, v) = (m.x(0), m.x(2));
            let l = props::get(obj, "_arranged");
            if l != 0 {
                objc::send(m, l, "removeObjectIdenticalTo:", &[v])?;
            }
            Ok(())
        }),
        ("setAxis:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "axis", m.x(2));
            changed(m, obj)
        }),
        ("setDistribution:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "distribution", m.x(2));
            changed(m, obj)
        }),
        ("setAlignment:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "alignment", m.x(2));
            changed(m, obj)
        }),
        ("setSpacing:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "spacing", m.d(0).to_bits());
            changed(m, obj)
        }),
        ("setLayoutMarginsRelativeArrangement:", |m| {
            let obj = m.x(0);
            props::set_raw(
                obj,
                "isLayoutMarginsRelativeArrangement",
                bool_arg(m, 2) as u64,
            );
            changed(m, obj)
        }),
        ("setBaselineRelativeArrangement:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "isBaselineRelativeArrangement", bool_arg(m, 2) as u64);
            Ok(())
        }),
        ("setCustomSpacing:afterView:", |m| {
            let (obj, v, s) = (m.x(0), m.x(2), m.d(0));
            // Zero is kept as -0.0, so that it differs from "none set".
            let s = if s == 0.0 { -0.0f64 } else { s };
            props::set_raw(obj, &format!("_after{v:x}"), s.to_bits());
            changed(m, obj)
        }),
        ("customSpacingAfterView:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            let s = props::get(obj, &format!("_after{v:x}"));
            // UIStackViewSpacingUseDefault (FLT_MAX) when none is set.
            ret_f(
                m,
                if s == 0 {
                    f32::MAX as f64
                } else {
                    f64::from_bits(s)
                },
            )
        }),
        ("layoutSubviews", |m| {
            let obj = m.x(0);
            layout_stack(m, obj)
        }),
        ("intrinsicContentSize", |m| {
            let obj = m.x(0);
            let s = stack_size(m, obj)?;
            ret_size(m, s)
        }),
        ("sizeThatFits:", |m| {
            let obj = m.x(0);
            let s = stack_size(m, obj)?;
            ret_size(m, s)
        }),
    ] {
        im(stack, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Item = Item {
        main: 20.0,
        cross: 10.0,
    };
    const B: Item = Item {
        main: 30.0,
        cross: 40.0,
    };

    #[test]
    fn fill_gives_the_slack_to_the_last_item() {
        let s = distribute(&[A, B], &[5.0, 5.0], 100.0, 0);
        assert_eq!(s, vec![(0.0, 20.0), (25.0, 75.0)]);
    }

    #[test]
    fn fill_equally_splits_the_room() {
        let s = distribute(&[A, B], &[10.0, 10.0], 110.0, FILL_EQUALLY);
        assert_eq!(s, vec![(0.0, 50.0), (60.0, 50.0)]);
    }

    #[test]
    fn equal_spacing_spreads_the_slack_between_items() {
        let s = distribute(&[A, B], &[0.0, 0.0], 100.0, EQUAL_SPACING);
        assert_eq!(s, vec![(0.0, 20.0), (70.0, 30.0)]);
    }

    #[test]
    fn items_align_across_the_stack() {
        assert_eq!(place_across(A, 50.0, CENTER), (20.0, 10.0));
        assert_eq!(place_across(A, 50.0, TRAILING), (40.0, 10.0));
        assert_eq!(place_across(A, 50.0, 0), (0.0, 50.0));
    }
}
