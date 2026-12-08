//! CATransaction, CAMediaTimingFunction and the CAAnimation classes.
//!
//! Animations don't animate yet: adding one tells its delegate it started
//! and finished straight away, and the layer shows its model values, which
//! is where a removed-on-completion animation leaves it on iOS too.

use cerise_abi::{HostFn, Machine, Result};

use crate::foundation::props;
use crate::objc::{self, Class, Id};

/// The default animation duration of a transaction.
const DEFAULT_DURATION: f64 = 0.25;

#[derive(Default)]
struct Transaction {
    disable_actions: bool,
    duration: Option<f64>,
    /// Retained block.
    completion: Id,
    timing: Id,
}

crate::process_local! {
    static STACK: std::sync::Mutex<Vec<Transaction>> = const { std::sync::Mutex::new(Vec::new()) };
}

fn with_top<R>(f: impl FnOnce(&mut Transaction) -> R) -> Option<R> {
    STACK.with(|s| s.lock().unwrap().last_mut().map(f))
}

fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

/// Runs a completion block (and lets go of it) on the main queue's next
/// turn, as Core Animation calls it once the transaction's animations end:
/// after the code that committed it returns, never inside it. Animations
/// end at once here, so calling it inside would let a completion that
/// starts the next animation (MarqueeLabel's scroll loop) recurse until
/// the stack runs out.
fn complete_later(block: u64) -> Result<()> {
    crate::dispatch::async_host(
        crate::dispatch::main_queue(),
        Box::new(move |m: &mut dyn Machine| {
            crate::blocks::invoke(m, block, &[])?;
            objc::release(m, block)
        }),
    )
}

fn commit(m: &mut dyn Machine) -> Result<()> {
    let t = STACK.with(|s| s.lock().unwrap().pop());
    if let Some(t) = t {
        if t.completion != 0 {
            complete_later(t.completion)?;
        }
        objc::release(m, t.timing)?;
    }
    Ok(())
}

fn set_completion(m: &mut dyn Machine) -> Result<()> {
    let block = m.x(2);
    let copy = if block == 0 {
        0
    } else {
        crate::blocks::copy(m, block)?
    };
    let old = with_top(|t| std::mem::replace(&mut t.completion, copy));
    match old {
        Some(old) => objc::release(m, old),
        // Outside an explicit transaction the implicit one ends with this
        // run-loop turn, which nothing else is waiting on.
        None if copy != 0 => complete_later(copy),
        None => Ok(()),
    }
}

pub(crate) fn add_animation(m: &mut dyn Machine) -> Result<()> {
    let anim = m.x(2);
    if anim == 0 {
        return Ok(());
    }
    let delegate = props::get(anim, "delegate");
    if delegate != 0 {
        // As Core Animation does, after the code that added the animation
        // returns: it starts now and, ending at once here, stops on the
        // main queue's next turn. The animation keeps its delegate alive.
        objc::send_if_responds(m, delegate, "animationDidStart:", &[anim])?;
        let anim = objc::retain(anim);
        crate::dispatch::async_host(
            crate::dispatch::main_queue(),
            Box::new(move |m: &mut dyn Machine| {
                let delegate = props::get(anim, "delegate");
                if delegate != 0 {
                    objc::send_if_responds(m, delegate, "animationDidStop:finished:", &[anim, 1])?;
                }
                objc::release(m, anim)
            }),
        )?;
    }
    Ok(())
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let tx = define_class("CATransaction", Some(nsobject), true);
    for (sel, f) in [
        (
            "begin",
            (|_: &mut dyn Machine| {
                STACK.with(|s| s.lock().unwrap().push(Transaction::default()));
                Ok(())
            }) as HostFn,
        ),
        ("commit", commit),
        ("flush", |_| Ok(())),
        ("lock", |_| Ok(())),
        ("unlock", |_| Ok(())),
        ("disableActions", |m| {
            let v = with_top(|t| t.disable_actions).unwrap_or(false);
            ret(m, v as u64)
        }),
        ("setDisableActions:", |m| {
            let v = crate::uikit::bool_arg(m, 2);
            with_top(|t| t.disable_actions = v);
            Ok(())
        }),
        ("animationDuration", |m| {
            let v = with_top(|t| t.duration)
                .flatten()
                .unwrap_or(DEFAULT_DURATION);
            m.set_d(0, v);
            Ok(())
        }),
        ("setAnimationDuration:", |m| {
            let v = m.d(0);
            with_top(|t| t.duration = Some(v));
            Ok(())
        }),
        ("animationTimingFunction", |m| {
            let v = with_top(|t| t.timing).unwrap_or(0);
            ret(m, v)
        }),
        ("setAnimationTimingFunction:", |m| {
            let new = objc::retain(m.x(2));
            match with_top(|t| std::mem::replace(&mut t.timing, new)) {
                Some(old) => objc::release(m, old),
                None => objc::release(m, new),
            }
        }),
        ("completionBlock", |m| {
            let v = with_top(|t| t.completion).unwrap_or(0);
            ret(m, v)
        }),
        ("setCompletionBlock:", set_completion),
        ("valueForKey:", |m| ret(m, 0)),
        ("setValue:forKey:", |_| Ok(())),
    ] {
        cm(tx, sel, f);
    }

    let timing = define_class("CAMediaTimingFunction", Some(nsobject), true);
    props::copies(timing, &["_name"]);
    cm(timing, "functionWithName:", |m| {
        let (cls, name) = (m.x(0), m.x(2));
        let obj = objc::create_instance(cls);
        props::set_object(m, obj, "_name", name)?;
        ret(m, objc::autorelease(obj))
    });
    cm(timing, "functionWithControlPoints::::", |m| {
        let obj = objc::create_instance(m.x(0));
        for (i, k) in ["_c1x", "_c1y", "_c2x", "_c2y"].into_iter().enumerate() {
            props::set_raw(obj, k, m.d(i).to_bits());
        }
        ret(m, objc::autorelease(obj))
    });
    im(timing, "initWithControlPoints::::", |m| {
        let obj = m.x(0);
        for (i, k) in ["_c1x", "_c1y", "_c2x", "_c2y"].into_iter().enumerate() {
            props::set_raw(obj, k, m.d(i).to_bits());
        }
        ret(m, obj)
    });
    im(timing, "getControlPointAtIndex:values:", |m| {
        let (obj, i, out) = (m.x(0), m.x(2), m.x(3));
        let (x, y) = match i {
            1 => (props::get_f64(obj, "_c1x"), props::get_f64(obj, "_c1y")),
            2 => (props::get_f64(obj, "_c2x"), props::get_f64(obj, "_c2y")),
            3 => (1.0, 1.0),
            _ => (0.0, 0.0),
        };
        if out != 0 {
            // SAFETY: the caller passes room for two floats.
            unsafe {
                crate::mem::write(out, x as f32);
                crate::mem::write(out + 4, y as f32);
            }
        }
        Ok(())
    });

    let anim = define_class("CAAnimation", Some(nsobject), true);
    cm(anim, "animation", |m| {
        let cls = m.x(0);
        let obj = objc::send(m, cls, "new", &[])?;
        ret(m, objc::autorelease(obj))
    });
    cm(anim, "defaultValueForKey:", |m| ret(m, 0));
    // Like Core Animation's, an animation keeps a value for any key, so
    // apps can tag one (VLC's MLAnimationCompletion).
    extra_keys(anim);
    // CAAnimation retains its delegate.
    props::objects(anim, &["delegate", "timingFunction"]);
    props::copies(anim, &["fillMode"]);
    props::scalars(anim, &[("isRemovedOnCompletion", 1), ("autoreverses", 0)]);
    props::doubles(
        anim,
        &[
            ("duration", 0.0),
            ("beginTime", 0.0),
            ("timeOffset", 0.0),
            ("repeatDuration", 0.0),
        ],
    );
    props::floats(anim, &[("repeatCount", 0.0), ("speed", 1.0)]);
    im(anim, "setRemovedOnCompletion:", |m| {
        props::set_raw(
            m.x(0),
            "isRemovedOnCompletion",
            crate::uikit::bool_arg(m, 2) as u64,
        );
        Ok(())
    });
    im(anim, "copyWithZone:", |m| {
        let obj = m.x(0);
        let copy = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, copy);
        ret(m, copy)
    });

    let property = define_class("CAPropertyAnimation", Some(anim), true);
    props::copies(property, &["keyPath"]);
    props::scalars(property, &[("isAdditive", 0), ("isCumulative", 0)]);
    // The properties are `additive` and `cumulative`, with "is" getters.
    im(property, "setAdditive:", |m| {
        props::set_raw(m.x(0), "isAdditive", crate::uikit::bool_arg(m, 2) as u64);
        Ok(())
    });
    im(property, "setCumulative:", |m| {
        props::set_raw(m.x(0), "isCumulative", crate::uikit::bool_arg(m, 2) as u64);
        Ok(())
    });
    cm(property, "animationWithKeyPath:", |m| {
        let (cls, path) = (m.x(0), m.x(2));
        let obj = objc::send(m, cls, "new", &[])?;
        props::set_object(m, obj, "keyPath", path)?;
        ret(m, objc::autorelease(obj))
    });
    let basic = define_class("CABasicAnimation", Some(property), true);
    props::objects(basic, &["fromValue", "toValue", "byValue"]);
    let keyframe = define_class("CAKeyframeAnimation", Some(property), true);
    props::objects(keyframe, &["values", "keyTimes", "path", "timingFunctions"]);
    props::copies(keyframe, &["calculationMode", "rotationMode"]);
    let spring = define_class("CASpringAnimation", Some(basic), true);
    props::doubles(
        spring,
        &[
            ("mass", 1.0),
            ("stiffness", 100.0),
            ("damping", 10.0),
            ("initialVelocity", 0.0),
        ],
    );
    im(spring, "settlingDuration", |m| {
        // How long a damped spring takes to come within 0.1% of rest.
        let obj = m.x(0);
        let (mass, k, c) = (
            props::get_f64(obj, "mass"),
            props::get_f64(obj, "stiffness"),
            props::get_f64(obj, "damping"),
        );
        let zeta = c / (2.0 * (k * mass).sqrt());
        let omega = (k / mass).sqrt();
        let v = if zeta > 0.0 && omega > 0.0 {
            -(0.001f64.ln()) / (zeta.min(1.0) * omega)
        } else {
            0.0
        };
        m.set_d(0, v);
        Ok(())
    });
    let group = define_class("CAAnimationGroup", Some(anim), true);
    props::objects(group, &["animations"]);
    let transition = define_class("CATransition", Some(anim), true);
    props::copies(transition, &["type", "subtype"]);
}

/// Key-value coding for keys a class doesn't declare: kept per object, as
/// CALayer and CAAnimation do for any key.
pub(crate) fn extra_keys(cls: crate::objc::Class) {
    use crate::objc::add_method as im;
    im(cls, "setValue:forUndefinedKey:", |m| {
        let (obj, value, key) = (m.x(0), m.x(2), m.x(3));
        let k = crate::foundation::string_value(key).unwrap_or_default();
        props::set_object(m, obj, &format!("_kvc.{k}"), value)
    });
    im(cls, "valueForUndefinedKey:", |m| {
        let (obj, key) = (m.x(0), m.x(2));
        let k = crate::foundation::string_value(key).unwrap_or_default();
        ret(m, props::get(obj, &format!("_kvc.{k}")))
    });
}
