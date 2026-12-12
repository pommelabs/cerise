//! The UITextInput support classes: UITextPosition, UITextRange,
//! UITextSelectionRect, UITextPlaceholder and UITextInputStringTokenizer.
//!
//! Apps that implement text input themselves (Flutter's engine does) subclass
//! these and override what they need. The base classes here give the
//! defaults Apple's documentation describes for the abstract members.

use cerise_abi::{Machine, Result};

use super::{ret, ret_bool};
use crate::foundation::props;
use crate::objc::{self, Class, Id};

fn nil(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

fn no(m: &mut dyn Machine) -> Result<()> {
    ret_bool(m, false)
}

fn zero_rect(m: &mut dyn Machine) -> Result<()> {
    for i in 0..4 {
        m.set_d(i, 0.0);
    }
    Ok(())
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let nsobject: Class = objc::class_named("NSObject").expect("NSObject");

    define_class("UITextPosition", Some(nsobject), false);

    // UITextField keeps what React Native's text input sets on it; text
    // editing and drawing aren't done yet. The delegates aren't retained.
    let control = objc::class_named("UIControl").expect("UIControl");
    let field = define_class("UITextField", Some(control), true);
    {
        props::scalars(
            field,
            &[
                ("delegate", 0),
                ("textDropDelegate", 0),
                ("textAlignment", 4), // NSTextAlignmentNatural
                ("borderStyle", 0),
                ("clearButtonMode", 0),
                ("leftViewMode", 0),
                ("rightViewMode", 0),
                ("keyboardType", 0),
                ("keyboardAppearance", 0),
                ("returnKeyType", 0),
                ("autocapitalizationType", 2), // sentences
                ("autocorrectionType", 0),
                ("spellCheckingType", 0),
                ("smartDashesType", 0),
                ("smartQuotesType", 0),
                ("smartInsertDeleteType", 0),
                ("inlinePredictionType", 0),
                ("secureTextEntry", 0),
                ("enablesReturnKeyAutomatically", 0),
                ("adjustsFontSizeToFitWidth", 0),
                ("clearsOnBeginEditing", 0),
                ("clearsOnInsertion", 0),
                ("allowsEditingTextAttributes", 0),
            ],
        );
        props::doubles(field, &[("minimumFontSize", 0.0)]);
        props::copies(
            field,
            &[
                "text",
                "attributedText",
                "placeholder",
                "attributedPlaceholder",
                "textContentType",
            ],
        );
        props::objects(
            field,
            &[
                "typingAttributes",
                "defaultTextAttributes",
                "font",
                "textColor",
                "background",
                "disabledBackground",
                "leftView",
                "rightView",
                "inputView",
                "inputAccessoryView",
                "passwordRules",
            ],
        );
        im(field, "isSecureTextEntry", |m| {
            let v = props::get(m.x(0), "secureTextEntry") & 0xff;
            m.set_x(0, v);
            Ok(())
        });
        im(field, "isEditing", |m| {
            let v = (EDITING.with(|e| *e.lock().unwrap()) == m.x(0)) as u64;
            ret(m, v)
        });
        im(field, "isFirstResponder", |m| {
            let v = (EDITING.with(|e| *e.lock().unwrap()) == m.x(0)) as u64;
            ret(m, v)
        });
        // Without a border style the text fills the bounds, less the side
        // views shown; subclasses (React Native's) inset them.
        for sel in [
            "textRectForBounds:",
            "editingRectForBounds:",
            "placeholderRectForBounds:",
        ] {
            im(field, sel, |m| {
                let (obj, r) = (m.x(0), super::rect_arg(m, 0));
                let r = text_rect_beside_views(m, obj, r)?;
                super::ret_rect(m, r)
            });
        }
        im(field, "borderRectForBounds:", |m| {
            let r = super::rect_arg(m, 0);
            super::ret_rect(m, r)
        });
        // The side views at the leading and trailing edges, their own
        // size, centred vertically.
        im(field, "leftViewRectForBounds:", |m| {
            let (obj, b) = (m.x(0), super::rect_arg(m, 0));
            let s = side_view_size(m, props::get(obj, "leftView"))?;
            let r = crate::graphics::Rect::new(
                b.x,
                b.y + (b.height - s.height) / 2.0,
                s.width,
                s.height,
            );
            super::ret_rect(m, r)
        });
        im(field, "rightViewRectForBounds:", |m| {
            let (obj, b) = (m.x(0), super::rect_arg(m, 0));
            let s = side_view_size(m, props::get(obj, "rightView"))?;
            let r = crate::graphics::Rect::new(
                b.x + b.width - s.width,
                b.y + (b.height - s.height) / 2.0,
                s.width,
                s.height,
            );
            super::ret_rect(m, r)
        });
        im(field, "setLeftView:", |m| set_side_view(m, "leftView"));
        im(field, "setRightView:", |m| set_side_view(m, "rightView"));
        im(field, "setLeftViewMode:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            props::set_raw(obj, "leftViewMode", v);
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        });
        im(field, "setRightViewMode:", |m| {
            let (obj, v) = (m.x(0), m.x(2));
            props::set_raw(obj, "rightViewMode", v);
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        });
        im(field, "intrinsicContentSize", field_intrinsic_size);
        // A field's text is never nil: it reads as empty when unset.
        im(field, "text", |m| {
            let v = props::get(m.x(0), "text");
            ret(
                m,
                if v == 0 {
                    crate::foundation::string("")
                } else {
                    v
                },
            )
        });
        // What the intrinsic size depends on: setting it asks Auto Layout
        // to solve again.
        for (sel, f) in [
            (
                "setText:",
                (|m| set_sized(m, "text", true)) as cerise_abi::HostFn,
            ),
            ("setAttributedText:", |m| {
                set_sized(m, "attributedText", true)
            }),
            ("setPlaceholder:", |m| set_sized(m, "placeholder", true)),
            ("setAttributedPlaceholder:", |m| {
                set_sized(m, "attributedPlaceholder", true)
            }),
            ("setFont:", |m| set_sized(m, "font", false)),
        ] {
            im(field, sel, f);
        }
        im(field, "insertText:", field_insert_text);
        im(field, "deleteBackward", field_delete_backward);
        im(field, "hasText", |m| {
            let t = props::get(m.x(0), "text");
            let has = crate::foundation::string_value(t).is_some_and(|t| !t.is_empty());
            ret_bool(m, has)
        });
        im(field, "canBecomeFirstResponder", |m| ret(m, 1));
        im(field, "becomeFirstResponder", field_begin_editing);
        im(field, "resignFirstResponder", field_end_editing);
        // A tap starts editing, as on iOS (there's no keyboard).
        im(field, "touchesEnded:withEvent:", |m| {
            let obj = m.x(0);
            objc::send(m, obj, "becomeFirstResponder", &[])?;
            Ok(())
        });
        // No keyboard.
        im(field, "textInputMode", |m| {
            m.set_x(0, 0);
            Ok(())
        });
    }

    // Abstract: subclasses override start and end.
    let range = define_class("UITextRange", Some(nsobject), false);
    im(range, "start", nil);
    im(range, "end", nil);
    im(range, "isEmpty", |m| {
        let this: Id = m.x(0);
        let start = objc::send(m, this, "start", &[])?;
        let end = objc::send(m, this, "end", &[])?;
        ret_bool(m, start == end)
    });

    // Abstract: subclasses override every property.
    let rect = define_class("UITextSelectionRect", Some(nsobject), false);
    im(rect, "rect", zero_rect);
    // NSWritingDirectionNatural.
    im(rect, "writingDirection", |m| ret(m, -1i64 as u64));
    im(rect, "containsStart", no);
    im(rect, "containsEnd", no);
    im(rect, "isVertical", no);

    let placeholder = define_class("UITextPlaceholder", Some(nsobject), false);
    im(placeholder, "rects", nil);

    let tokenizer = define_class("UITextInputStringTokenizer", Some(nsobject), true);
    im(tokenizer, "initWithTextInput:", |m| {
        let (this, input) = (m.x(0), m.x(2));
        // Kept unretained.
        props::set_raw(this, "_textInput", input);
        ret(m, this)
    });
    im(tokenizer, "isPosition:atBoundary:inDirection:", no);
    im(tokenizer, "isPosition:withinTextUnit:inDirection:", no);
    im(
        tokenizer,
        "positionFromPosition:toBoundary:inDirection:",
        nil,
    );
    im(
        tokenizer,
        "rangeEnclosingPosition:withGranularity:inDirection:",
        nil,
    );
    field_text_input(field);
    input_view();
}

/// UIInputView: the view an app shows as a custom keyboard or as the bar
/// above the keyboard. Its style picks the keyboard's own background.
fn input_view() {
    use objc::add_method as im;
    let Some(uiview) = objc::class_named("UIView") else {
        return;
    };
    let cls = objc::define_class("UIInputView", Some(uiview), true);
    // UIInputViewStyleDefault; the view keeps the size it is given.
    props::scalars(cls, &[("_inputViewStyle", 0), ("allowsSelfSizing", 0)]);
    im(cls, "initWithFrame:inputViewStyle:", |m| {
        let (obj, style, f) = (m.x(0), m.x(2), [m.d(0), m.d(1), m.d(2), m.d(3)]);
        // UIView's own initializer: a Swift subclass with initializers of
        // its own has an `initWithFrame:` that traps.
        let uiview = objc::class_named("UIView").unwrap_or(0);
        let obj = objc::send_super(m, obj, uiview, "initWithFrame:", &[], &f)?;
        if obj != 0 {
            props::set_raw(obj, "_inputViewStyle", style);
        }
        ret(m, obj)
    });
    im(cls, "inputViewStyle", |m| {
        let v = props::get(m.x(0), "_inputViewStyle");
        ret(m, v)
    });
}

/// A position in a text field's text: a UTF-16 offset.
fn position(offset: i64) -> Id {
    let cls = objc::class_named("_CeriseTextPosition").expect("_CeriseTextPosition");
    let p = objc::create_instance(cls);
    props::set_raw(p, "offset", offset as u64);
    objc::autorelease(p)
}

fn offset_of(p: Id) -> i64 {
    if p == 0 || !objc::is_kind_of(p, "_CeriseTextPosition") {
        return 0;
    }
    props::get(p, "offset") as i64
}

fn text_range(m: &mut dyn Machine, start: Id, end: Id) -> Result<Id> {
    let cls = objc::class_named("_CeriseTextRange").expect("_CeriseTextRange");
    let r = objc::create_instance(cls);
    props::set_object(m, r, "start", start)?;
    props::set_object(m, r, "end", end)?;
    Ok(objc::autorelease(r))
}

/// The length of a text field's text, in UTF-16 units.
fn field_len(obj: Id) -> i64 {
    crate::foundation::string_value(props::get(obj, "text"))
        .map_or(0, |t| t.encode_utf16().count() as i64)
}

/// UITextInput's positions and ranges on UITextField, over its text. The
/// selection is a caret at the end until one is set.
fn field_text_input(field: Class) {
    use objc::{add_method as im, define_class};
    let position_class = objc::class_named("UITextPosition").expect("UITextPosition");
    let p = define_class("_CeriseTextPosition", Some(position_class), true);
    props::scalars(p, &[("offset", 0)]);
    let range_class = objc::class_named("UITextRange").expect("UITextRange");
    let r = define_class("_CeriseTextRange", Some(range_class), true);
    props::objects(r, &["start", "end"]);

    im(field, "beginningOfDocument", |m| {
        let p = position(0);
        ret(m, p)
    });
    im(field, "endOfDocument", |m| {
        let p = position(field_len(m.x(0)));
        ret(m, p)
    });
    im(field, "textRangeFromPosition:toPosition:", |m| {
        let (a, b) = (m.x(2), m.x(3));
        let r = text_range(m, a, b)?;
        ret(m, r)
    });
    im(field, "positionFromPosition:offset:", |m| {
        let (obj, from, by) = (m.x(0), m.x(2), m.x(3) as i64);
        let at = offset_of(from) + by;
        if at < 0 || at > field_len(obj) {
            return ret(m, 0);
        }
        let p = position(at);
        ret(m, p)
    });
    im(field, "offsetFromPosition:toPosition:", |m| {
        let v = offset_of(m.x(3)) - offset_of(m.x(2));
        ret(m, v as u64)
    });
    im(field, "comparePosition:toPosition:", |m| {
        let v = offset_of(m.x(2)).cmp(&offset_of(m.x(3))) as i64;
        ret(m, v as u64)
    });
    im(field, "selectedTextRange", |m| {
        let obj = m.x(0);
        let stored = props::get(obj, "_selectedTextRange");
        if stored != 0 {
            return ret(m, stored);
        }
        let end = position(field_len(obj));
        let r = text_range(m, end, end)?;
        ret(m, r)
    });
    im(field, "setSelectedTextRange:", |m| {
        let (obj, r) = (m.x(0), m.x(2));
        props::set_object(m, obj, "_selectedTextRange", r)
    });
    field_editing(field);
    field_clear_button(field);
}

/// The clear button's size and its gap from the field's trailing edge.
const CLEAR_SIZE: f64 = 19.0;
const CLEAR_INSET: f64 = 6.0;

/// Shows or hides the clear button for `clearButtonMode`
/// (never, while editing, unless editing, always) and puts it at the
/// trailing edge, centred vertically.
fn place_clear_button(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let button = props::get(obj, "_clearButton");
    if button == 0 {
        return Ok(());
    }
    let editing = EDITING.with(|e| *e.lock().unwrap()) == obj;
    let has_text = field_len(obj) > 0;
    let shown = has_text
        && match props::get(obj, "clearButtonMode") {
            1 => editing,
            2 => !editing,
            3 => true,
            _ => false,
        };
    objc::send(m, button, "setHidden:", &[!shown as u64])?;
    let f = super::view::view(obj, |v| v.frame);
    let r = crate::graphics::Rect::new(
        (f.width - CLEAR_SIZE - CLEAR_INSET).max(0.0),
        ((f.height - CLEAR_SIZE) / 2.0).max(0.0),
        CLEAR_SIZE,
        CLEAR_SIZE,
    );
    super::view::set_frame(m, button, r)
}

/// Sets the left or right view, taking the old one out of the field.
fn set_side_view(m: &mut dyn Machine, key: &str) -> Result<()> {
    let (obj, v) = (m.x(0), m.x(2));
    let old = props::get(obj, key);
    if old != 0 && old != v && super::view::view(old, |d| d.superview) == obj {
        super::view::remove_from_superview(m, old)?;
    }
    props::set_object(m, obj, key, v)?;
    super::autolayout::invalidate();
    objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
}

/// Whether a side view with `mode` (`UITextFieldViewMode`: never, while
/// editing, unless editing, always) shows.
fn side_view_shown(obj: Id, view: Id, mode: &str) -> bool {
    let editing = EDITING.with(|e| *e.lock().unwrap()) == obj;
    view != 0
        && match props::get(obj, mode) {
            1 => editing,
            2 => !editing,
            3 => true,
            _ => false,
        }
}

/// A side view's size: its frame's, or what its constraints fit when it
/// has no frame yet (Firefox sizes its Google Lens button with width and
/// height constraints).
fn side_view_size(m: &mut dyn Machine, v: Id) -> Result<crate::graphics::Size> {
    if v == 0 {
        return Ok(crate::graphics::Size::default());
    }
    let f = super::view::view(v, |d| d.frame);
    if f.width > 0.0 && f.height > 0.0 {
        return Ok(crate::graphics::Size {
            width: f.width,
            height: f.height,
        });
    }
    // UILayoutFittingCompressedSize.
    objc::send_f(m, v, "systemLayoutSizeFittingSize:", &[], &[0.0, 0.0])?;
    Ok(crate::graphics::Size {
        width: m.d(0).max(0.0),
        height: m.d(1).max(0.0),
    })
}

/// `bounds` less the side views shown at its edges.
fn text_rect_beside_views(
    m: &mut dyn Machine,
    obj: Id,
    bounds: crate::graphics::Rect,
) -> Result<crate::graphics::Rect> {
    let mut r = bounds;
    let left = props::get(obj, "leftView");
    if side_view_shown(obj, left, "leftViewMode") {
        let w = side_view_size(m, left)?.width;
        r.x += w;
        r.width -= w;
    }
    let right = props::get(obj, "rightView");
    if side_view_shown(obj, right, "rightViewMode") {
        r.width -= side_view_size(m, right)?.width;
    }
    r.width = r.width.max(0.0);
    Ok(r)
}

/// Shows the left and right views their modes call for, where
/// `leftViewRectForBounds:` and `rightViewRectForBounds:` put them, and
/// takes the others out of the field, as UIKit does in layout.
fn place_side_views(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let b = super::view::view(obj, |d| {
        crate::graphics::Rect::new(0.0, 0.0, d.frame.width, d.frame.height)
    });
    for (key, mode, sel) in [
        ("leftView", "leftViewMode", "leftViewRectForBounds:"),
        ("rightView", "rightViewMode", "rightViewRectForBounds:"),
    ] {
        let v = props::get(obj, key);
        if v == 0 {
            continue;
        }
        let inside = super::view::view(v, |d| d.superview) == obj;
        if !side_view_shown(obj, v, mode) {
            if inside {
                super::view::remove_from_superview(m, v)?;
            }
            continue;
        }
        if !inside {
            objc::send(m, obj, "addSubview:", &[v])?;
        }
        objc::send_f(m, obj, sel, &[], &[b.x, b.y, b.width, b.height])?;
        let r = crate::graphics::Rect::new(m.d(0), m.d(1), m.d(2), m.d(3));
        super::view::set_frame(m, v, r)?;
    }
    Ok(())
}

/// UITextField's clear button, which apps reach with key-value coding to
/// restyle it. It is made on first use and kept at the trailing edge.
fn field_clear_button(field: Class) {
    use objc::add_method as im;
    // Kept unretained under "_clearButton": the field's subviews hold it.
    im(field, "_clearButton", |m| {
        let obj = m.x(0);
        let mut b = props::get(obj, "_clearButton");
        if b == 0 {
            let cls = objc::class_named("UIButton").unwrap_or(0);
            // UIButtonTypeCustom; the button is the field's subview.
            b = objc::send(m, cls, "buttonWithType:", &[0])?;
            objc::send(m, obj, "addSubview:", &[b])?;
            props::set_raw(obj, "_clearButton", b);
            place_clear_button(m, obj)?;
        }
        ret(m, b)
    });
    im(field, "layoutSubviews", |m| {
        let obj = m.x(0);
        place_side_views(m, obj)?;
        place_clear_button(m, obj)
    });
}

/// The field's text as UTF-16 units.
fn field_units(obj: Id) -> Vec<u16> {
    crate::foundation::string_value(props::get(obj, "text"))
        .map(|t| t.encode_utf16().collect())
        .unwrap_or_default()
}

/// A range's start and end offsets, in order and within the text.
fn bounds_of(m: &mut dyn Machine, obj: Id, range: Id) -> Result<(usize, usize)> {
    if range == 0 {
        return Ok((0, 0));
    }
    let a = objc::send(m, range, "start", &[])?;
    let b = objc::send(m, range, "end", &[])?;
    let len = field_len(obj);
    let (a, b) = (offset_of(a).clamp(0, len), offset_of(b).clamp(0, len));
    Ok((a.min(b) as usize, a.max(b) as usize))
}

fn range_of(m: &mut dyn Machine, a: i64, b: i64) -> Result<Id> {
    let (pa, pb) = (position(a), position(b));
    text_range(m, pa, pb)
}

/// Replaces UTF-16 units `a..b` of the field's text with `with`, and puts
/// the caret after the new text.
fn splice(m: &mut dyn Machine, obj: Id, a: usize, b: usize, with: &str) -> Result<usize> {
    let mut units = field_units(obj);
    let new: Vec<u16> = with.encode_utf16().collect();
    let caret = a + new.len();
    units.splice(a..b, new);
    let text = crate::foundation::string(&String::from_utf16_lossy(&units));
    objc::send(m, obj, "setText:", &[text])?;
    let r = range_of(m, caret as i64, caret as i64)?;
    props::set_object(m, obj, "_selectedTextRange", r)?;
    Ok(caret)
}

/// A string property's characters, from its plain or attributed form.
fn shown_text(plain: Id, attributed: Id) -> String {
    crate::foundation::string_value(plain)
        .filter(|t| !t.is_empty())
        .or_else(|| {
            crate::foundation::attributed::data(attributed)
                .map(|d| String::from_utf16_lossy(&d.text))
        })
        .unwrap_or_default()
}

/// Sets property `key` to the argument (a copy if `copy`), then
/// invalidates the field's intrinsic size.
fn set_sized(m: &mut dyn Machine, key: &str, copy: bool) -> Result<()> {
    let (obj, v) = (m.x(0), m.x(2));
    if copy && v != 0 {
        let c = objc::send(m, v, "copy", &[])?;
        props::set_object(m, obj, key, c)?;
        objc::release(m, c)?;
    } else {
        props::set_object(m, obj, key, v)?;
    }
    // The plain and attributed forms are one value, as in UIKit: setting
    // the attributed form sets the plain one to its characters, and
    // setting the plain form drops the attributed one.
    let pair = match key {
        "text" => Some(("attributedText", false)),
        "placeholder" => Some(("attributedPlaceholder", false)),
        "attributedText" => Some(("text", true)),
        "attributedPlaceholder" => Some(("placeholder", true)),
        _ => None,
    };
    if let Some((other, is_plain)) = pair {
        let value = if is_plain && v != 0 {
            crate::foundation::attributed::data(v).map_or(0, |d| {
                crate::foundation::string(&String::from_utf16_lossy(&d.text))
            })
        } else {
            0
        };
        props::set_object(m, obj, other, value)?;
    }
    super::autolayout::invalidate();
    Ok(())
}

/// `UITextBorderStyleRoundedRect`.
const ROUNDED_RECT: u64 = 3;

/// `intrinsicContentSize`: one line of the text, or of the placeholder
/// while there's none, in the field's font, with the views beside it and
/// the rounded border's insets.
fn field_intrinsic_size(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let mut text = shown_text(props::get(obj, "text"), props::get(obj, "attributedText"));
    if text.is_empty() {
        text = shown_text(
            props::get(obj, "placeholder"),
            props::get(obj, "attributedPlaceholder"),
        );
    }
    let (face, size) = field_font(obj);
    let lm = crate::text::line_metrics(face, size);
    let mut width = crate::text::measure(face, size, &text, f64::MAX, 1).width;
    let mut height = (lm.ascent + lm.descent).ceil();
    // UITextFieldViewModeNever is 0.
    for (view, mode) in [("leftView", "leftViewMode"), ("rightView", "rightViewMode")] {
        let v = props::get(obj, view);
        if v != 0 && props::get(obj, mode) != 0 {
            let f = super::view::view(v, |d| d.frame);
            width += f.width;
            height = height.max(f.height);
        }
    }
    if props::get(obj, "borderStyle") == ROUNDED_RECT {
        width += 14.0;
        height += 13.0;
    }
    super::ret_size(
        m,
        crate::graphics::Size {
            width: width.ceil(),
            height,
        },
    )
}

/// The field's font face and size.
fn field_font(obj: Id) -> (crate::text::Face, f64) {
    super::style::font_value(props::get(obj, "font"))
        .unwrap_or((crate::text::Face::REGULAR, super::style::DEFAULT_FONT_SIZE))
}

/// How far into the field's text rect `offset` is.
fn x_at(obj: Id, offset: usize) -> f64 {
    let units = field_units(obj);
    let prefix = String::from_utf16_lossy(&units[..offset.min(units.len())]);
    let (face, size) = field_font(obj);
    crate::text::measure(face, size, &prefix, f64::MAX, 1).width
}

/// The offset closest to `x` points into the text.
fn offset_at(obj: Id, x: f64) -> usize {
    let len = field_len(obj) as usize;
    (0..=len)
        .min_by(|&a, &b| {
            (x_at(obj, a) - x)
                .abs()
                .total_cmp(&(x_at(obj, b) - x).abs())
        })
        .unwrap_or(0)
}

/// A rect a line of text tall at `x`, `width` wide, centred vertically in
/// the field.
fn line_rect(obj: Id, x: f64, width: f64) -> crate::graphics::Rect {
    let (face, size) = field_font(obj);
    let lm = crate::text::line_metrics(face, size);
    let h = (lm.ascent + lm.descent).ceil();
    let bounds = super::view::view(obj, |v| v.frame);
    crate::graphics::Rect::new(x, ((bounds.height - h) / 2.0).max(0.0), width, h)
}

/// The rest of UITextInput on UITextField: editing by range, marked text,
/// geometry, hit testing and writing direction. Text runs left to right on
/// one line.
fn field_editing(field: Class) {
    use objc::add_method as im;
    props::copies(field, &["markedTextStyle"]);
    props::objects(field, &["_markedTextRange", "_tokenizer"]);
    // The input delegate is weak. UITextStorageDirectionForward.
    props::scalars(field, &[("inputDelegate", 0), ("selectionAffinity", 0)]);
    for (sel, f) in [
        (
            "textInRange:",
            (|m: &mut dyn Machine| {
                let (obj, r) = (m.x(0), m.x(2));
                let (a, b) = bounds_of(m, obj, r)?;
                let units = field_units(obj);
                let s = crate::foundation::string(&String::from_utf16_lossy(&units[a..b]));
                ret(m, s)
            }) as cerise_abi::HostFn,
        ),
        ("replaceRange:withText:", |m| {
            let (obj, r, t) = (m.x(0), m.x(2), m.x(3));
            let (a, b) = bounds_of(m, obj, r)?;
            let with = crate::foundation::string_value(t).unwrap_or_default();
            splice(m, obj, a, b, &with).map(drop)
        }),
        ("markedTextRange", |m| {
            let r = props::get(m.x(0), "_markedTextRange");
            ret(m, r)
        }),
        ("setMarkedText:selectedRange:", |m| {
            // Marked text replaces the marked text, or else the selection;
            // the selection moves to `selectedRange` within it.
            let (obj, t, loc, len) = (m.x(0), m.x(2), m.x(3) as usize, m.x(4) as usize);
            let marked = props::get(obj, "_markedTextRange");
            let target = if marked != 0 {
                marked
            } else {
                objc::send(m, obj, "selectedTextRange", &[])?
            };
            let (a, b) = bounds_of(m, obj, target)?;
            let with = crate::foundation::string_value(t).unwrap_or_default();
            let end = splice(m, obj, a, b, &with)?;
            let mark = if end > a {
                range_of(m, a as i64, end as i64)?
            } else {
                0
            };
            props::set_object(m, obj, "_markedTextRange", mark)?;
            let s = (a + loc).min(end) as i64;
            let sel = range_of(m, s, (s + len as i64).min(end as i64))?;
            props::set_object(m, obj, "_selectedTextRange", sel)
        }),
        ("unmarkText", |m| {
            let obj = m.x(0);
            props::set_object(m, obj, "_markedTextRange", 0)
        }),
        ("positionFromPosition:inDirection:offset:", |m| {
            // UITextLayoutDirectionRight, Left, Up, Down: up and down leave
            // a single line.
            let (obj, from, dir, by) = (m.x(0), m.x(2), m.x(3), m.x(4) as i64);
            let at = match dir {
                0 => offset_of(from) + by,
                1 => offset_of(from) - by,
                _ => return ret(m, 0),
            };
            if at < 0 || at > field_len(obj) {
                return ret(m, 0);
            }
            let p = position(at);
            ret(m, p)
        }),
        ("tokenizer", |m| {
            let obj = m.x(0);
            let mut t = props::get(obj, "_tokenizer");
            if t == 0 {
                let cls = objc::class_named("UITextInputStringTokenizer").unwrap_or(0);
                t = objc::send(m, cls, "alloc", &[])?;
                t = objc::send(m, t, "initWithTextInput:", &[obj])?;
                props::set_raw(obj, "_tokenizer", t);
            }
            ret(m, t)
        }),
        ("positionWithinRange:farthestInDirection:", |m| {
            let (obj, r, dir) = (m.x(0), m.x(2), m.x(3));
            let (a, b) = bounds_of(m, obj, r)?;
            // Right and down reach the end; left and up the start.
            let p = position(if matches!(dir, 0 | 3) { b } else { a } as i64);
            ret(m, p)
        }),
        ("characterRangeByExtendingPosition:inDirection:", |m| {
            let (obj, p, dir) = (m.x(0), m.x(2), m.x(3));
            let at = offset_of(p);
            let r = if matches!(dir, 0 | 3) {
                range_of(m, at, field_len(obj))?
            } else {
                range_of(m, 0, at)?
            };
            ret(m, r)
        }),
        // NSWritingDirectionLeftToRight.
        ("baseWritingDirectionForPosition:inDirection:", |m| {
            ret(m, 0)
        }),
        ("setBaseWritingDirection:forRange:", |_| Ok(())),
        ("firstRectForRange:", |m| {
            let (obj, r) = (m.x(0), m.x(2));
            let (a, b) = bounds_of(m, obj, r)?;
            let x = x_at(obj, a);
            let rect = line_rect(obj, x, x_at(obj, b) - x);
            super::ret_rect(m, rect)
        }),
        ("caretRectForPosition:", |m| {
            let (obj, p) = (m.x(0), m.x(2));
            let rect = line_rect(obj, x_at(obj, offset_of(p).max(0) as usize), 2.0);
            super::ret_rect(m, rect)
        }),
        ("selectionRectsForRange:", |m| {
            // Selection rects describe their own geometry; none are drawn.
            ret(m, crate::foundation::array(&[]))
        }),
        ("closestPositionToPoint:", |m| {
            let (obj, x) = (m.x(0), m.d(0));
            let p = position(offset_at(obj, x) as i64);
            ret(m, p)
        }),
        ("closestPositionToPoint:withinRange:", |m| {
            let (obj, x, r) = (m.x(0), m.d(0), m.x(2));
            let (a, b) = bounds_of(m, obj, r)?;
            let p = position(offset_at(obj, x).clamp(a, b) as i64);
            ret(m, p)
        }),
        ("characterRangeAtPoint:", |m| {
            let (obj, x) = (m.x(0), m.d(0));
            let at = offset_at(obj, x) as i64;
            let end = (at + 1).min(field_len(obj));
            let r = range_of(m, at.min(end), end)?;
            ret(m, r)
        }),
        ("shouldChangeTextInRange:replacementText:", |m| ret(m, 1)),
        ("positionWithinRange:atCharacterOffset:", |m| {
            let (obj, r, by) = (m.x(0), m.x(2), m.x(3) as i64);
            let (a, b) = bounds_of(m, obj, r)?;
            let at = a as i64 + by;
            if at > b as i64 || at < a as i64 {
                return ret(m, 0);
            }
            let p = position(at);
            ret(m, p)
        }),
        ("characterOffsetOfPosition:withinRange:", |m| {
            let (obj, p, r) = (m.x(0), m.x(2), m.x(3));
            let (a, _) = bounds_of(m, obj, r)?;
            ret(m, (offset_of(p) - a as i64) as u64)
        }),
        ("textInputView", |m| {
            let obj = m.x(0);
            ret(m, obj)
        }),
        ("textStylingAtPosition:inDirection:", |m| {
            let obj = m.x(0);
            let mut entries = Vec::new();
            for (key, prop) in [("NSFont", "font"), ("NSColor", "textColor")] {
                let v = props::get(obj, prop);
                if v != 0 {
                    entries.push((crate::foundation::static_string(key), v));
                }
            }
            let d = crate::foundation::collections::dictionary(m, &entries)?;
            ret(m, d)
        }),
        ("insertDictationResult:", |_| Ok(())),
        ("dictationRecordingDidEnd", |_| Ok(())),
        ("dictationRecognitionFailed", |_| Ok(())),
        ("beginFloatingCursorAtPoint:", |_| Ok(())),
        ("updateFloatingCursorAtPoint:", |_| Ok(())),
        ("endFloatingCursor", |_| Ok(())),
    ] {
        im(field, sel, f);
    }
}

crate::process_local! {
    /// The text field being edited (the first responder), or 0.
    static EDITING: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
}

/// `UIControlEventEditingDidBegin`, `...EditingChanged`,
/// `...EditingDidEnd` and `...EditingDidEndOnExit`.
const EDITING_DID_BEGIN: u64 = 1 << 16;
const EDITING_CHANGED: u64 = 1 << 17;
const EDITING_DID_END: u64 = 1 << 18;
const EDITING_DID_END_ON_EXIT: u64 = 1 << 19;

/// Text typed on the host's keyboard: each line goes to the field being
/// edited as `insertText:`, and each line break as the return key.
pub(crate) fn type_text(m: &mut dyn Machine, text: &str) -> Result<()> {
    let mut parts = text.split('\n').peekable();
    while let Some(part) = parts.next() {
        let newline = parts.peek().is_some();
        let keys = [
            (!part.is_empty()).then(|| crate::foundation::string(part)),
            newline.then(|| crate::foundation::static_string("\n")),
        ];
        // Return usually ends editing, so the field is looked up per key.
        for s in keys.into_iter().flatten() {
            let field = EDITING.with(|e| *e.lock().unwrap());
            if field == 0 {
                crate::env::log("UIKit: typed text with no text field being edited");
                return Ok(());
            }
            objc::send(m, field, "insertText:", &[s])?;
        }
    }
    Ok(())
}

/// The keyboard's delete key: `deleteBackward` to the field being edited.
pub(crate) fn delete_backward(m: &mut dyn Machine) -> Result<()> {
    let field = EDITING.with(|e| *e.lock().unwrap());
    if field != 0 {
        objc::send(m, field, "deleteBackward", &[])?;
    }
    Ok(())
}

/// The UTF-16 length of a field's text.
fn text_len(m: &mut dyn Machine, field: Id) -> Result<(Id, u64)> {
    let t = objc::send(m, field, "text", &[])?;
    let len = if t == 0 {
        0
    } else {
        objc::send(m, t, "length", &[])?
    };
    Ok((t, len))
}

/// Replaces `len` UTF-16 units at `at` with `with`, if the delegate
/// agrees, then tells the field's targets and observers it changed.
fn replace_in_field(m: &mut dyn Machine, field: Id, at: u64, len: u64, with: Id) -> Result<()> {
    let delegate = props::get(field, "delegate");
    if let Some(v) = objc::send_if_responds(
        m,
        delegate,
        "textField:shouldChangeCharactersInRange:replacementString:",
        &[field, at, len, with],
    )? {
        if v & 0xff == 0 {
            return Ok(());
        }
    }
    let (old, _) = text_len(m, field)?;
    let new = objc::send(
        m,
        old,
        "stringByReplacingCharactersInRange:withString:",
        &[at, len, with],
    )?;
    objc::send(m, field, "setText:", &[new])?;
    objc::send(m, field, "sendActionsForControlEvents:", &[EDITING_CHANGED])?;
    let center = objc::class_named("NSNotificationCenter").unwrap_or(0);
    let center = objc::send(m, center, "defaultCenter", &[])?;
    let name = crate::foundation::static_string("UITextFieldTextDidChangeNotification");
    objc::send(m, center, "postNotificationName:object:", &[name, field])?;
    Ok(())
}

/// `-[UITextField insertText:]` (UIKeyInput): adds the text at the end, or
/// for a line break asks the delegate whether to return and sends
/// `UIControlEventEditingDidEndOnExit`.
fn field_insert_text(m: &mut dyn Machine) -> Result<()> {
    let (obj, text) = (m.x(0), m.x(2));
    if crate::foundation::string_value(text).as_deref() == Some("\n") {
        let delegate = props::get(obj, "delegate");
        if let Some(v) = objc::send_if_responds(m, delegate, "textFieldShouldReturn:", &[obj])? {
            if v & 0xff == 0 {
                return Ok(());
            }
        }
        return objc::send(
            m,
            obj,
            "sendActionsForControlEvents:",
            &[EDITING_DID_END_ON_EXIT],
        )
        .map(drop);
    }
    let (_, len) = text_len(m, obj)?;
    replace_in_field(m, obj, len, 0, text)
}

/// `-[UITextField deleteBackward]` (UIKeyInput): removes the last
/// character.
fn field_delete_backward(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let (t, len) = text_len(m, obj)?;
    if len == 0 {
        return Ok(());
    }
    let s = crate::foundation::string_value(t).unwrap_or_default();
    let last = s.chars().last().map_or(1, |c| c.len_utf16() as u64);
    let empty = crate::foundation::static_string("");
    replace_in_field(m, obj, len - last, last, empty)
}

/// `-[UITextField becomeFirstResponder]`: ends editing in another field,
/// asks the delegate, then tells it and the control's targets that editing
/// began.
fn field_begin_editing(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let current = EDITING.with(|e| *e.lock().unwrap());
    if current == obj {
        return ret(m, 1);
    }
    let delegate = props::get(obj, "delegate");
    if let Some(v) = objc::send_if_responds(m, delegate, "textFieldShouldBeginEditing:", &[obj])? {
        if v & 0xff == 0 {
            return ret(m, 0);
        }
    }
    if current != 0 {
        objc::send(m, current, "resignFirstResponder", &[])?;
    }
    EDITING.with(|e| *e.lock().unwrap() = obj);
    // Views shown only while (or unless) editing come and go.
    place_side_views(m, obj)?;
    objc::send_if_responds(m, delegate, "textFieldDidBeginEditing:", &[obj])?;
    objc::send(m, obj, "sendActionsForControlEvents:", &[EDITING_DID_BEGIN])?;
    super::keyboard::show(m, obj)?;
    ret(m, 1)
}

/// `-[UITextField resignFirstResponder]`.
fn field_end_editing(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let v = end_field(m, obj, false)?;
    ret(m, v as u64)
}

/// Ends editing in `obj` if it is being edited, asking its delegate first
/// unless `force`. Whether it is no longer being edited.
fn end_field(m: &mut dyn Machine, obj: Id, force: bool) -> Result<bool> {
    if EDITING.with(|e| *e.lock().unwrap()) != obj {
        return Ok(true);
    }
    let delegate = props::get(obj, "delegate");
    if !force {
        if let Some(v) = objc::send_if_responds(m, delegate, "textFieldShouldEndEditing:", &[obj])?
        {
            if v & 0xff == 0 {
                return Ok(false);
            }
        }
    }
    EDITING.with(|e| *e.lock().unwrap() = 0);
    place_side_views(m, obj)?;
    objc::send_if_responds(m, delegate, "textFieldDidEndEditing:", &[obj])?;
    objc::send(m, obj, "sendActionsForControlEvents:", &[EDITING_DID_END])?;
    // Another field may have begun editing in the meantime.
    if EDITING.with(|e| *e.lock().unwrap()) == 0 {
        super::keyboard::hide(m)?;
    }
    Ok(true)
}

/// `-[UIResponder becomeFirstResponder]` for a responder that takes key
/// input itself (adopts `UIKeyInput`, as Flutter's text input view does):
/// it becomes what the keyboard types into, and the keyboard comes up.
pub(crate) fn begin_key_input(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let current = EDITING.with(|e| *e.lock().unwrap());
    if current == obj {
        return Ok(());
    }
    if current != 0 {
        objc::send(m, current, "resignFirstResponder", &[])?;
    }
    EDITING.with(|e| *e.lock().unwrap() = obj);
    super::keyboard::show(m, obj)
}

/// `-[UIResponder resignFirstResponder]` for such a responder.
pub(crate) fn end_key_input(m: &mut dyn Machine, obj: Id) -> Result<()> {
    if EDITING.with(|e| *e.lock().unwrap()) != obj {
        return Ok(());
    }
    EDITING.with(|e| *e.lock().unwrap() = 0);
    super::keyboard::hide(m)
}

/// Whether `obj` is what the keyboard types into.
pub(crate) fn is_key_input(obj: Id) -> bool {
    obj != 0 && EDITING.with(|e| *e.lock().unwrap()) == obj
}

/// `-[UIView endEditing:]`: ends editing in the text field being edited if
/// it is `root` or inside it, without asking its delegate when `force`.
/// Whether nothing in `root` is being edited afterwards.
pub(crate) fn end_editing_in(m: &mut dyn Machine, root: Id, force: bool) -> Result<bool> {
    let current = EDITING.with(|e| *e.lock().unwrap());
    if current == 0 || !super::view::is_descendant(current, root) {
        return Ok(true);
    }
    end_field(m, current, force)
}
