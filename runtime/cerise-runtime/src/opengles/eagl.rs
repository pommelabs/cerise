//! `EAGLContext`, `EAGLSharegroup` and `CAEAGLLayer`.

use std::sync::{Arc, Mutex};

use cerise_abi::{HostFn, Machine, Result};

use super::{current, current_id, ret, set_current, Context, Group, Objects, State};
use crate::foundation::{self, props};
use crate::objc::{self, Id};

#[derive(Default)]
struct GroupPayload(Option<Group>);

impl objc::Payload for GroupPayload {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
struct ContextPayload {
    ctx: Option<Arc<Context>>,
    sharegroup: Id,
}

impl objc::Payload for ContextPayload {
    fn references(&self) -> Vec<Id> {
        if self.sharegroup != 0 {
            vec![self.sharegroup]
        } else {
            Vec::new()
        }
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn group_of(sharegroup: Id) -> Option<Group> {
    objc::try_payload(sharegroup, |p: &mut GroupPayload| p.0.clone()).flatten()
}

/// The context behind an `EAGLContext`.
pub(crate) fn context_of(obj: Id) -> Option<Arc<Context>> {
    if obj == 0 {
        return None;
    }
    objc::try_payload(obj, |p: &mut ContextPayload| p.ctx.clone()).flatten()
}

fn sharegroup_of(obj: Id) -> Id {
    objc::try_payload(obj, |p: &mut ContextPayload| p.sharegroup).unwrap_or(0)
}

/// Runs `f` with a context's state and objects.
pub(crate) fn with_context<R>(
    ctx: &Context,
    f: impl FnOnce(&mut State, &mut Objects) -> R,
) -> R {
    let mut st = ctx.state.lock().unwrap_or_else(|e| e.into_inner());
    let group = st.group.clone();
    let mut o = group.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut st, &mut o)
}

fn init_with_api(m: &mut dyn Machine, obj: Id, api: u64, sharegroup: Id) -> Result<()> {
    // OpenGL ES 3 isn't here yet: apps ask for it first and fall back.
    if !(1..=2).contains(&api) {
        objc::release(m, obj)?;
        return ret(m, 0);
    }
    let sharegroup = if sharegroup != 0 && group_of(sharegroup).is_some() {
        objc::retain(sharegroup)
    } else {
        let cls = objc::class_named("EAGLSharegroup").unwrap_or(0);
        let g = objc::create_instance(cls);
        objc::payload(g, |p: &mut GroupPayload| {
            p.0 = Some(Arc::new(Mutex::new(Objects::default())))
        });
        g
    };
    let group = group_of(sharegroup).unwrap();
    let ctx = Arc::new(Context {
        state: Mutex::new(State::new(api as u32, group)),
    });
    objc::payload(obj, |p: &mut ContextPayload| {
        p.ctx = Some(ctx);
        p.sharegroup = sharegroup;
    });
    ret(m, obj)
}

/// Runs the current context's gathered draws.
pub(crate) fn flush_current() {
    if let Some(ctx) = current() {
        with_context(&ctx, |st, o| super::draw::flush(st, o));
        super::draw::account();
    }
}

fn set_current_context(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(2);
    let old = current_id();
    if old == obj {
        return ret(m, 1);
    }
    flush_current();
    let ctx = context_of(obj);
    if obj != 0 && ctx.is_none() {
        return ret(m, 0);
    }
    set_current(ctx.map(|c| (objc::retain(obj), c)));
    if old != 0 {
        objc::release(m, old)?;
    }
    ret(m, 1)
}

fn context_methods() -> Vec<(&'static str, HostFn)> {
    vec![
        ("initWithAPI:", |m| {
            let (obj, api) = (m.x(0), m.x(2));
            init_with_api(m, obj, api, 0)
        }),
        ("initWithAPI:sharegroup:", |m| {
            let (obj, api, g) = (m.x(0), m.x(2), m.x(3));
            init_with_api(m, obj, api, g)
        }),
        ("init", |m| {
            let obj = m.x(0);
            objc::release(m, obj)?;
            ret(m, 0)
        }),
        ("API", |m| {
            let v = context_of(m.x(0)).map_or(0, |c| {
                c.state.lock().unwrap_or_else(|e| e.into_inner()).api as u64
            });
            ret(m, v)
        }),
        ("sharegroup", |m| {
            let v = sharegroup_of(m.x(0));
            ret(m, v)
        }),
        ("renderbufferStorage:fromDrawable:", |m| {
            let (obj, target, layer) = (m.x(0), m.x(2) as u32, m.x(3));
            let ok = super::draw::storage_from_layer(m, obj, target, layer)?;
            ret(m, ok as u64)
        }),
        ("presentRenderbuffer:", present),
        ("presentRenderbuffer:atTime:", present),
        ("presentRenderbuffer:afterMinimumDuration:", present),
    ]
}

fn present(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let ok = super::draw::present(m, obj)?;
    ret(m, ok as u64)
}

/// Defines the EAGL classes and `CAEAGLLayer`; after Core Animation's.
pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = foundation::nsobject();
    let group = define_class("EAGLSharegroup", Some(nsobject), true);
    props::copies(group, &["debugLabel"]);
    let ctx = define_class("EAGLContext", Some(nsobject), true);
    props::copies(ctx, &["debugLabel"]);
    props::scalars(ctx, &[("isMultiThreaded", 0)]);
    im(ctx, "setMultiThreaded:", |m| {
        props::set_raw(m.x(0), "isMultiThreaded", m.x(2) & 1);
        Ok(())
    });
    for (sel, f) in context_methods() {
        im(ctx, sel, f);
    }
    cm(ctx, "setCurrentContext:", set_current_context);
    cm(ctx, "currentContext", |m| ret(m, current_id()));

    let Some(ca_layer) = objc::class_named("CALayer") else {
        return;
    };
    let layer = define_class("CAEAGLLayer", Some(ca_layer), true);
    props::copies(layer, &["drawableProperties"]);
    props::scalars(layer, &[("presentsWithTransaction", 0)]);
}
