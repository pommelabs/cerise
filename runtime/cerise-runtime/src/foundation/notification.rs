//! NSNotification and NSNotificationCenter.
//!
//! Selector observers are held weakly, as on iOS 9 and later, so a
//! deallocated observer simply stops receiving notifications. Block
//! observers are held by the center until removed. Posting delivers
//! synchronously on the posting thread; a block observer registered with a
//! queue other than the current one gets it on that queue.
//!
//! CoreFoundation's local center shares the default center's observers, as
//! on iOS: a notification posted through either reaches observers added
//! through either.

use std::sync::Mutex;

use cerise_abi::{HostFn, Machine, Result};

use super::collections::is_equal;
use super::{operation, props, ret, string_value};
use crate::mem;
use crate::objc::{self, weak, Class, Id};

struct Observer {
    /// A weak cell holding the observer (selector observers), or 0.
    cell: u64,
    selector: u64,
    /// The block (copied) and queue of a block observer, and the token
    /// object the center returned for it.
    block: u64,
    queue: Id,
    token: Id,
    /// The name and sender to match; nil matches any. The name is
    /// retained, the sender compared by pointer.
    name: Id,
    sender: Id,
    /// A CFNotificationCenter observer: its callback is called instead.
    cf: Option<CfObserver>,
}

/// A callback added with `CFNotificationCenterAddObserver` on the local
/// center: the center it was added through, and the observer pointer.
#[derive(Clone, Copy)]
struct CfObserver {
    center: u64,
    observer: u64,
    callback: u64,
}

impl Observer {
    fn target(&self) -> Id {
        if self.cell != 0 {
            // SAFETY: our weak cell.
            unsafe { mem::read(self.cell) }
        } else {
            self.token
        }
    }
}

#[derive(Default)]
struct Center {
    observers: Vec<Observer>,
}

crate::process_local! {
    static CENTERS: Mutex<Vec<(Id, Center)>> = Mutex::new(Vec::new());
    static CLASSES: crate::process::Cell<(Class, Class, Class)> = const { crate::process::Cell::new((0, 0, 0)) };
    static DEFAULT: Mutex<Id> = Mutex::new(0);
}

fn with_center<R>(obj: Id, f: impl FnOnce(&mut Center) -> R) -> R {
    CENTERS.with(|c| {
        let mut c = c.lock().unwrap();
        if let Some((_, center)) = c.iter_mut().find(|(id, _)| *id == obj) {
            return f(center);
        }
        c.push((obj, Center::default()));
        f(&mut c.last_mut().unwrap().1)
    })
}

fn add(obj: Id, o: Observer) {
    objc::retain(o.name);
    with_center(obj, |c| c.observers.push(o));
}

/// Removes observers matching `pred`; returns what to release.
fn remove_where(m: &mut dyn Machine, obj: Id, pred: impl Fn(&Observer) -> bool) -> Result<()> {
    let removed: Vec<Observer> = with_center(obj, |c| {
        let (gone, keep) = std::mem::take(&mut c.observers)
            .into_iter()
            .partition(|o| pred(o));
        c.observers = keep;
        gone
    });
    for o in removed {
        if o.cell != 0 {
            weak::store(o.cell, 0);
            mem::free(o.cell);
        }
        if o.block != 0 {
            crate::blocks::release(m, o.block)?;
        }
        objc::release(m, o.queue)?;
        objc::release(m, o.token)?;
        objc::release(m, o.name)?;
    }
    Ok(())
}

fn names_match(m: &mut dyn Machine, want: Id, name: Id) -> Result<bool> {
    if want == 0 {
        return Ok(true);
    }
    is_equal(m, want, name)
}

/// What to deliver: a selector call on a (retained) observer, or a run
/// of a (retained) block on a queue.
enum Delivery {
    Selector(Id, u64),
    Block(u64, Id),
    Cf(CfObserver),
}

fn post(m: &mut dyn Machine, center: Id, note: Id) -> Result<()> {
    let name = props::get(note, "name");
    let sender = props::get(note, "object");
    // Take references under the lock, so removal can't free what we use.
    let snapshot: Vec<(Id, Delivery)> = with_center(center, |c| {
        c.observers
            .iter()
            .filter(|o| o.sender == 0 || o.sender == sender)
            .filter_map(|o| {
                let d = if let Some(cf) = o.cf {
                    Delivery::Cf(cf)
                } else if o.block != 0 {
                    Delivery::Block(crate::blocks::retain(o.block), objc::retain(o.queue))
                } else {
                    let t = weak::load_retained(o.cell);
                    if t == 0 {
                        return None;
                    }
                    Delivery::Selector(t, o.selector)
                };
                Some((objc::retain(o.name), d))
            })
            .collect()
    });
    let mut result = Ok(());
    for (want, delivery) in snapshot {
        let matches = result.is_ok() && names_match(m, want, name)?;
        objc::release(m, want)?;
        match delivery {
            Delivery::Selector(target, sel) => {
                if matches {
                    result = objc::resolve(target, sel)
                        .and_then(|imp| m.call(imp, &[target, sel, note], &[]));
                }
                objc::release(m, target)?;
            }
            Delivery::Block(block, queue) => {
                if matches {
                    result = deliver_block(m, block, queue, note);
                }
                crate::blocks::release(m, block)?;
                objc::release(m, queue)?;
            }
            Delivery::Cf(cf) => {
                if matches {
                    let info = props::get(note, "userInfo");
                    result = m
                        .call(
                            cf.callback,
                            &[cf.center, cf.observer, name, sender, info],
                            &[],
                        )
                        .map(drop);
                }
            }
        }
    }
    result
}

fn deliver_block(m: &mut dyn Machine, block: u64, queue: Id, note: Id) -> Result<()> {
    if queue == 0 || operation::is_current_queue(queue) {
        return crate::blocks::invoke(m, block, &[note]);
    }
    let b = crate::blocks::retain(block);
    objc::retain(note);
    operation::add_host_job(
        queue,
        Box::new(move |m| {
            let r = crate::blocks::invoke(m, b, &[note]);
            crate::blocks::release(m, b)?;
            objc::release(m, note)?;
            r
        }),
    )
}

fn new_notification(m: &mut dyn Machine, name: Id, sender: Id, info: Id) -> Result<Id> {
    let cls = CLASSES.with(|c| c.get()).0;
    let note = objc::create_instance(cls);
    let name = objc::send(m, name, "copy", &[])?;
    props::set_object(m, note, "name", name)?;
    objc::release(m, name)?;
    props::set_object(m, note, "object", sender)?;
    props::set_object(m, note, "userInfo", info)?;
    Ok(note)
}

fn post_name(m: &mut dyn Machine) -> Result<()> {
    // postNotificationName:object: and ...object:userInfo:
    let (center, name, sender, sel) = (m.x(0), m.x(2), m.x(3), m.x(1));
    let info = if objc::sel_name(sel).ends_with("userInfo:") {
        m.x(4)
    } else {
        0
    };
    let note = new_notification(m, name, sender, info)?;
    let r = post(m, center, note);
    objc::release(m, note)?;
    r
}

fn add_selector_observer(m: &mut dyn Machine) -> Result<()> {
    let (center, observer, sel, name, sender) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5));
    let cell = mem::alloc(8);
    weak::store(cell, observer);
    let name = if name == 0 {
        0
    } else {
        let n = objc::send(m, name, "copy", &[])?;
        objc::autorelease(n)
    };
    add(
        center,
        Observer {
            cell,
            selector: sel,
            block: 0,
            queue: 0,
            token: 0,
            name,
            sender,
            cf: None,
        },
    );
    Ok(())
}

fn add_block_observer(m: &mut dyn Machine) -> Result<()> {
    let (center, name, sender, queue, block) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5));
    let block = crate::blocks::copy(m, block)?;
    let token_cls = CLASSES.with(|c| c.get()).2;
    let token = objc::create_instance(token_cls);
    let name = if name == 0 {
        0
    } else {
        let n = objc::send(m, name, "copy", &[])?;
        objc::autorelease(n)
    };
    objc::retain(queue);
    add(
        center,
        Observer {
            cell: 0,
            selector: 0,
            block,
            queue,
            token: objc::retain(token),
            name,
            sender,
            cf: None,
        },
    );
    ret(m, objc::autorelease(token))
}

fn remove_observer(m: &mut dyn Machine) -> Result<()> {
    // removeObserver: and removeObserver:name:object:
    let (center, observer, sel) = (m.x(0), m.x(2), m.x(1));
    let (name, sender) = if objc::sel_name(sel).ends_with("object:") {
        (m.x(3), m.x(4))
    } else {
        (0, 0)
    };
    let name = string_value(name);
    remove_where(m, center, |o| {
        let is_it = o.target() == observer || o.token == observer;
        let name_ok = name.is_none() || string_value(o.name) == name;
        let sender_ok = sender == 0 || o.sender == sender;
        is_it && name_ok && sender_ok
    })
}

/// The default center, made when first asked for.
fn default() -> Id {
    DEFAULT.with(|d| {
        let mut d = d.lock().unwrap();
        if *d == 0 {
            let cls = CLASSES.with(|c| c.get()).1;
            *d = objc::make_immortal(objc::create_instance(cls));
        }
        *d
    })
}

fn default_center(m: &mut dyn Machine) -> Result<()> {
    ret(m, default())
}

/// `CFNotificationCenterAddObserver` on the local center (`center`): the
/// default center calls `callback` for matching notifications.
pub(crate) fn add_cf_observer(
    m: &mut dyn Machine,
    center: u64,
    observer: u64,
    callback: u64,
    name: Id,
    sender: Id,
) -> Result<()> {
    let name = if name == 0 {
        0
    } else {
        let n = objc::send(m, name, "copy", &[])?;
        objc::autorelease(n)
    };
    add(
        default(),
        Observer {
            cell: 0,
            selector: 0,
            block: 0,
            queue: 0,
            token: 0,
            name,
            sender,
            cf: Some(CfObserver {
                center,
                observer,
                callback,
            }),
        },
    );
    Ok(())
}

/// `CFNotificationCenterRemoveObserver` (with a name and sender, each nil
/// for any) and `CFNotificationCenterRemoveEveryObserver` (neither) on the
/// local center.
pub(crate) fn remove_cf_observer(
    m: &mut dyn Machine,
    observer: u64,
    name: Option<String>,
    sender: Id,
) -> Result<()> {
    remove_where(m, default(), |o| {
        o.cf.is_some_and(|cf| cf.observer == observer)
            && (name.is_none() || string_value(o.name) == name)
            && (sender == 0 || o.sender == sender)
    })
}

/// `CFNotificationCenterPostNotification` on the local center.
pub(crate) fn post_cf(m: &mut dyn Machine, name: Id, sender: Id, info: Id) -> Result<()> {
    let note = new_notification(m, name, sender, info)?;
    let r = post(m, default(), note);
    objc::release(m, note)?;
    r
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let note = define_class("NSNotification", Some(nsobject), false);
    let center = define_class("NSNotificationCenter", Some(nsobject), false);
    let token = define_class("__NSObserver", Some(nsobject), false);
    CLASSES.with(|c| c.set((note, center, token)));
    props::objects(note, &["name", "object", "userInfo"]);
    for sel in [
        "notificationWithName:object:",
        "notificationWithName:object:userInfo:",
    ] {
        cm(note, sel, |m| {
            let (name, sender, sel) = (m.x(2), m.x(3), m.x(1));
            let info = if objc::sel_name(sel).ends_with("userInfo:") {
                m.x(4)
            } else {
                0
            };
            let n = new_notification(m, name, sender, info)?;
            ret(m, objc::autorelease(n))
        });
    }
    im(note, "initWithName:object:userInfo:", |m| {
        let (obj, name, sender, info) = (m.x(0), m.x(2), m.x(3), m.x(4));
        let name = objc::send(m, name, "copy", &[])?;
        props::set_object(m, obj, "name", name)?;
        objc::release(m, name)?;
        props::set_object(m, obj, "object", sender)?;
        props::set_object(m, obj, "userInfo", info)?;
        ret(m, obj)
    });
    im(note, "copyWithZone:", |m| {
        let obj = objc::retain(m.x(0));
        ret(m, obj)
    });

    cm(center, "defaultCenter", default_center);
    for (sel, f) in [
        (
            "addObserver:selector:name:object:",
            add_selector_observer as HostFn,
        ),
        (
            "addObserverForName:object:queue:usingBlock:",
            add_block_observer,
        ),
        ("removeObserver:", remove_observer),
        ("removeObserver:name:object:", remove_observer),
        ("postNotification:", |m| {
            let (center, note) = (m.x(0), m.x(2));
            post(m, center, note)
        }),
        ("postNotificationName:object:", post_name),
        ("postNotificationName:object:userInfo:", post_name),
    ] {
        im(center, sel, f);
    }
}
