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
        // Without a border style the text fills the bounds; subclasses
        // (React Native's) inset them.
        for sel in [
            "textRectForBounds:",
            "editingRectForBounds:",
            "placeholderRectForBounds:",
            "borderRectForBounds:",
        ] {
            im(field, sel, |m| {
                let r = super::rect_arg(m, 0);
                super::ret_rect(m, r)
            });
        }
        im(field, "canBecomeFirstResponder", |m| ret(m, 1));
        im(field, "becomeFirstResponder", field_begin_editing);
        im(field, "resignFirstResponder", field_end_editing);
        // A tap starts editing, as on iOS (there's no keyboard).
        im(field, "touchesEnded:withEvent:", |m| {
            let obj = m.x(0);
            objc::send(m, obj, "becomeFirstResponder", &[])?;
            Ok(())
        });
        // No keyboard, no marked text.
        for sel in ["markedTextRange", "textInputMode"] {
            im(field, sel, |m| {
                m.set_x(0, 0);
                Ok(())
            });
        }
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
}

crate::process_local! {
    /// The text field being edited (the first responder), or 0.
    static EDITING: std::sync::Mutex<Id> = std::sync::Mutex::new(0);
}

/// `UIControlEventEditingDidBegin` and `UIControlEventEditingDidEnd`.
const EDITING_DID_BEGIN: u64 = 1 << 16;
const EDITING_DID_END: u64 = 1 << 18;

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
    objc::send_if_responds(m, delegate, "textFieldDidBeginEditing:", &[obj])?;
    objc::send(m, obj, "sendActionsForControlEvents:", &[EDITING_DID_BEGIN])?;
    ret(m, 1)
}

/// `-[UITextField resignFirstResponder]`.
fn field_end_editing(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if EDITING.with(|e| *e.lock().unwrap()) != obj {
        return ret(m, 1);
    }
    let delegate = props::get(obj, "delegate");
    if let Some(v) = objc::send_if_responds(m, delegate, "textFieldShouldEndEditing:", &[obj])? {
        if v & 0xff == 0 {
            return ret(m, 0);
        }
    }
    EDITING.with(|e| *e.lock().unwrap() = 0);
    objc::send_if_responds(m, delegate, "textFieldDidEndEditing:", &[obj])?;
    objc::send(m, obj, "sendActionsForControlEvents:", &[EDITING_DID_END])?;
    ret(m, 1)
}
