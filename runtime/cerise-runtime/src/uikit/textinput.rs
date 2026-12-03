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
}
