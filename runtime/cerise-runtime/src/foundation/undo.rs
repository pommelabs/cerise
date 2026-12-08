//! NSUndoManager: stacks of undo and redo groups, each a list of actions
//! registered as a target and selector or as a block. Undoing a group runs
//! its actions newest first, and what they register while undoing becomes
//! the matching redo group. Written from Apple's Foundation documentation.
//!
//! Not here yet: `prepareWithInvocationTarget:` and the checkpoint and
//! group notifications. Without a run loop observer, `groupsByEvent` makes
//! each registration outside an explicit group its own group.

use cerise_abi::{Machine, Result};

use super::{ret, ret_bool};
use crate::objc::{self, Class, Id, Payload};

#[derive(Clone, Copy)]
enum Action {
    /// `registerUndoWithTarget:selector:object:`; the object is retained.
    Selector { target: Id, sel: u64, object: Id },
    /// `registerUndoWithTarget:handler:`; the block is copied. The block
    /// gets the target.
    Block { target: Id, block: u64 },
}

impl Action {
    fn target(&self) -> Id {
        match *self {
            Action::Selector { target, .. } | Action::Block { target, .. } => target,
        }
    }
}

#[derive(Default, Clone)]
struct Group {
    actions: Vec<Action>,
    name: String,
}

#[derive(Default, PartialEq, Clone, Copy)]
enum Mode {
    #[default]
    Normal,
    Undoing,
    Redoing,
}

struct UndoData {
    undo: Vec<Group>,
    redo: Vec<Group>,
    /// Groups begun and not ended, outermost first.
    open: Vec<Group>,
    mode: Mode,
    groups_by_event: bool,
    levels: usize,
    /// `disableUndoRegistration` calls not yet balanced.
    disabled: usize,
}

impl Default for UndoData {
    fn default() -> Self {
        UndoData {
            undo: Vec::new(),
            redo: Vec::new(),
            open: Vec::new(),
            mode: Mode::Normal,
            groups_by_event: true,
            levels: 0,
            disabled: 0,
        }
    }
}

impl Payload for UndoData {
    fn references(&self) -> Vec<Id> {
        let groups = self.undo.iter().chain(&self.redo).chain(&self.open);
        groups
            .flat_map(|g| g.actions.iter())
            .filter_map(|a| match *a {
                Action::Selector { object, .. } => (object != 0).then_some(object),
                Action::Block { block, .. } => Some(block),
            })
            .collect()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn with<R>(obj: Id, f: impl FnOnce(&mut UndoData) -> R) -> R {
    objc::payload(obj, f)
}

/// Keeps at most `levels` groups (0 is no limit), dropping the oldest.
fn trim(stack: &mut Vec<Group>, levels: usize) -> Vec<Group> {
    if levels == 0 || stack.len() <= levels {
        return Vec::new();
    }
    let extra = stack.len() - levels;
    stack.drain(..extra).collect()
}

/// Releases what dropped groups hold.
fn release_groups(m: &mut dyn Machine, groups: Vec<Group>) -> Result<()> {
    for a in groups.into_iter().flat_map(|g| g.actions) {
        match a {
            Action::Selector { object, .. } if object != 0 => objc::release(m, object)?,
            Action::Block { block, .. } => crate::blocks::release(m, block)?,
            _ => {}
        }
    }
    Ok(())
}

/// Adds `action` to the open group, or as a group of its own. While
/// undoing it goes on the redo stack; otherwise a new action clears the
/// redo stack, unless it comes from redoing.
fn register(m: &mut dyn Machine, obj: Id, action: Action) -> Result<()> {
    let dropped = with(obj, |u| {
        if u.disabled > 0 {
            return None;
        }
        if let Some(g) = u.open.last_mut() {
            g.actions.push(action);
            return Some(Vec::new());
        }
        let group = Group {
            actions: vec![action],
            name: String::new(),
        };
        let mut dropped = Vec::new();
        match u.mode {
            Mode::Undoing => u.redo.push(group),
            Mode::Redoing => u.undo.push(group),
            Mode::Normal => {
                dropped = std::mem::take(&mut u.redo);
                u.undo.push(group);
            }
        }
        let levels = u.levels;
        dropped.extend(trim(&mut u.undo, levels));
        Some(dropped)
    });
    match dropped {
        Some(d) => release_groups(m, d),
        None => {
            // Not recorded: let go of what the caller handed over.
            match action {
                Action::Selector { object, .. } if object != 0 => objc::release(m, object)?,
                Action::Block { block, .. } => crate::blocks::release(m, block)?,
                _ => {}
            }
            Ok(())
        }
    }
}

fn begin_group(obj: Id) {
    with(obj, |u| u.open.push(Group::default()));
}

/// Ends the innermost group: into its parent, or onto the stack the mode
/// says. Empty groups are dropped.
fn end_group(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let dropped = with(obj, |u| {
        let Some(g) = u.open.pop() else {
            return Vec::new();
        };
        if g.actions.is_empty() {
            return Vec::new();
        }
        if let Some(parent) = u.open.last_mut() {
            parent.actions.extend(g.actions);
            if parent.name.is_empty() {
                parent.name = g.name;
            }
            return Vec::new();
        }
        let mut dropped = Vec::new();
        match u.mode {
            Mode::Undoing => u.redo.push(g),
            Mode::Redoing => u.undo.push(g),
            Mode::Normal => {
                dropped = std::mem::take(&mut u.redo);
                u.undo.push(g);
            }
        }
        let levels = u.levels;
        dropped.extend(trim(&mut u.undo, levels));
        dropped
    });
    release_groups(m, dropped)
}

fn perform(m: &mut dyn Machine, a: Action) -> Result<()> {
    match a {
        Action::Selector {
            target,
            sel,
            object,
        } => {
            if target != 0 {
                let imp = objc::resolve(target, sel)?;
                m.call(imp, &[target, sel, object], &[])?;
            }
        }
        Action::Block { target, block } => crate::blocks::invoke(m, block, &[target])?,
    }
    Ok(())
}

/// Undoes (or redoes) the newest group: runs its actions newest first in
/// a group of their own, which becomes the opposite stack's newest.
fn replay(m: &mut dyn Machine, obj: Id, redo: bool) -> Result<()> {
    // An open top-level group is closed first, as `undo` does.
    while with(obj, |u| u.open.len()) > 0 {
        end_group(m, obj)?;
    }
    let group = with(obj, |u| if redo { u.redo.pop() } else { u.undo.pop() });
    let Some(group) = group else {
        return Ok(());
    };
    let mode = if redo { Mode::Redoing } else { Mode::Undoing };
    with(obj, |u| {
        u.mode = mode;
        u.open.push(Group {
            actions: Vec::new(),
            name: group.name.clone(),
        });
    });
    let mut result = Ok(());
    for &a in group.actions.iter().rev() {
        result = perform(m, a);
        if result.is_err() {
            break;
        }
    }
    end_group(m, obj)?;
    with(obj, |u| u.mode = Mode::Normal);
    release_groups(m, vec![group])?;
    result
}

fn action_name(obj: Id, redo: bool) -> Id {
    let name = with(obj, |u| {
        let stack = if redo { &u.redo } else { &u.undo };
        stack.last().map(|g| g.name.clone()).unwrap_or_default()
    });
    super::string(&name)
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let cls = define_class("NSUndoManager", Some(nsobject), true);
    im(cls, "init", |m| {
        let obj = m.x(0);
        with(obj, |_| ());
        ret(m, obj)
    });
    im(cls, "registerUndoWithTarget:selector:object:", |m| {
        let (obj, target, sel, object) = (m.x(0), m.x(2), m.x(3), m.x(4));
        let object = if object != 0 { objc::retain(object) } else { 0 };
        register(
            m,
            obj,
            Action::Selector {
                target,
                sel,
                object,
            },
        )
    });
    im(cls, "registerUndoWithTarget:handler:", |m| {
        let (obj, target, handler) = (m.x(0), m.x(2), m.x(3));
        let block = crate::blocks::copy(m, handler)?;
        register(m, obj, Action::Block { target, block })
    });
    im(cls, "beginUndoGrouping", |m| {
        begin_group(m.x(0));
        Ok(())
    });
    im(cls, "endUndoGrouping", |m| {
        let obj = m.x(0);
        end_group(m, obj)
    });
    im(cls, "groupingLevel", |m| {
        let v = with(m.x(0), |u| u.open.len());
        ret(m, v as u64)
    });
    im(cls, "canUndo", |m| {
        let v = with(m.x(0), |u| {
            !u.undo.is_empty() || u.open.first().is_some_and(|g| !g.actions.is_empty())
        });
        ret_bool(m, v)
    });
    im(cls, "canRedo", |m| {
        let v = with(m.x(0), |u| !u.redo.is_empty());
        ret_bool(m, v)
    });
    im(cls, "undo", |m| {
        let obj = m.x(0);
        replay(m, obj, false)
    });
    im(cls, "undoNestedGroup", |m| {
        let obj = m.x(0);
        replay(m, obj, false)
    });
    im(cls, "redo", |m| {
        let obj = m.x(0);
        replay(m, obj, true)
    });
    im(cls, "isUndoing", |m| {
        let v = with(m.x(0), |u| u.mode == Mode::Undoing);
        ret_bool(m, v)
    });
    im(cls, "isRedoing", |m| {
        let v = with(m.x(0), |u| u.mode == Mode::Redoing);
        ret_bool(m, v)
    });
    im(cls, "removeAllActions", |m| {
        let obj = m.x(0);
        let dropped = with(obj, |u| {
            let mut d = std::mem::take(&mut u.undo);
            d.append(&mut u.redo);
            d.append(&mut u.open);
            d
        });
        release_groups(m, dropped)
    });
    im(cls, "removeAllActionsWithTarget:", |m| {
        let (obj, target) = (m.x(0), m.x(2));
        let dropped = with(obj, |u| {
            let mut out = Vec::new();
            for g in u
                .undo
                .iter_mut()
                .chain(u.redo.iter_mut())
                .chain(u.open.iter_mut())
            {
                let (gone, kept) = g.actions.iter().partition(|a| a.target() == target);
                g.actions = kept;
                out.push(Group {
                    actions: gone,
                    name: String::new(),
                });
            }
            u.undo.retain(|g| !g.actions.is_empty());
            u.redo.retain(|g| !g.actions.is_empty());
            out
        });
        release_groups(m, dropped)
    });
    im(cls, "groupsByEvent", |m| {
        let v = with(m.x(0), |u| u.groups_by_event);
        ret_bool(m, v)
    });
    im(cls, "setGroupsByEvent:", |m| {
        let v = m.x(2) & 0xff != 0;
        with(m.x(0), |u| u.groups_by_event = v);
        Ok(())
    });
    im(cls, "levelsOfUndo", |m| {
        let v = with(m.x(0), |u| u.levels);
        ret(m, v as u64)
    });
    im(cls, "setLevelsOfUndo:", |m| {
        let (obj, n) = (m.x(0), m.x(2) as usize);
        let dropped = with(obj, |u| {
            u.levels = n;
            let mut d = trim(&mut u.undo, n);
            d.extend(trim(&mut u.redo, n));
            d
        });
        release_groups(m, dropped)
    });
    im(cls, "disableUndoRegistration", |m| {
        with(m.x(0), |u| u.disabled += 1);
        Ok(())
    });
    im(cls, "enableUndoRegistration", |m| {
        with(m.x(0), |u| u.disabled = u.disabled.saturating_sub(1));
        Ok(())
    });
    im(cls, "isUndoRegistrationEnabled", |m| {
        let v = with(m.x(0), |u| u.disabled == 0);
        ret_bool(m, v)
    });
    im(cls, "setActionName:", |m| {
        let (obj, name) = (m.x(0), m.x(2));
        let name = super::string_value(name).unwrap_or_default();
        with(obj, |u| {
            if let Some(g) = u.open.last_mut() {
                g.name = name;
            } else if let Some(g) = u.undo.last_mut() {
                g.name = name;
            }
        });
        Ok(())
    });
    im(cls, "undoActionName", |m| {
        let v = action_name(m.x(0), false);
        ret(m, v)
    });
    im(cls, "redoActionName", |m| {
        let v = action_name(m.x(0), true);
        ret(m, v)
    });
}
