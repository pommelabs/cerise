//! The Auto Layout engine: solves the active constraints of a view tree
//! and gives the views that use them (`translatesAutoresizingMaskIntoConstraints`
//! off) their frames.
//!
//! Constraints are linear equations and inequalities between the edges,
//! centres and sizes of views and layout guides, each with a priority, as
//! Apple's documentation for `NSLayoutConstraint` describes them. They are
//! solved with the Cassowary algorithm (Badros, Borning and Stuckey, 2001),
//! which Auto Layout is publicly documented to be based on: required
//! constraints must hold, and the others are satisfied as well as they can
//! be, the higher priorities first.
//!
//! Every position is in the coordinates of the tree's root, measured
//! through each superview's content (its bounds' origin is not
//! subtracted), so that a scroll view's subviews are placed in its content
//! as in UIKit. Views that keep their autoresizing masks are fixed inputs:
//! their frames, and the way their masks resize them with their superview,
//! become required constraints. A view's intrinsic content size, hugging
//! and compression resistance become two constraints at those priorities.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use cerise_abi::{Machine, Result};
use kasuari::{AddConstraintError, Constraint, Expression, RelationalOperator as Op};
use kasuari::{Solver, Strength, Term, Variable};

use super::view;
use crate::foundation::props;
use crate::graphics::{Rect, Size};
use crate::objc::{self, Id};

// NSLayoutAttribute.
const LEFT: u64 = 1;
const RIGHT: u64 = 2;
const TOP: u64 = 3;
const BOTTOM: u64 = 4;
const LEADING: u64 = 5;
const TRAILING: u64 = 6;
const WIDTH: u64 = 7;
const HEIGHT: u64 = 8;
const CENTER_X: u64 = 9;
const CENTER_Y: u64 = 10;
const LAST_BASELINE: u64 = 11;
const FIRST_BASELINE: u64 = 12;
const LEFT_MARGIN: u64 = 13;
const RIGHT_MARGIN: u64 = 14;
const TOP_MARGIN: u64 = 15;
const BOTTOM_MARGIN: u64 = 16;
const LEADING_MARGIN: u64 = 17;
const TRAILING_MARGIN: u64 = 18;
const CENTER_X_MARGINS: u64 = 19;
const CENTER_Y_MARGINS: u64 = 20;

/// UILayoutPriorityFittingSizeLevel.
pub(crate) const FITTING_PRIORITY: f64 = 50.0;
/// UILayoutPriorityDefaultLow and DefaultHigh: hugging and compression
/// resistance unless a view's code sets them.
const DEFAULT_HUGGING: f64 = 250.0;
const DEFAULT_RESISTANCE: f64 = 750.0;
const REQUIRED: f64 = 1000.0;
/// How strongly a view keeps its current frame where nothing else decides
/// it: below every priority an app can give.
const STAY: f64 = 1e-3;
/// How strongly an open content size follows its scroll view: above the
/// frames that views keep, which would otherwise hold an old size, and below
/// every priority an app can give.
const FOLLOW: f64 = 0.1;
/// The widest a readable content guide gets, in points.
const READABLE_WIDTH: f64 = 672.0;

#[derive(Default)]
struct State {
    /// Active constraints, retained, in the order they were activated.
    active: Vec<Id>,
    /// Every item an active constraint refers to.
    items: HashSet<Id>,
    /// Something the constraints depend on changed since the last solve.
    dirty: bool,
    /// Layout passes in progress (nested `layoutIfNeeded` calls).
    depth: u32,
    /// The engine is setting frames, which are not changes to its inputs.
    writing: bool,
    /// The content size the engine last gave each scroll view whose
    /// content layout guide it places.
    content_written: HashMap<Id, (f64, f64)>,
}

crate::process_local! {
    static STATE: Mutex<State> = Mutex::new(State::default());
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.lock().unwrap()))
}

fn items_of(c: Id) -> [Id; 2] {
    [props::get(c, "firstItem"), props::get(c, "secondItem")]
}

pub(crate) fn is_active(c: Id) -> bool {
    with(|s| s.active.contains(&c))
}

/// Activates a constraint: the engine holds it until it is deactivated.
pub(crate) fn activate(c: Id) {
    if c == 0 || is_active(c) {
        return;
    }
    objc::retain(c);
    with(|s| {
        s.active.push(c);
        s.items.extend(items_of(c).into_iter().filter(|&i| i != 0));
        s.dirty = true;
    });
    props::set_raw(c, "isActive", 1);
}

pub(crate) fn deactivate(m: &mut dyn Machine, c: Id) -> Result<()> {
    let found = with(|s| {
        let n = s.active.len();
        s.active.retain(|&x| x != c);
        s.dirty = true;
        s.active.len() != n
    });
    props::set_raw(c, "isActive", 0);
    if found {
        objc::release(m, c)?;
    }
    Ok(())
}

/// Something a solution depends on changed: solve again at the next layout.
pub(crate) fn invalidate() {
    with(|s| s.dirty = true);
}

/// A view's frame changed. Unless the engine set it, constraints that
/// refer to it may need solving again.
pub(crate) fn frame_changed() {
    with(|s| {
        if !s.writing && !s.active.is_empty() {
            s.dirty = true;
        }
    });
}

/// `obj` is being deallocated: drops the active constraints that refer to
/// it, which the caller releases.
pub(crate) fn forget(obj: Id) -> Vec<Id> {
    with(|s| {
        if !s.items.remove(&obj) {
            return Vec::new();
        }
        let (gone, kept): (Vec<Id>, Vec<Id>) =
            s.active.iter().partition(|&&c| items_of(c).contains(&obj));
        s.active = kept;
        s.dirty = true;
        gone
    })
}

/// The view an item belongs to: the view itself, or a layout guide's
/// owning view.
fn item_view(item: Id) -> Id {
    if item == 0 || objc::is_kind_of(item, "UIView") {
        item
    } else {
        props::get(item, "owningView")
    }
}

fn ancestors(v: Id) -> Vec<Id> {
    let mut out = Vec::new();
    let mut cur = v;
    while cur != 0 {
        out.push(cur);
        cur = view::view(cur, |d| d.superview);
    }
    out
}

/// The view a constraint is installed on, as `-[UIView constraints]`
/// reports it: the closest common ancestor of its items.
fn owner(c: Id) -> Id {
    let [a, b] = items_of(c).map(item_view);
    if b == 0 || a == b {
        return a;
    }
    if a == 0 {
        return b;
    }
    let up = ancestors(b);
    ancestors(a)
        .into_iter()
        .find(|x| up.contains(x))
        .unwrap_or(0)
}

/// Whether an active constraint refers to `v` itself.
pub(crate) fn constrains(v: Id) -> bool {
    with(|s| s.items.contains(&v))
}

/// The active constraints installed on `v`.
pub(crate) fn constraints_of(v: Id) -> Vec<Id> {
    let all = with(|s| s.active.clone());
    all.into_iter().filter(|&c| owner(c) == v).collect()
}

/// `v` leaves its superview: constraints between its subtree and the
/// rest of the window are deactivated, as in UIKit.
pub(crate) fn view_removed(m: &mut dyn Machine, v: Id) -> Result<()> {
    if with(|s| s.active.is_empty()) {
        return Ok(());
    }
    let mut inside = HashSet::new();
    let mut stack = vec![v];
    while let Some(x) = stack.pop() {
        inside.insert(x);
        stack.extend(view::view(x, |d| d.subviews.clone()));
    }
    let all = with(|s| s.active.clone());
    for c in all {
        let [a, b] = items_of(c).map(item_view);
        if b != 0 && inside.contains(&a) != inside.contains(&b) {
            deactivate(m, c)?;
        }
    }
    Ok(())
}

/// Starts a layout pass; true for the outermost one.
pub(crate) fn enter() -> bool {
    with(|s| {
        s.depth += 1;
        s.depth == 1
    })
}

pub(crate) fn leave() {
    with(|s| s.depth = s.depth.saturating_sub(1));
}

/// Whether the inputs changed since the last solve.
pub(crate) fn take_dirty() -> bool {
    with(|s| std::mem::take(&mut s.dirty))
}

fn top(mut v: Id) -> Id {
    loop {
        let sup = view::view(v, |d| d.superview);
        if sup == 0 {
            return v;
        }
        v = sup;
    }
}

fn needs_layout(v: Id) -> bool {
    let (needed, subs) = view::view(v, |d| (d.needs_layout, d.subviews.clone()));
    needed || subs.into_iter().any(needs_layout)
}

/// Gives the views of `obj`'s tree their frames from the active
/// constraints, if anything changed. `dirty` says whether the inputs did.
pub(crate) fn update(m: &mut dyn Machine, obj: Id, dirty: bool) -> Result<()> {
    if with(|s| s.active.is_empty()) {
        return Ok(());
    }
    let root = top(obj);
    update_constraints(m, root)?;
    if !dirty && !take_dirty() && !needs_layout(root) {
        return Ok(());
    }
    // Safe areas and multi-line labels depend on the frames being
    // solved, so solve again until they settle.
    for _ in 0..3 {
        if !solve_tree(m, root)? {
            break;
        }
    }
    take_dirty();
    Ok(())
}

/// Sends `updateConstraints` (or a view controller's
/// `updateViewConstraints`) to the views that asked for it, subviews first.
fn update_constraints(m: &mut dyn Machine, v: Id) -> Result<()> {
    for sub in view::view(v, |d| d.subviews.clone()) {
        update_constraints(m, sub)?;
    }
    if props::get(v, "_needsUpdateConstraints") == 0 {
        return Ok(());
    }
    props::set_raw(v, "_needsUpdateConstraints", 0);
    let vc = view::view(v, |d| d.view_controller);
    if vc != 0 {
        objc::send(m, vc, "updateViewConstraints", &[])?;
    } else {
        objc::send(m, v, "updateConstraints", &[])?;
    }
    Ok(())
}

/// A UIKit priority as a Cassowary strength: 1000 is required, and each
/// lower level is weaker in a ratio that keeps the levels apps use
/// (1, 50, 250, 750, 999) far apart.
fn strength(priority: f64) -> Strength {
    if priority >= 1000.0 {
        Strength::REQUIRED
    } else if priority < 1.0 {
        // The engine's own preferences (STAY, FOLLOW), below any priority
        // an app can give, keep their relative weights.
        Strength::new(priority.max(0.0))
    } else {
        Strength::new(10f64.powf(priority.max(0.0) / 125.0))
    }
}

/// A linear expression: terms plus a constant.
#[derive(Clone, Default)]
struct Lin {
    terms: Vec<(Variable, f64)>,
    constant: f64,
}

impl Lin {
    fn var(v: Variable) -> Lin {
        Lin {
            terms: vec![(v, 1.0)],
            constant: 0.0,
        }
    }
    fn plus(mut self, v: Variable, k: f64) -> Lin {
        self.terms.push((v, k));
        self
    }
    fn add(mut self, k: f64) -> Lin {
        self.constant += k;
        self
    }
    fn scaled(mut self, k: f64) -> Lin {
        for t in &mut self.terms {
            t.1 *= k;
        }
        self.constant *= k;
        self
    }
    fn minus(mut self, other: Lin) -> Lin {
        self.terms
            .extend(other.terms.into_iter().map(|(v, k)| (v, -k)));
        self.constant -= other.constant;
        self
    }
    fn expr(self) -> Expression {
        Expression::new(
            self.terms
                .into_iter()
                .map(|(v, k)| Term::new(v, k))
                .collect(),
            self.constant,
        )
    }
}

/// The variables of one view or layout guide.
#[derive(Clone, Copy)]
struct Vars {
    l: Variable,
    t: Variable,
    w: Variable,
    h: Variable,
}

impl Vars {
    fn new() -> Vars {
        Vars {
            l: Variable::new(),
            t: Variable::new(),
            w: Variable::new(),
            h: Variable::new(),
        }
    }
}

/// The views of a tree, parents before children.
struct Tree {
    parent: HashMap<Id, Id>,
    order: Vec<Id>,
}

impl Tree {
    fn of(root: Id) -> Tree {
        let mut t = Tree {
            parent: HashMap::new(),
            order: Vec::new(),
        };
        let mut stack = vec![root];
        while let Some(v) = stack.pop() {
            t.order.push(v);
            let subs = view::view(v, |d| d.subviews.clone());
            for &s in subs.iter().rev() {
                t.parent.insert(s, v);
                stack.push(s);
            }
        }
        t
    }
    fn contains(&self, v: Id) -> bool {
        self.parent.contains_key(&v) || self.order.first() == Some(&v)
    }
}

/// A constraint as the solver gets it: terms over variable numbers (in
/// order of first use), constant, relation and priority, all exact.
type Row = (Vec<(usize, u64)>, u64, u8, u64);

/// Solutions kept for reuse: the rows a solve was given, and each
/// variable's value. A tree that lays out again with nothing changed
/// gives the same rows, and so the same values, without solving.
#[derive(Default)]
struct Solutions {
    kept: Vec<(Vec<Row>, Vec<f64>)>,
}

/// How many solutions are kept: one per tree laid out in turn (a window,
/// a sheet, cells sized for fitting), most recent first.
const KEPT_SOLUTIONS: usize = 8;

crate::process_local! {
    static SOLUTIONS: Mutex<Solutions> = Mutex::new(Solutions::default());
}

/// One solve: the constraints and the variables made so far.
struct Engine<'a> {
    /// Constraints to solve, in the order they were made.
    pending: Vec<(Lin, Op, f64)>,
    /// Each variable's value, by its number, once solved.
    values: Vec<f64>,
    numbers: HashMap<Variable, usize>,
    vars: HashMap<Id, Vars>,
    tree: &'a Tree,
    root: Id,
    /// The root's size is fixed (a layout pass), or solved for (a fitting
    /// size).
    root_size: Option<Size>,
    /// Scroll views whose content layout guide is used, and its guide.
    content_guides: Vec<(Id, Id)>,
}

/// Whether the engine places `v`: it opted out of autoresizing, and no
/// stack view arranges it.
fn engine_placed(tree: &Tree, v: Id) -> bool {
    if v == tree.order[0] {
        return false;
    }
    let (tamic, sup) = view::view(v, |d| (d.translates_autoresizing, d.superview));
    !tamic && !objc::is_kind_of(sup, "UIStackView")
}

fn insets(m: &mut dyn Machine, obj: Id, sel: &str) -> Result<[f64; 4]> {
    objc::send(m, obj, sel, &[])?;
    Ok([m.d(0), m.d(1), m.d(2), m.d(3)])
}

impl Engine<'_> {
    fn add(&mut self, lhs: Lin, op: Op, rhs: Lin, priority: f64) {
        self.pending.push((lhs.minus(rhs), op, priority));
    }

    /// Solves the constraints made, or reuses the values of an earlier
    /// solve that was given the same ones.
    fn solve(&mut self) {
        let mut numbers = HashMap::new();
        let mut order = Vec::new();
        let rows: Vec<Row> = self
            .pending
            .iter()
            .map(|(lin, op, priority)| {
                let terms = lin
                    .terms
                    .iter()
                    .map(|&(v, k)| {
                        let n = *numbers.entry(v).or_insert_with(|| {
                            order.push(v);
                            order.len() - 1
                        });
                        (n, k.to_bits())
                    })
                    .collect();
                let op = match op {
                    Op::LessOrEqual => 0,
                    Op::Equal => 1,
                    Op::GreaterOrEqual => 2,
                };
                (terms, lin.constant.to_bits(), op, priority.to_bits())
            })
            .collect();
        self.numbers = numbers;
        let found = SOLUTIONS.with(|s| {
            let mut s = s.lock().unwrap();
            let i = s.kept.iter().position(|(r, _)| *r == rows)?;
            let hit = s.kept.remove(i);
            let values = hit.1.clone();
            s.kept.insert(0, hit);
            Some(values)
        });
        if let Some(values) = found {
            self.values = values;
            return;
        }
        let mut solver = Solver::new();
        for (lin, op, priority) in std::mem::take(&mut self.pending) {
            let expr = lin.expr();
            let c = Constraint::new(expr.clone(), op, strength(priority));
            if let Err(AddConstraintError::UnsatisfiableConstraint) = solver.add_constraint(c) {
                // UIKit breaks a required constraint that conflicts with
                // the others and goes on; this keeps it, just below
                // required.
                let _ = solver.add_constraint(Constraint::new(expr, op, strength(999.0)));
            }
        }
        self.values = order.iter().map(|&v| solver.get_value(v)).collect();
        SOLUTIONS.with(|s| {
            let mut s = s.lock().unwrap();
            s.kept.insert(0, (rows, self.values.clone()));
            s.kept.truncate(KEPT_SOLUTIONS);
        });
    }

    fn eq(&mut self, lhs: Lin, rhs: Lin, priority: f64) {
        self.add(lhs, Op::Equal, rhs, priority);
    }

    fn konst(k: f64) -> Lin {
        Lin::default().add(k)
    }

    /// The variables of a view or guide in the tree, made on first use
    /// with what ties them to their superview or owning view.
    fn vars(&mut self, m: &mut dyn Machine, item: Id) -> Result<Option<Vars>> {
        if let Some(v) = self.vars.get(&item) {
            return Ok(Some(*v));
        }
        if item == 0 {
            return Ok(None);
        }
        if self.tree.contains(item) {
            return self.view_vars(m, item).map(Some);
        }
        let owning = props::get(item, "owningView");
        if owning == 0 || objc::is_kind_of(item, "UIView") || !self.tree.contains(owning) {
            return Ok(None);
        }
        self.guide_vars(m, item, owning).map(Some)
    }

    fn view_vars(&mut self, m: &mut dyn Machine, v: Id) -> Result<Vars> {
        let x = Vars::new();
        let f = view::view(v, |d| d.frame);
        if v == self.root {
            self.vars.insert(v, x);
            self.eq(Lin::var(x.l), Self::konst(0.0), 1000.0);
            self.eq(Lin::var(x.t), Self::konst(0.0), 1000.0);
            match self.root_size {
                Some(s) => {
                    self.eq(Lin::var(x.w), Self::konst(s.width), 1000.0);
                    self.eq(Lin::var(x.h), Self::konst(s.height), 1000.0);
                }
                None => self.intrinsic(m, v, x)?,
            }
            return Ok(x);
        }
        let parent = self.tree.parent[&v];
        let p = self
            .vars(m, parent)?
            .expect("a view's superview is in its tree");
        self.vars.insert(v, x);
        if engine_placed(self.tree, v) {
            self.eq(Lin::var(x.l).minus(Lin::var(p.l)), Self::konst(f.x), STAY);
            self.eq(Lin::var(x.t).minus(Lin::var(p.t)), Self::konst(f.y), STAY);
            self.eq(Lin::var(x.w), Self::konst(f.width), STAY);
            self.eq(Lin::var(x.h), Self::konst(f.height), STAY);
            self.intrinsic(m, v, x)?;
            return Ok(x);
        }
        // Autoresizing, as constraints: each part moves by a fixed share
        // of the change in the superview's size.
        //
        // A stack view's arranged subview is placed by the stack. Across
        // the stack it is held as UIKit's stack holds it: filling the
        // stack, or at its leading or trailing edge or centre and no
        // wider than it, at its own size just below required. So the
        // app's own constraints between it and the stack win: Firefox
        // insets its empty-state labels 16pt inside their stack, whose
        // width follows the screen's.
        let cross = self.stack_cross(m, v, parent, x, p)?;
        let (mask, old) = (
            view::view(v, |d| d.autoresizing),
            view::view(parent, |d| d.frame),
        );
        for (axis, (pos, len, pp, plen, fpos, flen, old_len, bits)) in [
            (x.l, x.w, p.l, p.w, f.x, f.width, old.width, mask),
            (x.t, x.h, p.t, p.h, f.y, f.height, old.height, mask >> 3),
        ]
        .into_iter()
        .enumerate()
        {
            let held = if cross == Some(axis) {
                // Its size across, which the app's constraints can change.
                // Filling the stack, it is the stack's size, which follows
                // what's inside: only a stay, below the content's
                // compression resistance (Firefox's menu squares, a caption
                // under an icon in a row that fills, are as tall as both).
                let fills = props::get(parent, "alignment") == 0;
                self.eq(
                    Lin::var(len),
                    Self::konst(flen),
                    if fills { STAY } else { 999.0 },
                );
                continue;
            } else if cross.is_some() {
                // Along the stack: where the stack put it, just below
                // required, so its own constraints win (VLC's square
                // artwork, as tall as the column is wide, before the stack
                // has sized it).
                999.0
            } else {
                1000.0
            };
            let at = |new: f64| {
                view::resize_axis(
                    fpos,
                    flen,
                    old_len,
                    new,
                    bits & 1 != 0,
                    bits & 2 != 0,
                    bits & 4 != 0,
                )
            };
            let (p0, l0) = at(old_len);
            let (p1, l1) = at(old_len + 1.0);
            let (a, b) = (p1 - p0, l1 - l0);
            // pos = parent + p0 + a·(plen - old)
            self.eq(
                Lin::var(pos),
                Lin::var(pp).plus(plen, a).add(p0 - a * old_len),
                held,
            );
            self.eq(
                Lin::var(len),
                Lin::default().plus(plen, b).add(l0 - b * old_len),
                held,
            );
        }
        Ok(x)
    }

    /// For an arranged subview of a stack view, ties it across the stack
    /// as the stack's alignment does, and returns that axis (0 across a
    /// vertical stack, 1 across a horizontal one). The baseline
    /// alignments aren't tied, and keep the subview's frame.
    fn stack_cross(
        &mut self,
        m: &mut dyn Machine,
        v: Id,
        stack: Id,
        x: Vars,
        p: Vars,
    ) -> Result<Option<usize>> {
        if !objc::is_kind_of(stack, "UIStackView") || !super::stack::visible(m, stack)?.contains(&v)
        {
            return Ok(None);
        }
        let axis = if props::get(stack, "axis") == 1 { 0 } else { 1 };
        let [t, l, b, r] = if props::get(stack, "isLayoutMarginsRelativeArrangement") & 0xff != 0 {
            insets(m, stack, "layoutMargins")?
        } else {
            [0.0; 4]
        };
        let (pos, len, pp, plen, before, after) = if axis == 0 {
            (x.l, x.w, p.l, p.w, l, r)
        } else {
            (x.t, x.h, p.t, p.h, t, b)
        };
        let start = Lin::var(pp).add(before);
        let end = Lin::var(pp).plus(plen, 1.0).add(-after);
        let room = Lin::var(plen).add(-before - after);
        match props::get(stack, "alignment") {
            // Fill.
            0 => {
                self.eq(Lin::var(pos), start, 1000.0);
                self.eq(Lin::var(len), room, 1000.0);
                return Ok(Some(axis));
            }
            // Leading (top).
            1 => self.eq(Lin::var(pos), start, 1000.0),
            // Centre.
            3 => self.eq(
                Lin::var(pos).plus(len, 0.5),
                start.plus(plen, 0.5).add(-(before + after) / 2.0),
                1000.0,
            ),
            // Trailing (bottom).
            4 => self.eq(Lin::var(pos).plus(len, 1.0), end, 1000.0),
            _ => return Ok(None),
        }
        self.add(Lin::var(len), Op::LessOrEqual, room, 1000.0);
        Ok(Some(axis))
    }

    /// Hugging and compression resistance around the intrinsic size.
    fn intrinsic(&mut self, m: &mut dyn Machine, v: Id, x: Vars) -> Result<()> {
        objc::send(m, v, "intrinsicContentSize", &[])?;
        let size = [m.d(0), m.d(1)];
        let arranged = if objc::is_kind_of(v, "UIStackView") {
            super::stack::visible(m, v)?
        } else {
            Vec::new()
        };
        for (axis, (len, s)) in [(x.w, size[0]), (x.h, size[1])].into_iter().enumerate() {
            if s < 0.0 {
                continue;
            }
            let (hug, resist) = if arranged.is_empty() {
                (
                    priority_of(v, "_hug", axis, DEFAULT_HUGGING),
                    priority_of(v, "_resist", axis, DEFAULT_RESISTANCE),
                )
            } else {
                stack_priorities(m, v, &arranged, axis)?
            };
            self.add(Lin::var(len), Op::LessOrEqual, Self::konst(s), hug);
            self.add(Lin::var(len), Op::GreaterOrEqual, Self::konst(s), resist);
        }
        Ok(())
    }

    fn guide_vars(&mut self, m: &mut dyn Machine, g: Id, owning: Id) -> Result<Vars> {
        let o = self.vars(m, owning)?.expect("owning view is in the tree");
        let x = Vars::new();
        self.vars.insert(g, x);
        let is = |key: &str| props::get(owning, key) == g;
        // A guide's rectangle is in its view's bounds: what is visible.
        let origin = view::view(owning, |d| d.bounds_origin);
        let left = Lin::var(o.l).add(origin.x);
        let top = Lin::var(o.t).add(origin.y);
        let inset = |e: &mut Self, [t, l, b, r]: [f64; 4]| {
            e.eq(Lin::var(x.l), left.clone().add(l), 1000.0);
            e.eq(Lin::var(x.t), top.clone().add(t), 1000.0);
            e.eq(Lin::var(x.w), Lin::var(o.w).add(-l - r), 1000.0);
            e.eq(Lin::var(x.h), Lin::var(o.h).add(-t - b), 1000.0);
        };
        if is("_safeAreaLayoutGuide") {
            let i = insets(m, owning, "safeAreaInsets")?;
            inset(self, i);
        } else if is("_layoutMarginsGuide") {
            let i = insets(m, owning, "layoutMargins")?;
            inset(self, i);
        } else if is("_frameLayoutGuide") {
            inset(self, [0.0; 4]);
        } else if is("_keyboardLayoutGuide") {
            // With no keyboard shown, the guide is the bottom safe area.
            let bottom = insets(m, owning, "safeAreaInsets")?[2];
            self.eq(Lin::var(x.l), left, 1000.0);
            self.eq(Lin::var(x.w), Lin::var(o.w), 1000.0);
            self.eq(Lin::var(x.h), Self::konst(bottom), 1000.0);
            self.eq(Lin::var(x.t), top.plus(o.h, 1.0).add(-bottom), 1000.0);
        } else if is("_readableContentGuide") {
            // Within the margins, at most a readable width, centred.
            let [t, l, b, r] = insets(m, owning, "layoutMargins")?;
            self.add(
                Lin::var(x.l),
                Op::GreaterOrEqual,
                left.clone().add(l),
                1000.0,
            );
            self.add(
                Lin::var(x.l).plus(x.w, 1.0),
                Op::LessOrEqual,
                left.clone().plus(o.w, 1.0).add(-r),
                1000.0,
            );
            self.add(
                Lin::var(x.w),
                Op::LessOrEqual,
                Self::konst(READABLE_WIDTH),
                1000.0,
            );
            self.eq(
                Lin::var(x.l).plus(x.w, 0.5),
                left.plus(o.w, 0.5).add((l - r) / 2.0),
                1000.0,
            );
            self.eq(Lin::var(x.w), Lin::var(o.w).add(-l - r), 999.0);
            self.eq(Lin::var(x.t), top.add(t), 1000.0);
            self.eq(Lin::var(x.h), Lin::var(o.h).add(-t - b), 1000.0);
        } else if is("_contentLayoutGuide") {
            // The content's size is what the constraints make it. Where
            // they leave it open, as with content at least as tall as the
            // scroll view, it follows the scroll view's size: UIKit's engine
            // keeps such a bound tight as the scroll view resizes (Firefox's
            // bookmarks empty state is centred in the visible area). A size
            // the app set itself is kept.
            let size = content_size(m, owning)?;
            let ours = with(|s| s.content_written.get(&owning).copied())
                == Some((size.width, size.height));
            self.eq(Lin::var(x.l), Lin::var(o.l), 1000.0);
            self.eq(Lin::var(x.t), Lin::var(o.t), 1000.0);
            if ours || (size.width, size.height) == (0.0, 0.0) {
                self.eq(Lin::var(x.w), Lin::var(o.w), FOLLOW);
                self.eq(Lin::var(x.h), Lin::var(o.h), FOLLOW);
            } else {
                self.eq(Lin::var(x.w), Self::konst(size.width), STAY);
                self.eq(Lin::var(x.h), Self::konst(size.height), STAY);
            }
            self.content_guides.push((owning, g));
        } else {
            // A guide the app added: only its constraints place it.
            for v in [x.l, x.t, x.w, x.h] {
                self.eq(Lin::var(v), Self::konst(0.0), STAY);
            }
        }
        Ok(x)
    }

    /// An item's attribute as an expression of its variables.
    fn attribute(&mut self, m: &mut dyn Machine, item: Id, attr: u64) -> Result<Option<Lin>> {
        let Some(x) = self.vars(m, item)? else {
            return Ok(None);
        };
        let margins = |m: &mut dyn Machine| -> Result<[f64; 4]> {
            if objc::is_kind_of(item, "UIView") {
                insets(m, item, "layoutMargins")
            } else {
                Ok([0.0; 4])
            }
        };
        let left = Lin::var(x.l);
        let right = Lin::var(x.l).plus(x.w, 1.0);
        let top = Lin::var(x.t);
        let bottom = Lin::var(x.t).plus(x.h, 1.0);
        Ok(Some(match attr {
            // Left to right: leading is left.
            LEFT | LEADING => left,
            RIGHT | TRAILING => right,
            TOP => top,
            BOTTOM => bottom,
            WIDTH => Lin::var(x.w),
            HEIGHT => Lin::var(x.h),
            CENTER_X => Lin::var(x.l).plus(x.w, 0.5),
            CENTER_Y => Lin::var(x.t).plus(x.h, 0.5),
            FIRST_BASELINE | LAST_BASELINE => {
                let (ascent, descent) = font_metrics(m, item)?;
                match (attr, ascent) {
                    (FIRST_BASELINE, Some(a)) => top.add(a),
                    (_, Some(_)) => bottom.add(-descent),
                    _ => bottom,
                }
            }
            LEFT_MARGIN | LEADING_MARGIN => left.add(margins(m)?[1]),
            RIGHT_MARGIN | TRAILING_MARGIN => right.add(-margins(m)?[3]),
            TOP_MARGIN => top.add(margins(m)?[0]),
            BOTTOM_MARGIN => bottom.add(-margins(m)?[2]),
            CENTER_X_MARGINS => {
                let [_, l, _, r] = margins(m)?;
                Lin::var(x.l).plus(x.w, 0.5).add((l - r) / 2.0)
            }
            CENTER_Y_MARGINS => {
                let [t, _, b, _] = margins(m)?;
                Lin::var(x.t).plus(x.h, 0.5).add((t - b) / 2.0)
            }
            _ => return Ok(None),
        }))
    }

    /// Adds an `NSLayoutConstraint`, if both its items are in the tree.
    fn constraint(&mut self, m: &mut dyn Machine, c: Id) -> Result<()> {
        let [a, b] = items_of(c);
        let (fa, sa) = (
            props::get(c, "firstAttribute"),
            props::get(c, "secondAttribute"),
        );
        let Some(lhs) = self.attribute(m, a, fa)? else {
            return Ok(());
        };
        let constant = props::get_f64(c, "constant");
        let rhs = if b == 0 || sa == 0 {
            Self::konst(constant)
        } else {
            let Some(r) = self.attribute(m, b, sa)? else {
                return Ok(());
            };
            r.scaled(props::get_f64(c, "multiplier")).add(constant)
        };
        let op = match props::get(c, "relation") as i64 {
            -1 => Op::LessOrEqual,
            1 => Op::GreaterOrEqual,
            _ => Op::Equal,
        };
        self.add(lhs, op, rhs, props::get_f64(c, "priority"));
        Ok(())
    }

    /// A variable's solved value; one no constraint uses is 0, as the
    /// solver has it.
    fn value(&self, v: Variable) -> f64 {
        self.numbers.get(&v).map_or(0.0, |&n| self.values[n])
    }

    fn rect(&self, item: Id) -> Option<Rect> {
        let x = self.vars.get(&item)?;
        Some(Rect::new(
            self.value(x.l),
            self.value(x.t),
            self.value(x.w),
            self.value(x.h),
        ))
    }
}

/// Whether a required constraint fixes `v`'s width (axis 0) or height.
fn fixed_size(v: Id, axis: usize) -> bool {
    let attr = if axis == 0 { WIDTH } else { HEIGHT };
    with(|s| {
        s.active.iter().any(|&c| {
            let [a, b] = items_of(c);
            a == v
                && (b == 0 || props::get(c, "secondAttribute") == 0)
                && props::get(c, "firstAttribute") == attr
                && props::get(c, "relation") == 0
                && props::get_f64(c, "priority") >= 1000.0
        })
    })
}

/// A stack view's hugging and compression resistance along an axis. In
/// UIKit its size comes from required constraints to its arranged
/// subviews, so it grows or shrinks only as far as one of them does: at
/// the lowest priority among them, and not at all when each has a fixed
/// size.
///
/// Across its axis, a stack that doesn't fill (leading, centre, trailing
/// alignment) holds its items only with inequalities, and hugs them with
/// a constraint just below the fitting priority (UIKit's
/// `UISV-canvas-fit`), so a fitting size's target width wins over it. A
/// multi-line label there wraps to the width it gets rather than holding
/// the stack at its text's one-line width.
fn stack_priorities(
    m: &mut dyn Machine,
    stack: Id,
    arranged: &[Id],
    axis: usize,
) -> Result<(f64, f64)> {
    let mut hug = REQUIRED;
    let mut resist = REQUIRED;
    let vertical = props::get(stack, "axis") == 1;
    let across = (axis == 0) == vertical;
    let fills = props::get(stack, "alignment") == 0;
    if across && !fills {
        hug = FITTING_PRIORITY - 1.0;
    }
    for &v in arranged {
        if fixed_size(v, axis) {
            continue;
        }
        hug = hug.min(priority_of(v, "_hug", axis, DEFAULT_HUGGING));
        let wraps = across
            && !fills
            && axis == 0
            && objc::is_kind_of(v, "UILabel")
            && objc::send(m, v, "numberOfLines", &[])? != 1;
        let r = if wraps {
            FITTING_PRIORITY - 1.0
        } else {
            priority_of(v, "_resist", axis, DEFAULT_RESISTANCE)
        };
        resist = resist.min(r);
    }
    Ok((hug, resist))
}

fn priority_of(v: Id, key: &str, axis: usize, default: f64) -> f64 {
    match props::get(v, &format!("{key}{axis}")) {
        0 => default,
        bits => f64::from_bits(bits),
    }
}

/// A text view's font ascent and descent, for its baselines.
fn font_metrics(m: &mut dyn Machine, item: Id) -> Result<(Option<f64>, f64)> {
    if !objc::responds_to(item, objc::sel("font")) {
        return Ok((None, 0.0));
    }
    let font = objc::send(m, item, "font", &[])?;
    if font == 0 {
        return Ok((None, 0.0));
    }
    objc::send(m, font, "ascender", &[])?;
    let ascent = m.d(0);
    objc::send(m, font, "descender", &[])?;
    Ok((Some(ascent), -m.d(0)))
}

fn content_size(m: &mut dyn Machine, scroll: Id) -> Result<Size> {
    objc::send(m, scroll, "contentSize", &[])?;
    Ok(Size {
        width: m.d(0),
        height: m.d(1),
    })
}

/// Makes the constraints for `tree`: every active constraint that lies
/// within it, and every view the engine places. They are solved by
/// `Engine::solve`.
fn build<'a>(m: &mut dyn Machine, tree: &'a Tree, root_size: Option<Size>) -> Result<Engine<'a>> {
    let mut e = Engine {
        pending: Vec::new(),
        values: Vec::new(),
        numbers: HashMap::new(),
        vars: HashMap::new(),
        tree,
        root: tree.order[0],
        root_size,
        content_guides: Vec::new(),
    };
    e.vars(m, e.root)?;
    for &v in &tree.order {
        if engine_placed(tree, v) {
            e.vars(m, v)?;
        }
    }
    let active = with(|s| s.active.clone());
    for c in active {
        let [a, b] = items_of(c).map(item_view);
        if tree.contains(a) && (b == 0 || tree.contains(b)) {
            e.constraint(m, c)?;
        }
    }
    Ok(e)
}

/// Rounds to the screen's pixels, as UIKit does.
fn round(v: f64, scale: f64) -> f64 {
    (v * scale).round() / scale
}

/// Solves `root`'s tree and sets the frames that changed; true if any did.
fn solve_tree(m: &mut dyn Machine, root: Id) -> Result<bool> {
    let tree = Tree::of(root);
    if !tree.order.iter().any(|&v| engine_placed(&tree, v)) {
        return Ok(false);
    }
    let f = view::view(root, |d| d.frame);
    let size = Size {
        width: f.width,
        height: f.height,
    };
    let mut e = build(m, &tree, Some(size))?;
    e.solve();
    let scale = crate::env::device().scale.max(1.0);
    let mut changed = false;
    with(|s| s.writing = true);
    let result = (|| {
        for &v in &tree.order {
            if !engine_placed(&tree, v) {
                continue;
            }
            let (Some(r), Some(p)) = (e.rect(v), e.rect(tree.parent[&v])) else {
                continue;
            };
            let new = Rect::new(
                round(r.x - p.x, scale),
                round(r.y - p.y, scale),
                round(r.width.max(0.0), scale),
                round(r.height.max(0.0), scale),
            );
            if view::view(v, |d| d.frame) != new {
                changed = true;
                // A subview moved by its constraints is laid out in its
                // superview's layoutSubviews, as in UIKit: the superview
                // (and its view controller) get a layout pass.
                view::view(tree.parent[&v], |d| d.needs_layout = true);
                objc::send_f(
                    m,
                    v,
                    "setFrame:",
                    &[],
                    &[new.x, new.y, new.width, new.height],
                )?;
            }
        }
        // Each layout guide's solved rectangle, in its view's bounds, for
        // `layoutFrame`.
        let guides: Vec<Id> = e
            .vars
            .keys()
            .copied()
            .filter(|&g| objc::is_kind_of(g, "UILayoutGuide"))
            .collect();
        for g in guides {
            let owning = props::get(g, "owningView");
            let (Some(r), Some(p)) = (e.rect(g), e.rect(owning)) else {
                continue;
            };
            let origin = view::view(owning, |d| d.bounds_origin);
            let frame = [
                r.x - p.x + origin.x,
                r.y - p.y + origin.y,
                r.width.max(0.0),
                r.height.max(0.0),
            ];
            for (k, v) in ["_lfX", "_lfY", "_lfW", "_lfH"].into_iter().zip(frame) {
                props::set_raw(g, k, v.to_bits());
            }
            props::set_raw(g, "_lfSet", 1);
        }
        for &(scroll, guide) in &e.content_guides {
            let Some(r) = e.rect(guide) else { continue };
            let old = content_size(m, scroll)?;
            let (w, h) = (
                round(r.width.max(0.0), scale),
                round(r.height.max(0.0), scale),
            );
            with(|s| s.content_written.insert(scroll, (w, h)));
            if (old.width, old.height) != (w, h) {
                changed = true;
                objc::send_f(m, scroll, "setContentSize:", &[], &[w, h])?;
            }
        }
        Ok(())
    })();
    with(|s| s.writing = false);
    result.map(|()| changed)
}

/// `systemLayoutSizeFittingSize:`: the size `v`'s constraints give it
/// when its own size is free, as near `target` as the fitting priorities
/// allow.
pub(crate) fn fitting_size(
    m: &mut dyn Machine,
    v: Id,
    target: Size,
    priorities: [f64; 2],
) -> Result<Size> {
    let tree = Tree::of(v);
    let solve = |m: &mut dyn Machine| -> Result<Engine> {
        let mut e = build(m, &tree, None)?;
        let x = e.vars[&v];
        for (len, t, p) in [
            (x.w, target.width, priorities[0]),
            (x.h, target.height, priorities[1]),
        ] {
            // UILayoutFittingExpandedSize asks for as large as allowed.
            let t = if t >= 1e5 { 1e5 } else { t.max(0.0) };
            e.eq(Lin::var(len), Engine::konst(t), p);
        }
        e.solve();
        Ok(e)
    };
    let mut e = solve(m)?;
    // A multi-line label is as tall as its text at the width it gets, so
    // give the labels their solved widths and solve again, as UIKit's
    // labels take their widths for their preferred layout width.
    let mut rewrapped = false;
    for &item in &tree.order {
        if item == v
            || !objc::is_kind_of(item, "UILabel")
            || objc::send(m, item, "numberOfLines", &[])? == 1
        {
            continue;
        }
        let Some(r) = e.rect(item) else { continue };
        let f = view::view(item, |d| d.frame);
        if r.width > 0.0 && (r.width - f.width).abs() > 0.5 {
            view::view(item, |d| d.frame.width = r.width);
            rewrapped = true;
        }
    }
    if rewrapped {
        e = solve(m)?;
    }
    // Rounded up to the screen's pixels, as the labels inside are: a row
    // of Firefox's menu squares is 61.33pt tall at 3x.
    let r = e.rect(v).unwrap_or_default();
    let scale = crate::env::scale();
    let up = |v: f64| ((v.max(0.0) * scale) - 1e-6).ceil().max(0.0) / scale;
    Ok(Size {
        width: up(r.width),
        height: up(r.height),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solve(f: impl FnOnce(&mut Solver, [Variable; 4])) -> [f64; 4] {
        let mut s = Solver::new();
        let v = [
            Variable::new(),
            Variable::new(),
            Variable::new(),
            Variable::new(),
        ];
        f(&mut s, v);
        v.map(|x| s.get_value(x))
    }

    fn c(lhs: Lin, op: Op, rhs: Lin, p: f64) -> Constraint {
        Constraint::new(lhs.minus(rhs).expr(), op, strength(p))
    }

    #[test]
    fn priorities_order() {
        let ps = [1.0, 50.0, 250.0, 251.0, 750.0, 999.0];
        for w in ps.windows(2) {
            assert!(strength(w[0]).value() < strength(w[1]).value());
        }
        assert_eq!(strength(1000.0), Strength::REQUIRED);
        assert!(strength(999.0).value() < Strength::REQUIRED.value());
    }

    #[test]
    fn pinned_edges_and_hugging() {
        // A 300-wide container; a label hugs 80 but is pinned 16 from
        // both sides, so the required pins win.
        let [l, w, _, _] = solve(|s, [l, w, ..]| {
            let k = |x| Lin::default().add(x);
            s.add_constraint(c(Lin::var(l), Op::Equal, k(16.0), 1000.0))
                .unwrap();
            s.add_constraint(c(Lin::var(l).plus(w, 1.0), Op::Equal, k(284.0), 1000.0))
                .unwrap();
            s.add_constraint(c(Lin::var(w), Op::LessOrEqual, k(80.0), 250.0))
                .unwrap();
        });
        assert_eq!((l, w), (16.0, 268.0));
    }

    #[test]
    fn higher_priority_wins() {
        let [w, ..] = solve(|s, [w, ..]| {
            let k = |x| Lin::default().add(x);
            s.add_constraint(c(Lin::var(w), Op::Equal, k(100.0), 750.0))
                .unwrap();
            s.add_constraint(c(Lin::var(w), Op::Equal, k(40.0), 251.0))
                .unwrap();
            s.add_constraint(c(Lin::var(w), Op::Equal, k(10.0), 250.0))
                .unwrap();
        });
        assert_eq!(w, 100.0);
    }

    #[test]
    fn centring_with_multiplier() {
        // A child 0.5 the width of a 200-wide parent, centred in it.
        let [x, w, ..] = solve(|s, [x, w, ..]| {
            let k = |x| Lin::default().add(x);
            s.add_constraint(c(Lin::var(w), Op::Equal, k(200.0).scaled(0.5), 1000.0))
                .unwrap();
            s.add_constraint(c(Lin::var(x).plus(w, 0.5), Op::Equal, k(100.0), 1000.0))
                .unwrap();
        });
        assert_eq!((x, w), (50.0, 100.0));
    }

    fn engine(tree: &Tree) -> Engine<'_> {
        Engine {
            pending: Vec::new(),
            values: Vec::new(),
            numbers: HashMap::new(),
            vars: HashMap::new(),
            tree,
            root: 0,
            root_size: None,
            content_guides: Vec::new(),
        }
    }

    /// A width pinned to `w`, wanting `want` at a lower priority, and a
    /// left edge at 10: the solved width and left.
    fn pinned(w: f64, want: f64) -> (f64, f64) {
        let tree = Tree {
            parent: HashMap::new(),
            order: vec![0],
        };
        let mut e = engine(&tree);
        let x = Vars::new();
        e.eq(Lin::var(x.w), Engine::konst(w), 1000.0);
        e.eq(Lin::var(x.w), Engine::konst(want), 250.0);
        e.eq(Lin::var(x.l), Engine::konst(10.0), 1000.0);
        e.solve();
        (e.value(x.w), e.value(x.l))
    }

    #[test]
    fn solutions_are_reused_only_for_the_same_constraints() {
        assert_eq!(pinned(120.0, 80.0), (120.0, 10.0));
        // The same constraints over new variables: the kept solution.
        assert_eq!(pinned(120.0, 80.0), (120.0, 10.0));
        // A different constant is a different solve.
        assert_eq!(pinned(90.0, 80.0), (90.0, 10.0));
        // A variable no constraint uses reads as 0.
        let tree = Tree {
            parent: HashMap::new(),
            order: vec![0],
        };
        let mut e = engine(&tree);
        e.solve();
        assert_eq!(e.value(Variable::new()), 0.0);
    }

    #[test]
    fn rounds_to_pixels() {
        assert_eq!(round(10.2, 3.0), 31.0 / 3.0);
        assert_eq!(round(10.2, 2.0), 10.0);
    }
}
