//! Runs a scene-based "Hello, world" app written against the runtime's
//! classes, without an arm64 CPU: the app's classes are defined with host
//! functions, and a small machine runs host functions only.

use std::sync::Arc as Rc;
use std::sync::Mutex as RefCell;

use cerise_abi::{Machine, Result, Trap};
use cerise_runtime::env::{Control, Device, Environment, FrontEnd};
use cerise_runtime::graphics::{DrawOp, Frame, Rect};
use cerise_runtime::{exports, foundation, objc};

/// A machine that can only call host functions.
#[derive(Default)]
struct HostOnly {
    x: [u64; 31],
    d: [f64; 32],
    tail: Option<u64>,
}

impl Machine for HostOnly {
    fn x(&self, i: usize) -> u64 {
        self.x[i]
    }
    fn set_x(&mut self, i: usize, v: u64) {
        self.x[i] = v;
    }
    fn d(&self, i: usize) -> f64 {
        self.d[i]
    }
    fn set_d(&mut self, i: usize, v: f64) {
        self.d[i] = v;
    }
    fn sp(&self) -> u64 {
        0
    }
    fn call(&mut self, mut addr: u64, x: &[u64], d: &[f64]) -> Result<()> {
        self.x[..x.len()].copy_from_slice(x);
        self.d[..d.len()].copy_from_slice(d);
        loop {
            let (f, _) = cerise_abi::lookup(addr)
                .ok_or(Trap::Crash(format!("not a host function: {addr:#x}")))?;
            let saved = self.tail.take();
            f(self)?;
            match std::mem::replace(&mut self.tail, saved) {
                Some(next) => addr = next,
                None => return Ok(()),
            }
        }
    }
    fn tail_call(&mut self, addr: u64) {
        self.tail = Some(addr);
    }
}

struct Capture(Rc<RefCell<Vec<Frame>>>);

impl FrontEnd for Capture {
    fn frame(&mut self, frame: &Frame) -> Control {
        self.0.lock().unwrap().push(frame.clone());
        Control::Exit(0)
    }
}

fn call(m: &mut dyn Machine, symbol: &str, x: &[u64]) -> Result<u64> {
    let addr = exports::lookup(symbol).unwrap().address();
    m.call(addr, x, &[])?;
    Ok(m.x(0))
}

fn did_finish(m: &mut dyn Machine) -> Result<()> {
    m.set_x(0, 1);
    Ok(())
}

fn configuration(m: &mut dyn Machine) -> Result<()> {
    let session = m.x(3);
    let role = objc::send(m, session, "role", &[])?;
    let cls = objc::class_named("UISceneConfiguration").unwrap();
    let name = foundation::string("Default Configuration");
    let config = objc::send(m, cls, "configurationWithName:sessionRole:", &[name, role])?;
    m.set_x(0, config);
    Ok(())
}

fn will_connect(m: &mut dyn Machine) -> Result<()> {
    let (this, scene) = (m.x(0), m.x(2));
    let window_cls = objc::class_named("UIWindow").unwrap();
    let window = objc::send(m, window_cls, "alloc", &[])?;
    let window = objc::send(m, window, "initWithWindowScene:", &[scene])?;
    // Keep the window alive, as the scene delegate's `window` property would.
    let _ = this;
    let vc_cls = objc::class_named("ViewController").unwrap();
    let vc = objc::send(m, vc_cls, "alloc", &[])?;
    let vc = objc::send(m, vc, "init", &[])?;
    objc::send(m, window, "setRootViewController:", &[vc])?;
    objc::send(m, window, "makeKeyAndVisible", &[])?;
    gradient_layer_masks_a_view(m, scene)?;
    Ok(())
}

fn view_did_load(m: &mut dyn Machine) -> Result<()> {
    let this = m.x(0);
    let vc_cls = objc::class_named("UIViewController").unwrap();
    objc::send_super(m, this, vc_cls, "viewDidLoad", &[], &[])?;
    let view = objc::send(m, this, "view", &[])?;
    let white = objc::send(m, objc::class_named("UIColor").unwrap(), "whiteColor", &[])?;
    objc::send(m, view, "setBackgroundColor:", &[white])?;
    snapshot(m)?;
    empty_attributed_string(m)?;
    nested_layout_solves(m)?;
    controller_safe_area(m)?;
    typed_text(m)?;
    keyboard(m)?;
    menu_cell_fits(m)?;
    sheet_geometry(m)?;
    alternate_icons(m)?;
    value_cell_detail_fits(m)?;
    stack_wraps_labels(m)?;
    label_color_over_attributed(m)?;
    navigation_bar_content(m)?;
    cell_labels_return(m)?;
    pattern_color(m)?;
    sublayer_order(m)?;
    orphaned_subview(m)?;
    tap_closes_its_view(m)?;
    search_bar(m)?;
    dark_appearance(m)?;
    appearance_transition(m)?;
    stack_follows_constraints(m)?;
    content_follows_scroll_view(m)?;
    cell_configuration(m)?;
    scroll_inset_offset(m)?;
    objc::send(m, view, "bounds", &[])?;
    let bounds = [m.d(0), m.d(1), m.d(2), m.d(3)];
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "alloc", &[])?;
    let label = objc::send_f(m, label, "initWithFrame:", &[], &bounds)?;
    objc::send(m, label, "setText:", &[foundation::string("Hello, world")])?;
    objc::send(m, label, "setTextAlignment:", &[1])?;
    let font = objc::send_f(
        m,
        objc::class_named("UIFont").unwrap(),
        "boldSystemFontOfSize:",
        &[],
        &[28.0],
    )?;
    objc::send(m, label, "setFont:", &[font])?;
    objc::send(m, label, "setAutoresizingMask:", &[18])?;
    objc::send(m, view, "addSubview:", &[label])?;
    objc::release(m, label)?;
    text_field_sizes(m)?;
    label_pixel_sizes(m)?;
    menu_squares_fit(m)?;
    scaled_view_hits(m)?;
    switch_size(m)?;
    list_content_value_cell(m)?;
    image_from_swift_data(m)?;
    subtitle_cell_height(m)?;
    editing_cell_accessories(m)?;
    pdf_page_draws(m)?;
    text_field_side_views(m)?;
    stack_follows_new_label_text(m)?;
    page_view_controller(m)?;
    table_view(m)?;
    table_header_views(m)?;
    progress_view(m)?;
    stack_keeps_fixed_widths(m)?;
    coder_and_request_defaults(m)?;
    user_activity(m)?;
    spotlight_index(m)?;
    locale_display_names(m)?;
    layer_renders_label(m)?;
    readding_subview_lays_out(m)?;
    tint_dimming(m)?;
    preferred_content_size(m)?;
    popover(m)?;
    leading_stack_fitting(m)?;
    remove_target_takes_actions(m)?;
    child_disappears(m)?;
    image_from_cgimage(m)?;
    regular_expressions(m)?;
    segmented_control(m)?;
    toolbar_items(m)
}

/// A page view controller shows its page in a scroll view among its
/// view's subviews, and swaps pages as children.
fn page_view_controller(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("UIPageViewController").unwrap();
    let pages = objc::send(m, cls, "alloc", &[])?;
    let pages = objc::send(
        m,
        pages,
        "initWithTransitionStyle:navigationOrientation:options:",
        &[1, 0, 0],
    )?;
    let v = objc::send(m, pages, "view", &[])?;
    let subviews = foundation::collections::items(objc::send(m, v, "subviews", &[])?);
    assert_eq!(subviews.len(), 1);
    let scroll = subviews[0];
    assert!(objc::is_kind_of(scroll, "UIScrollView"));
    let vc_cls = objc::class_named("UIViewController").unwrap();
    let a = objc::send(m, vc_cls, "new", &[])?;
    let b = objc::send(m, vc_cls, "new", &[])?;
    objc::send(m, b, "loadViewIfNeeded", &[])?;
    assert_eq!(objc::send(m, b, "isViewLoaded", &[])? & 0xff, 1);
    for (page, other) in [(a, b), (b, a)] {
        let list = foundation::collections::array(&[page]);
        objc::send(
            m,
            pages,
            "setViewControllers:direction:animated:completion:",
            &[list, 0, 0, 0],
        )?;
        let shown = foundation::collections::items(objc::send(m, pages, "viewControllers", &[])?);
        assert_eq!(shown, vec![page]);
        let children =
            foundation::collections::items(objc::send(m, pages, "childViewControllers", &[])?);
        assert_eq!(children, vec![page]);
        let pv = objc::send(m, page, "view", &[])?;
        assert_eq!(objc::send(m, pv, "superview", &[])?, scroll);
        assert_eq!(objc::send(m, other, "parentViewController", &[])?, 0);
    }
    for o in [pages, a, b] {
        objc::release(m, o)?;
    }
    Ok(())
}

static EXTRA_ROWS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn rows(m: &mut dyn Machine) -> Result<()> {
    let section = m.x(3);
    let extra = EXTRA_ROWS.load(std::sync::atomic::Ordering::Relaxed);
    m.set_x(0, if section == 0 { 2 + extra } else { 3 });
    Ok(())
}

fn sections(m: &mut dyn Machine) -> Result<()> {
    m.set_x(0, 2);
    Ok(())
}

fn cell(m: &mut dyn Machine) -> Result<()> {
    let (table, path) = (m.x(2), m.x(3));
    let id = foundation::string("Cell");
    let c = objc::send(
        m,
        table,
        "dequeueReusableCellWithIdentifier:forIndexPath:",
        &[id, path],
    )?;
    let label = objc::send(m, c, "textLabel", &[])?;
    objc::send(m, label, "setText:", &[foundation::string("Row")])?;
    m.set_x(0, c);
    Ok(())
}

fn header_title(m: &mut dyn Machine) -> Result<()> {
    let section = m.x(3);
    let t = if section == 1 {
        foundation::string("General")
    } else {
        0
    };
    m.set_x(0, t);
    Ok(())
}

/// An inset grouped table asks its data source for its rows and lays
/// them out in rounded sections, under their headers.
fn table_view(m: &mut dyn Machine) -> Result<()> {
    let nsobject = objc::class_named("NSObject");
    let ds_cls = objc::define_class("TableSource", nsobject, false);
    objc::add_method(ds_cls, "numberOfSectionsInTableView:", sections);
    objc::add_method(ds_cls, "tableView:numberOfRowsInSection:", rows);
    objc::add_method(ds_cls, "tableView:cellForRowAtIndexPath:", cell);
    objc::add_method(ds_cls, "tableView:titleForHeaderInSection:", header_title);
    let ds = objc::send(m, ds_cls, "new", &[])?;
    let table = objc::send(m, objc::class_named("UITableView").unwrap(), "alloc", &[])?;
    let table = objc::send_f(
        m,
        table,
        "initWithFrame:style:",
        &[2],
        &[0.0, 0.0, 402.0, 800.0],
    )?;
    let cell_cls = objc::class_named("UITableViewCell").unwrap();
    objc::send(
        m,
        table,
        "registerClass:forCellReuseIdentifier:",
        &[cell_cls, foundation::string("Cell")],
    )?;
    objc::send(m, table, "setDataSource:", &[ds])?;
    objc::send(m, table, "layoutIfNeeded", &[])?;
    assert_eq!(objc::send(m, table, "numberOfSections", &[])?, 2);
    assert_eq!(objc::send(m, table, "numberOfRowsInSection:", &[1])?, 3);
    let rect = |m: &mut dyn Machine, s: u64, r: u64| -> Result<[f64; 4]> {
        let ipc = objc::class_named("NSIndexPath").unwrap();
        let path = objc::send(m, ipc, "indexPathForRow:inSection:", &[r, s])?;
        objc::send(m, table, "rectForRowAtIndexPath:", &[path])?;
        Ok([m.d(0), m.d(1), m.d(2), m.d(3)])
    };
    // The first section starts below a 35-point header, inset 16 points.
    assert_eq!(rect(m, 0, 0)?, [16.0, 35.0, 370.0, 52.0]);
    assert_eq!(rect(m, 0, 1)?[1], 87.0);
    // Then a 17-point footer and a titled header.
    assert_eq!(rect(m, 1, 0)?[1], 139.0 + 17.0 + 45.0);
    let ipc = objc::class_named("NSIndexPath").unwrap();
    let path = objc::send(m, ipc, "indexPathForRow:inSection:", &[2, 1])?;
    let c = objc::send(m, table, "cellForRowAtIndexPath:", &[path])?;
    assert_ne!(c, 0);
    let label = objc::send(m, c, "textLabel", &[])?;
    let text = objc::send(m, label, "text", &[])?;
    assert_eq!(foundation::string_value(text).as_deref(), Some("Row"));
    // A cell above another in its section draws a one-point separator
    // along its bottom edge, inset under its text.
    let path = objc::send(m, ipc, "indexPathForRow:inSection:", &[0, 1])?;
    let above = objc::send(m, table, "cellForRowAtIndexPath:", &[path])?;
    let begin = exports::lookup("_UIGraphicsBeginImageContextWithOptions").unwrap();
    m.call(begin.address(), &[0], &[370.0, 52.0, 1.0])?;
    objc::send_f(
        m,
        above,
        "drawViewHierarchyInRect:afterScreenUpdates:",
        &[1],
        &[0.0, 0.0, 370.0, 52.0],
    )?;
    let img = call(m, "_UIGraphicsGetImageFromCurrentImageContext", &[])?;
    call(m, "_UIGraphicsEndImageContext", &[])?;
    let ops = cerise_runtime::uikit::image::image_ops(img, Rect::new(0.0, 0.0, 370.0, 52.0));
    let lines: Vec<Rect> = ops
        .iter()
        .filter_map(|op| match op {
            DrawOp::Fill { rect, .. } if rect.height < 2.0 => Some(*rect),
            _ => None,
        })
        .collect();
    assert_eq!(lines, vec![Rect::new(16.0, 51.0, 338.0, 1.0)]);
    let header = objc::send(m, table, "headerViewForSection:", &[1])?;
    let hl = objc::send(m, header, "textLabel", &[])?;
    let ht = objc::send(m, hl, "text", &[])?;
    assert_eq!(foundation::string_value(ht).as_deref(), Some("GENERAL"));
    // The content size follows a reload straight away, before the next
    // layout pass, as UIKit's does.
    objc::send(m, table, "contentSize", &[])?;
    let before = m.d(1);
    EXTRA_ROWS.store(1, std::sync::atomic::Ordering::Relaxed);
    objc::send(m, table, "reloadData", &[])?;
    objc::send(m, table, "contentSize", &[])?;
    assert_eq!(m.d(1), before + 52.0);
    EXTRA_ROWS.store(0, std::sync::atomic::Ordering::Relaxed);
    objc::release(m, table)?;
    objc::release(m, ds)
}

static HEADER_ASKS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn header_view(m: &mut dyn Machine) -> Result<()> {
    HEADER_ASKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (table, section) = (m.x(2), m.x(3));
    let id = foundation::string("Header");
    let v = objc::send(
        m,
        table,
        "dequeueReusableHeaderFooterViewWithIdentifier:",
        &[id],
    )?;
    let label = objc::send(m, v, "textLabel", &[])?;
    let text = if section == 0 { "FIRST" } else { "SECOND" };
    objc::send(m, label, "setText:", &[foundation::string(text)])?;
    m.set_x(0, v);
    Ok(())
}

/// A header view the delegate gives stays with its section across
/// layouts, as in UIKit, until the table reloads.
fn table_header_views(m: &mut dyn Machine) -> Result<()> {
    let nsobject = objc::class_named("NSObject");
    let cls = objc::define_class("HeaderSource", nsobject, false);
    objc::add_method(cls, "numberOfSectionsInTableView:", sections);
    objc::add_method(cls, "tableView:numberOfRowsInSection:", rows);
    objc::add_method(cls, "tableView:cellForRowAtIndexPath:", cell);
    objc::add_method(cls, "tableView:viewForHeaderInSection:", header_view);
    let ds = objc::send(m, cls, "new", &[])?;
    let table = objc::send(m, objc::class_named("UITableView").unwrap(), "alloc", &[])?;
    let table = objc::send_f(
        m,
        table,
        "initWithFrame:style:",
        &[2],
        &[0.0, 0.0, 402.0, 800.0],
    )?;
    let cell_cls = objc::class_named("UITableViewCell").unwrap();
    objc::send(
        m,
        table,
        "registerClass:forCellReuseIdentifier:",
        &[cell_cls, foundation::string("Cell")],
    )?;
    let header_cls = objc::class_named("UITableViewHeaderFooterView").unwrap();
    objc::send(
        m,
        table,
        "registerClass:forHeaderFooterViewReuseIdentifier:",
        &[header_cls, foundation::string("Header")],
    )?;
    objc::send(m, table, "setDataSource:", &[ds])?;
    objc::send(m, table, "setDelegate:", &[ds])?;
    objc::send(m, table, "layoutIfNeeded", &[])?;
    let first = [
        objc::send(m, table, "headerViewForSection:", &[0])?,
        objc::send(m, table, "headerViewForSection:", &[1])?,
    ];
    assert_ne!(first[0], 0);
    assert_ne!(first[0], first[1]);
    let asked = HEADER_ASKS.load(std::sync::atomic::Ordering::Relaxed);
    assert_eq!(asked, 2);
    for _ in 0..2 {
        objc::send(m, table, "setNeedsLayout", &[])?;
        objc::send(m, table, "layoutIfNeeded", &[])?;
    }
    assert_eq!(
        HEADER_ASKS.load(std::sync::atomic::Ordering::Relaxed),
        asked
    );
    for (s, v) in first.iter().enumerate() {
        assert_eq!(
            objc::send(m, table, "headerViewForSection:", &[s as u64])?,
            *v
        );
    }
    objc::send(m, table, "reloadData", &[])?;
    objc::send(m, table, "layoutIfNeeded", &[])?;
    assert_eq!(
        HEADER_ASKS.load(std::sync::atomic::Ordering::Relaxed),
        asked + 2
    );
    objc::release(m, table)?;
    objc::release(m, ds)
}

/// A progress view keeps the float it is given, as its setter and its
/// `progress` property see it.
fn progress_view(m: &mut dyn Machine) -> Result<()> {
    use foundation::props::{as_float_reg, float_bits};
    let cls = objc::class_named("UIProgressView").unwrap();
    let bar = objc::send(m, cls, "new", &[])?;
    objc::send_f(m, bar, "setProgress:animated:", &[0], &[as_float_reg(1.0)])?;
    objc::send(m, bar, "progress", &[])?;
    assert_eq!(float_bits(m.d(0)), 1.0);
    objc::send_f(m, bar, "setProgress:", &[], &[as_float_reg(0.25)])?;
    objc::send(m, bar, "progress", &[])?;
    assert_eq!(float_bits(m.d(0)), 0.25);
    objc::release(m, bar)
}

/// A stack view of fixed-width buttons is as wide as they are, even
/// when a weaker constraint asks for it to be narrower: in UIKit its
/// size comes from required constraints to them (Firefox's address bar
/// pins its button stacks to zero width at 750).
fn stack_keeps_fixed_widths(m: &mut dyn Machine) -> Result<()> {
    use foundation::props::as_float_reg;
    let view_cls = objc::class_named("UIView").unwrap();
    let container = objc::send(m, view_cls, "alloc", &[])?;
    let container = objc::send_f(
        m,
        container,
        "initWithFrame:",
        &[],
        &[0.0, 0.0, 402.0, 44.0],
    )?;
    let stack = objc::send(m, objc::class_named("UIStackView").unwrap(), "new", &[])?;
    objc::send(
        m,
        stack,
        "setTranslatesAutoresizingMaskIntoConstraints:",
        &[0],
    )?;
    objc::send(m, container, "addSubview:", &[stack])?;
    let activate = |m: &mut dyn Machine, c: u64| -> Result<()> {
        objc::send(m, c, "setActive:", &[1]).map(drop)
    };
    for _ in 0..2 {
        let b = objc::send(m, view_cls, "new", &[])?;
        objc::send(m, b, "setTranslatesAutoresizingMaskIntoConstraints:", &[0])?;
        let w = objc::send(m, b, "widthAnchor", &[])?;
        let c = objc::send_f(m, w, "constraintEqualToConstant:", &[], &[44.0])?;
        activate(m, c)?;
        let h = objc::send(m, b, "heightAnchor", &[])?;
        let c = objc::send_f(m, h, "constraintEqualToConstant:", &[], &[44.0])?;
        activate(m, c)?;
        objc::send(m, stack, "addArrangedSubview:", &[b])?;
        objc::release(m, b)?;
    }
    for sel in ["leadingAnchor", "topAnchor"] {
        let a = objc::send(m, stack, sel, &[])?;
        let b = objc::send(m, container, sel, &[])?;
        let c = objc::send(m, a, "constraintEqualToAnchor:", &[b])?;
        activate(m, c)?;
    }
    let w = objc::send(m, stack, "widthAnchor", &[])?;
    let zero = objc::send_f(m, w, "constraintEqualToConstant:", &[], &[0.0])?;
    activate(m, zero)?;
    objc::send_f(m, zero, "setPriority:", &[], &[as_float_reg(750.0)])?;
    objc::send(m, container, "layoutIfNeeded", &[])?;
    objc::send(m, stack, "frame", &[])?;
    assert_eq!((m.d(2), m.d(3)), (88.0, 44.0));
    objc::release(m, stack)?;
    objc::release(m, container)
}

static DESIGNATED_INITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn designated_request_init(m: &mut dyn Machine) -> Result<()> {
    DESIGNATED_INITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (obj, url, policy, t) = (m.x(0), m.x(2), m.x(3), m.d(0));
    let sup = objc::class_named("NSMutableURLRequest").unwrap();
    let v = objc::send_super(
        m,
        obj,
        sup,
        "initWithURL:cachePolicy:timeoutInterval:",
        &[url, policy],
        &[t],
    )?;
    m.set_x(0, v);
    Ok(())
}

/// NSObject's coding defaults, and NSURLRequest's convenience
/// initializers going through the designated one a subclass overrides.
/// NSRegularExpression matches and reports groups; NSString searches with
/// `NSRegularExpressionSearch`; a bad pattern gives nil and an error.
fn regular_expressions(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("NSRegularExpression").unwrap();
    let re = objc::send(
        m,
        cls,
        "regularExpressionWithPattern:options:error:",
        &[foundation::string("(\\w+)\\.org"), 1, 0],
    )?;
    assert_ne!(re, 0);
    let s = foundation::string("see WIKIPEDIA.org now");
    let r = objc::send(m, re, "firstMatchInString:options:range:", &[s, 0, 0, 21])?;
    assert_ne!(r, 0);
    objc::send(m, r, "rangeAtIndex:", &[1])?;
    assert_eq!((m.x(0), m.x(1)), (4, 9));
    assert_eq!(
        objc::send(
            m,
            re,
            "numberOfMatchesInString:options:range:",
            &[s, 0, 0, 21]
        )?,
        1
    );
    let host = foundation::string("www.wikipedia.org");
    objc::send(
        m,
        host,
        "rangeOfString:options:",
        &[foundation::string("^(www|mobile|m)\\."), 1024],
    )?;
    assert_eq!((m.x(0), m.x(1)), (0, 4));
    let err = cerise_runtime::mem::alloc(8);
    // SAFETY: just allocated.
    unsafe { cerise_runtime::mem::write::<u64>(err, 0) };
    let bad = objc::send(
        m,
        cls,
        "regularExpressionWithPattern:options:error:",
        &[foundation::string("("), 0, err],
    )?;
    assert_eq!(bad, 0);
    // SAFETY: written by the failed init.
    assert_ne!(unsafe { cerise_runtime::mem::read::<u64>(err) }, 0);
    cerise_runtime::mem::free(err);
    Ok(())
}

/// `initWithCGImage:scale:orientation:` makes an image of the same
/// pixels at the given scale.
fn image_from_cgimage(m: &mut dyn Machine) -> Result<()> {
    let bitmap = std::sync::Arc::new(cerise_runtime::graphics::Bitmap {
        width: 6,
        height: 3,
        rgba: vec![255; 6 * 3 * 4],
    });
    let src = cerise_runtime::uikit::image::new_bitmap_image(bitmap, 1.0, None);
    let cls = objc::class_named("UIImage").unwrap();
    let img = objc::send(m, cls, "alloc", &[])?;
    let img = objc::send_f(
        m,
        img,
        "initWithCGImage:scale:orientation:",
        &[src, 0],
        &[3.0],
    )?;
    assert_ne!(img, 0);
    objc::send(m, img, "size", &[])?;
    assert_eq!((m.d(0), m.d(1)), (2.0, 1.0));
    objc::release(m, img)?;
    objc::release(m, src)
}

/// A dimmed view's subviews show a grey tint until it is automatic again.
fn tint_dimming(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("UIView").unwrap();
    let (outer, inner) = (
        objc::send(m, cls, "new", &[])?,
        objc::send(m, cls, "new", &[])?,
    );
    objc::send(m, outer, "addSubview:", &[inner])?;
    let tint = |m: &mut dyn Machine| -> Result<f64> {
        let c = objc::send(m, inner, "tintColor", &[])?;
        Ok(cerise_runtime::uikit::style::color_value(c).unwrap().b)
    };
    assert!(tint(m)? > 0.9, "system blue");
    objc::send(m, outer, "setTintAdjustmentMode:", &[2])?;
    assert!((tint(m)? - 0.44).abs() < 0.01, "dimmed grey");
    // Read back, a subview's automatic mode is the one in effect.
    assert_eq!(objc::send(m, inner, "tintAdjustmentMode", &[])?, 2);
    objc::send(m, outer, "setTintAdjustmentMode:", &[0])?;
    assert!(tint(m)? > 0.9);
    assert_eq!(objc::send(m, inner, "tintAdjustmentMode", &[])?, 1);

    // A configured button's image goes grey at a fifth of its colour's
    // alpha, as Firefox's toolbar does behind a popover.
    let config_cls = objc::class_named("UIButtonConfiguration").unwrap();
    let config = objc::send(m, config_cls, "plainButtonConfiguration", &[])?;
    let color_cls = objc::class_named("UIColor").unwrap();
    let fg = objc::send_f(
        m,
        color_cls,
        "colorWithRed:green:blue:alpha:",
        &[],
        &[0.1, 0.1, 0.1, 1.0],
    )?;
    objc::send(m, config, "setBaseForegroundColor:", &[fg])?;
    let button_cls = objc::class_named("UIButton").unwrap();
    let button = objc::send(
        m,
        button_cls,
        "buttonWithConfiguration:primaryAction:",
        &[config, 0],
    )?;
    objc::send(m, outer, "addSubview:", &[button])?;
    let image_tint = |m: &mut dyn Machine| -> Result<cerise_runtime::graphics::Color> {
        let image_view = objc::send(m, button, "imageView", &[])?;
        let c = objc::send(m, image_view, "tintColor", &[])?;
        Ok(cerise_runtime::uikit::style::color_value(c).unwrap())
    };
    assert!((image_tint(m)?.a - 1.0).abs() < 0.01);
    objc::send(m, outer, "setTintAdjustmentMode:", &[2])?;
    let dimmed = image_tint(m)?;
    assert!((dimmed.a - 0.2).abs() < 0.01 && (dimmed.r - 0.1).abs() < 0.01);
    objc::send(m, outer, "setTintAdjustmentMode:", &[0])?;
    assert!((image_tint(m)?.a - 1.0).abs() < 0.01);
    objc::release(m, inner)?;
    objc::release(m, outer)
}

/// A view controller keeps its preferred content size and tells its
/// parent when it changes (Firefox's contextual hints set it).
fn preferred_content_size(m: &mut dyn Machine) -> Result<()> {
    static TOLD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let parent_cls = objc::define_class(
        "ContentSizeParent",
        objc::class_named("UIViewController"),
        false,
    );
    objc::add_method(
        parent_cls,
        "preferredContentSizeDidChangeForChildContentContainer:",
        |_| {
            TOLD.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        },
    );
    let parent = objc::send(m, parent_cls, "new", &[])?;
    let child = objc::send(
        m,
        objc::class_named("UIViewController").unwrap(),
        "new",
        &[],
    )?;
    objc::send(m, parent, "addChildViewController:", &[child])?;
    objc::send_f(m, child, "setPreferredContentSize:", &[], &[300.0, 120.0])?;
    objc::send(m, child, "preferredContentSize", &[])?;
    assert_eq!((m.d(0), m.d(1)), (300.0, 120.0));
    // The same size again changes nothing.
    objc::send_f(m, child, "setPreferredContentSize:", &[], &[300.0, 120.0])?;
    assert_eq!(TOLD.load(std::sync::atomic::Ordering::SeqCst), 1);
    objc::release(m, child)?;
    objc::release(m, parent)
}

/// A popover whose delegate keeps it one sits at its preferred size by
/// its source, with its arrow pointing at it, and a tap outside it
/// dismisses it.
fn popover(m: &mut dyn Machine) -> Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    static DISMISSED: AtomicUsize = AtomicUsize::new(0);
    let delegate_cls = objc::define_class("PopoverKeeper", objc::class_named("NSObject"), false);
    objc::add_method(
        delegate_cls,
        "adaptivePresentationStyleForPresentationController:traitCollection:",
        |m| {
            // `.none`.
            m.set_x(0, u64::MAX);
            Ok(())
        },
    );
    objc::add_method(
        delegate_cls,
        "popoverPresentationControllerDidDismissPopover:",
        |_| {
            DISMISSED.fetch_add(1, SeqCst);
            Ok(())
        },
    );
    let window = objc::send(m, objc::class_named("UIWindow").unwrap(), "alloc", &[])?;
    let window = objc::send_f(m, window, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 874.0])?;
    let vc_cls = objc::class_named("UIViewController").unwrap();
    let root = objc::send(m, vc_cls, "new", &[])?;
    let root_view = objc::send(m, root, "view", &[])?;
    objc::send(m, window, "addSubview:", &[root_view])?;
    let button = objc::send(m, objc::class_named("UIView").unwrap(), "alloc", &[])?;
    let button = objc::send_f(
        m,
        button,
        "initWithFrame:",
        &[],
        &[300.0, 780.0, 44.0, 44.0],
    )?;
    objc::send(m, root_view, "addSubview:", &[button])?;

    let hint = objc::send(m, vc_cls, "new", &[])?;
    objc::send(m, hint, "setModalPresentationStyle:", &[7])?;
    let pc = objc::send(m, hint, "popoverPresentationController", &[])?;
    assert!(objc::is_kind_of(pc, "UIPopoverPresentationController"));
    let delegate = objc::send(m, delegate_cls, "new", &[])?;
    objc::send(m, pc, "setDelegate:", &[delegate])?;
    objc::send(m, pc, "setSourceView:", &[button])?;
    // Down only.
    objc::send(m, pc, "setPermittedArrowDirections:", &[2])?;
    objc::send_f(m, hint, "setPreferredContentSize:", &[], &[300.0, 100.0])?;
    objc::send(
        m,
        root,
        "presentViewController:animated:completion:",
        &[hint, 0, 0],
    )?;
    let view = objc::send(m, hint, "view", &[])?;
    objc::send_f(
        m,
        view,
        "convertRect:toView:",
        &[0],
        &[0.0, 0.0, 300.0, 100.0],
    )?;
    // Above the button, its arrow between, kept 10pt from the right edge.
    assert_eq!(
        (m.d(0), m.d(1), m.d(2), m.d(3)),
        (92.0, 780.0 - 13.0 - 100.0, 300.0, 100.0)
    );
    assert_eq!(objc::send(m, pc, "arrowDirection", &[])?, 2);
    // What it covers is dimmed until it goes.
    assert_eq!(objc::send(m, root_view, "tintAdjustmentMode", &[])?, 2);
    // It follows a new preferred size.
    objc::send_f(m, hint, "setPreferredContentSize:", &[], &[300.0, 120.0])?;
    objc::send_f(
        m,
        view,
        "convertRect:toView:",
        &[0],
        &[0.0, 0.0, 300.0, 120.0],
    )?;
    assert_eq!(m.d(1), 780.0 - 13.0 - 120.0);
    // It follows its source when that moves (an address bar the keyboard
    // pushes up), and a source item points it as a source view does.
    objc::send(m, pc, "setSourceView:", &[0])?;
    objc::send(m, pc, "setSourceItem:", &[button])?;
    objc::send_f(m, button, "setFrame:", &[], &[300.0, 500.0, 44.0, 44.0])?;
    cerise_runtime::uikit::presentation::follow_popover_sources(m, window)?;
    objc::send_f(
        m,
        view,
        "convertRect:toView:",
        &[0],
        &[0.0, 0.0, 300.0, 120.0],
    )?;
    assert_eq!(m.d(1), 500.0 - 13.0 - 120.0);

    // A tap outside it lands on what dismisses it.
    objc::send(m, window, "setHidden:", &[0])?;
    let outside = objc::send_f(m, window, "hitTest:withEvent:", &[0], &[20.0, 300.0])?;
    assert!(objc::is_kind_of(outside, "_UIPopoverDismissingView"));
    objc::send(m, outside, "touchesEnded:withEvent:", &[0, 0])?;
    assert_eq!(objc::send(m, root, "presentedViewController", &[])?, 0);
    assert_eq!(DISMISSED.load(SeqCst), 1);
    assert_eq!(objc::send(m, root_view, "tintAdjustmentMode", &[])?, 1);
    assert_eq!(objc::send(m, view, "superview", &[])?, 0);

    // Without a delegate keeping it, it adapts to a sheet.
    let plain = objc::send(m, vc_cls, "new", &[])?;
    objc::send(m, plain, "setModalPresentationStyle:", &[7])?;
    objc::send(
        m,
        root,
        "presentViewController:animated:completion:",
        &[plain, 0, 0],
    )?;
    let plain_view = objc::send(m, plain, "view", &[])?;
    objc::send(m, plain_view, "frame", &[])?;
    assert_eq!(m.d(1), 62.0);
    objc::send(
        m,
        root,
        "dismissViewControllerAnimated:completion:",
        &[0, 0],
    )?;
    objc::send(m, root_view, "removeFromSuperview", &[])?;
    for o in [plain, delegate, hint, button, root, window] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// A view whose width only a leading-aligned stack decides fits the
/// target width it is asked for, as UIKit's stacks hug their items across
/// their axis only below the fitting priority (Firefox's contextual hints
/// size themselves this way, 350pt wide).
fn leading_stack_fitting(m: &mut dyn Machine) -> Result<()> {
    let view_cls = objc::class_named("UIView").unwrap();
    let outer = objc::send(m, view_cls, "new", &[])?;
    objc::send(
        m,
        outer,
        "setTranslatesAutoresizingMaskIntoConstraints:",
        &[0],
    )?;
    let stack = objc::send(m, objc::class_named("UIStackView").unwrap(), "new", &[])?;
    objc::send(
        m,
        stack,
        "setTranslatesAutoresizingMaskIntoConstraints:",
        &[0],
    )?;
    objc::send(m, stack, "setAxis:", &[1])?;
    objc::send(m, stack, "setAlignment:", &[1])?;
    // Where an earlier, narrower layout left it.
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "alloc", &[])?;
    let label = objc::send_f(m, label, "initWithFrame:", &[], &[0.0, 0.0, 90.0, 180.0])?;
    objc::send(m, label, "setNumberOfLines:", &[0])?;
    objc::send(
        m,
        label,
        "setText:",
        &[foundation::string(
            "Tap and hold the arrows to jump between pages.",
        )],
    )?;
    objc::send(m, stack, "addArrangedSubview:", &[label])?;
    objc::send(m, outer, "addSubview:", &[stack])?;
    let anchors = |m: &mut dyn Machine, v: objc::Id, a: &str| objc::send(m, v, a, &[]);
    let mut cs = Vec::new();
    for (a, k) in [
        ("leadingAnchor", 16.0),
        ("trailingAnchor", -38.0),
        ("topAnchor", 16.0),
        ("bottomAnchor", -5.0),
    ] {
        let x = anchors(m, stack, a)?;
        let y = anchors(m, outer, a)?;
        let c = objc::send_f(m, x, "constraintEqualToAnchor:constant:", &[y], &[k])?;
        cs.push(c);
    }
    let arr = foundation::collections::array(&cs);
    objc::send(
        m,
        objc::class_named("NSLayoutConstraint").unwrap(),
        "activateConstraints:",
        &[arr],
    )?;
    objc::send_f(m, outer, "systemLayoutSizeFittingSize:", &[], &[350.0, 0.0])?;
    assert_eq!(m.d(0), 350.0);
    assert!(m.d(1) > 21.0);
    for o in [label, stack, outer] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// `removeTarget(nil, action: nil, for:)` takes a control's `UIAction`s
/// for those events away too, as UIKit keeps them as targets; Firefox's
/// toolbar buttons swap their action this way on every update.
fn remove_target_takes_actions(m: &mut dyn Machine) -> Result<()> {
    let button = objc::send(m, objc::class_named("UIButton").unwrap(), "new", &[])?;
    let action_cls = objc::class_named("UIAction").unwrap();
    let action = objc::send(m, action_cls, "actionWithHandler:", &[0])?;
    objc::retain(action);
    let before = objc::retain_count(action);
    // .touchUpInside.
    objc::send(m, button, "addAction:forControlEvents:", &[action, 1 << 6])?;
    assert_eq!(objc::retain_count(action), before + 1);
    // Another event keeps it.
    objc::send(
        m,
        button,
        "removeTarget:action:forControlEvents:",
        &[0, 0, 1 << 0],
    )?;
    assert_eq!(objc::retain_count(action), before + 1);
    objc::send(
        m,
        button,
        "removeTarget:action:forControlEvents:",
        &[0, 0, 1 << 6],
    )?;
    assert_eq!(objc::retain_count(action), before);
    // A control releases its actions when it goes, and forgets its
    // targets: one made in its place starts with none.
    objc::send(m, button, "addAction:forControlEvents:", &[action, 1 << 6])?;
    objc::send(
        m,
        button,
        "addTarget:action:forControlEvents:",
        &[button, objc::sel("tapped"), 1 << 6],
    )?;
    objc::release(m, button)?;
    assert_eq!(objc::retain_count(action), before);
    let control = objc::send(m, objc::class_named("UIControl").unwrap(), "new", &[])?;
    let targets = objc::send(m, control, "allTargets", &[])?;
    assert_eq!(objc::send(m, targets, "count", &[])?, 0);
    objc::release(m, control)?;
    objc::release(m, action)
}

/// A child controller that has appeared gets `viewWillDisappear:` and
/// `viewDidDisappear:` when it leaves its parent; one that never appeared
/// gets neither.
fn child_disappears(m: &mut dyn Machine) -> Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    static WILL: AtomicUsize = AtomicUsize::new(0);
    static DID: AtomicUsize = AtomicUsize::new(0);
    let vc_cls = objc::class_named("UIViewController").unwrap();
    let cls = objc::define_class("DisappearingChild", Some(vc_cls), false);
    objc::add_method(cls, "viewWillDisappear:", |_| {
        WILL.fetch_add(1, SeqCst);
        Ok(())
    });
    objc::add_method(cls, "viewDidDisappear:", |_| {
        DID.fetch_add(1, SeqCst);
        Ok(())
    });
    let window = objc::send(m, objc::class_named("UIWindow").unwrap(), "alloc", &[])?;
    let window = objc::send_f(m, window, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 874.0])?;
    let root = objc::send(m, vc_cls, "new", &[])?;
    let root_view = objc::send(m, root, "view", &[])?;
    objc::send(m, window, "addSubview:", &[root_view])?;
    let parent = objc::send(m, vc_cls, "new", &[])?;
    let child = objc::send(m, cls, "new", &[])?;
    objc::send(m, parent, "addChildViewController:", &[child])?;
    // Never on screen: nothing to tell it.
    objc::send(m, child, "removeFromParentViewController", &[])?;
    assert_eq!((WILL.load(SeqCst), DID.load(SeqCst)), (0, 0));
    objc::send(m, parent, "addChildViewController:", &[child])?;
    objc::send(
        m,
        root,
        "presentViewController:animated:completion:",
        &[parent, 0, 0],
    )?;
    objc::send(m, child, "removeFromParentViewController", &[])?;
    assert_eq!((WILL.load(SeqCst), DID.load(SeqCst)), (1, 1));
    objc::send(
        m,
        root,
        "dismissViewControllerAnimated:completion:",
        &[0, 0],
    )?;
    objc::send(m, root_view, "removeFromSuperview", &[])?;
    for o in [child, parent, root, window] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// An activity keeps its type and merges user info; a responder holds one.
fn user_activity(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("NSUserActivity").unwrap();
    let a = objc::send(m, cls, "alloc", &[])?;
    let a = objc::send(
        m,
        a,
        "initWithActivityType:",
        &[foundation::string("NSUserActivityTypeBrowsingWeb")],
    )?;
    let ty = objc::send(m, a, "activityType", &[])?;
    assert_eq!(
        foundation::string_value(ty).as_deref(),
        Some("NSUserActivityTypeBrowsingWeb")
    );
    assert_eq!(objc::send(m, a, "isEligibleForHandoff", &[])? & 1, 1);
    let dict_cls = objc::class_named("NSDictionary").unwrap();
    for (k, v) in [("a", "1"), ("b", "2")] {
        let d = objc::send(
            m,
            dict_cls,
            "dictionaryWithObject:forKey:",
            &[foundation::string(v), foundation::string(k)],
        )?;
        objc::send(m, a, "addUserInfoEntriesFromDictionary:", &[d])?;
    }
    let info = objc::send(m, a, "userInfo", &[])?;
    assert_eq!(objc::send(m, info, "count", &[])?, 2);
    objc::send(m, a, "becomeCurrent", &[])?;
    objc::send(m, a, "invalidate", &[])?;
    let r = objc::send(m, objc::class_named("UIResponder").unwrap(), "new", &[])?;
    objc::send(m, r, "setUserActivity:", &[a])?;
    assert_eq!(objc::send(m, r, "userActivity", &[])?, a);
    objc::release(m, r)?;
    objc::release(m, a)
}

/// Core Spotlight: an index keeps what it is given, by identifier and
/// domain, and its completion handlers report no error.
/// `renderInContext:` draws a layer's view: Firefox makes its letter site
/// icons by rendering a label's layer into an image context.
fn layer_renders_label(m: &mut dyn Machine) -> Result<()> {
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "alloc", &[])?;
    let label = objc::send_f(m, label, "initWithFrame:", &[], &[0.0, 0.0, 60.0, 60.0])?;
    objc::send(m, label, "setText:", &[foundation::string("E")])?;
    let begin = exports::lookup("_UIGraphicsBeginImageContextWithOptions").unwrap();
    m.call(begin.address(), &[0], &[60.0, 60.0, 1.0])?;
    let ctx = call(m, "_UIGraphicsGetCurrentContext", &[])?;
    let layer = objc::send(m, label, "layer", &[])?;
    objc::send(m, layer, "renderInContext:", &[ctx])?;
    let image = call(m, "_UIGraphicsGetImageFromCurrentImageContext", &[])?;
    call(m, "_UIGraphicsEndImageContext", &[])?;
    let ops = cerise_runtime::uikit::image::image_ops(image, Rect::new(0.0, 0.0, 60.0, 60.0));
    assert!(
        ops.iter().any(|op| matches!(op, DrawOp::Text { .. })),
        "the label's letter: {ops:?}"
    );
    objc::release(m, label)
}

/// What Swift's `Locale.localizedString(forIdentifier:)` and friends send:
/// Firefox's summarizer names the page's language this way.
fn locale_display_names(m: &mut dyn Machine) -> Result<()> {
    let s = foundation::string;
    let cls = objc::class_named("NSLocale").unwrap();
    let en = objc::send(m, cls, "localeWithLocaleIdentifier:", &[s("en")])?;
    // NSLocaleIdentifier's value.
    let key = s("kCFLocaleIdentifierKey");
    let v = objc::send(m, en, "displayNameForKey:value:", &[key, s("nl_BE")])?;
    assert_eq!(
        foundation::string_value(v).as_deref(),
        Some("Dutch (Belgium)")
    );
    let v = objc::send(m, en, "localizedStringForLanguageCode:", &[s("de")])?;
    assert_eq!(foundation::string_value(v).as_deref(), Some("German"));
    let v = objc::send(m, en, "localizedStringForCountryCode:", &[s("AU")])?;
    assert_eq!(foundation::string_value(v).as_deref(), Some("Australia"));
    let v = objc::send(m, en, "localizedStringForCollatorIdentifier:", &[s("root")])?;
    assert_eq!(v, 0);
    Ok(())
}

fn spotlight_index(m: &mut dyn Machine) -> Result<()> {
    let s = foundation::string;
    let cls = |n: &str| objc::class_named(n).unwrap();
    let set = objc::send(m, cls("CSSearchableItemAttributeSet"), "alloc", &[])?;
    let set = objc::send(m, set, "initWithItemContentType:", &[s("public.text")])?;
    objc::send(m, set, "setTitle:", &[s("Hoofdpagina")])?;
    let ty = objc::send(m, set, "contentType", &[])?;
    assert_eq!(foundation::string_value(ty).as_deref(), Some("public.text"));
    let person = objc::send(m, cls("CSPerson"), "alloc", &[])?;
    let person = objc::send(
        m,
        person,
        "initWithDisplayName:handles:handleIdentifier:",
        &[
            s("Wikipedia"),
            foundation::collections::array(&[]),
            s("Wikipedia"),
        ],
    )?;
    let name = objc::send(m, person, "displayName", &[])?;
    assert_eq!(foundation::string_value(name).as_deref(), Some("Wikipedia"));

    let mut items = Vec::new();
    for (id, domain) in [("a", "pages.nl"), ("b", "pages"), ("c", "other")] {
        let item = objc::send(m, cls("CSSearchableItem"), "alloc", &[])?;
        let item = objc::send(
            m,
            item,
            "initWithUniqueIdentifier:domainIdentifier:attributeSet:",
            &[s(id), s(domain), set],
        )?;
        items.push(item);
    }
    let index = objc::send(m, cls("CSSearchableIndex"), "defaultSearchableIndex", &[])?;
    assert_eq!(
        objc::send(m, cls("CSSearchableIndex"), "defaultSearchableIndex", &[])?,
        index
    );
    assert_eq!(
        objc::send(m, cls("CSSearchableIndex"), "isIndexingAvailable", &[])? & 1,
        1
    );
    let list = foundation::collections::array(&items);
    let before: Vec<u64> = items.iter().map(|&i| objc::retain_count(i)).collect();
    objc::send(
        m,
        index,
        "indexSearchableItems:completionHandler:",
        &[list, 0],
    )?;
    for (i, &item) in items.iter().enumerate() {
        assert_eq!(
            objc::retain_count(item),
            before[i] + 1,
            "the index holds item {i}"
        );
    }
    // Deleting domain "pages" takes "pages.nl" too, and leaves "other".
    objc::send(
        m,
        index,
        "deleteSearchableItemsWithDomainIdentifiers:completionHandler:",
        &[foundation::collections::array(&[s("pages")]), 0],
    )?;
    assert_eq!(objc::retain_count(items[0]), before[0]);
    assert_eq!(objc::retain_count(items[1]), before[1]);
    assert_eq!(objc::retain_count(items[2]), before[2] + 1);
    objc::send(
        m,
        index,
        "deleteAllSearchableItemsWithCompletionHandler:",
        &[0],
    )?;
    assert_eq!(objc::retain_count(items[2]), before[2]);
    for item in items {
        objc::release(m, item)?;
    }
    objc::release(m, person)?;
    objc::release(m, set)
}

fn coder_and_request_defaults(m: &mut dyn Machine) -> Result<()> {
    let view_cls = objc::class_named("UIView").unwrap();
    let v = objc::send(m, view_cls, "new", &[])?;
    assert_eq!(objc::send(m, v, "classForCoder", &[])?, view_cls);
    assert_eq!(objc::send(m, v, "classForKeyedArchiver", &[])?, view_cls);
    objc::release(m, v)?;
    let sup = objc::class_named("NSMutableURLRequest");
    let cls = objc::define_class("PrivilegedTestRequest", sup, false);
    objc::add_method(
        cls,
        "initWithURL:cachePolicy:timeoutInterval:",
        designated_request_init,
    );
    let url_cls = objc::class_named("NSURL").unwrap();
    let url = objc::send(
        m,
        url_cls,
        "URLWithString:",
        &[foundation::string("internal://local/about/home")],
    )?;
    let r = objc::send(m, cls, "alloc", &[])?;
    let r = objc::send(m, r, "initWithURL:", &[url])?;
    let r2 = objc::send(m, cls, "requestWithURL:", &[url])?;
    assert_eq!(
        DESIGNATED_INITS.load(std::sync::atomic::Ordering::Relaxed),
        2
    );
    assert_eq!(objc::send(m, r, "URL", &[])?, url);
    assert_eq!(objc::isa(r2), cls);
    objc::release(m, r)?;

    // A file URL answers resource values from the file it names. The
    // file is made through Foundation, so its path is the app's on every
    // host.
    let fm = objc::send(
        m,
        objc::class_named("NSFileManager").unwrap(),
        "defaultManager",
        &[],
    )?;
    let dir_url = objc::send(m, fm, "temporaryDirectory", &[])?;
    let name = format!("cerise-res-{}.bin", std::process::id());
    let furl = objc::send(
        m,
        dir_url,
        "URLByAppendingPathComponent:",
        &[foundation::string(&name)],
    )?;
    let data = objc::send(
        m,
        objc::class_named("NSMutableData").unwrap(),
        "dataWithLength:",
        &[5000],
    )?;
    assert_eq!(
        objc::send(m, data, "writeToURL:atomically:", &[furl, 0])? & 0xff,
        1
    );
    let keys: Vec<u64> = [
        "NSURLIsDirectoryKey",
        "NSURLFileSizeKey",
        "NSURLTotalFileAllocatedSizeKey",
        "NSURLNameKey",
        "NSURLSomethingUnknownKey",
    ]
    .iter()
    .map(|k| foundation::string(k))
    .collect();
    let keys = foundation::collections::array(&keys);
    let values = objc::send(m, furl, "resourceValuesForKeys:error:", &[keys, 0])?;
    assert_eq!(objc::send(m, values, "count", &[])?, 4);
    let get = |m: &mut dyn Machine, k: &str| {
        objc::send(m, values, "objectForKey:", &[foundation::string(k)])
    };
    let size = get(m, "NSURLFileSizeKey")?;
    assert_eq!(objc::send(m, size, "longLongValue", &[])?, 5000);
    let alloc = get(m, "NSURLTotalFileAllocatedSizeKey")?;
    assert_eq!(objc::send(m, alloc, "longLongValue", &[])?, 8192);
    let is_dir = get(m, "NSURLIsDirectoryKey")?;
    assert_eq!(objc::send(m, is_dir, "boolValue", &[])? & 0xff, 0);
    let name_value = get(m, "NSURLNameKey")?;
    assert_eq!(
        foundation::string_value(name_value).as_deref(),
        Some(name.as_str())
    );
    let out = cerise_runtime::mem::alloc(8);
    let ok = objc::send(
        m,
        dir_url,
        "getResourceValue:forKey:error:",
        &[out, foundation::string("NSURLIsDirectoryKey"), 0],
    )?;
    assert_eq!(ok & 0xff, 1);
    // SAFETY: the out-parameter was just written.
    let v = unsafe { cerise_runtime::mem::read::<u64>(out) };
    assert_eq!(objc::send(m, v, "boolValue", &[])? & 0xff, 1);
    cerise_runtime::mem::free(out);
    objc::send(m, fm, "removeItemAtURL:error:", &[furl, 0])?;
    Ok(())
}

/// A segmented control keeps its segments and selection, and the
/// selection follows its segment as others come and go.
fn segmented_control(m: &mut dyn Machine) -> Result<()> {
    let titles: Vec<u64> = ["One", "Two", "Three"]
        .iter()
        .map(|t| foundation::string(t))
        .collect();
    let items = foundation::collections::array(&titles);
    let cls = objc::class_named("UISegmentedControl").unwrap();
    let control = objc::send(m, cls, "alloc", &[])?;
    let control = objc::send(m, control, "initWithItems:", &[items])?;
    assert_eq!(objc::send(m, control, "numberOfSegments", &[])?, 3);
    assert_eq!(
        objc::send(m, control, "selectedSegmentIndex", &[])?,
        u64::MAX
    );
    objc::send(m, control, "intrinsicContentSize", &[])?;
    let (w, h) = (m.d(0), m.d(1));
    assert_eq!(h, 32.0);
    objc::send(m, control, "frame", &[])?;
    assert_eq!((m.d(2), m.d(3)), (w, h), "it starts at its natural size");
    objc::send(m, control, "setSelectedSegmentIndex:", &[1])?;
    let zero = foundation::string("Zero");
    objc::send(
        m,
        control,
        "insertSegmentWithTitle:atIndex:animated:",
        &[zero, 0, 0],
    )?;
    assert_eq!(objc::send(m, control, "selectedSegmentIndex", &[])?, 2);
    let title = objc::send(m, control, "titleForSegmentAtIndex:", &[2])?;
    assert_eq!(foundation::string_value(title).as_deref(), Some("Two"));
    objc::send(m, control, "removeSegmentAtIndex:animated:", &[2, 0])?;
    assert_eq!(
        objc::send(m, control, "selectedSegmentIndex", &[])?,
        u64::MAX
    );
    assert_eq!(objc::send(m, control, "numberOfSegments", &[])?, 3);

    // Its background colour fills its capsule, not its square frame, as
    // on iOS 26: Firefox's library panel switcher.
    objc::send_f(m, control, "setFrame:", &[], &[0.0, 0.0, 100.0, 40.0])?;
    let red = objc::send(m, objc::class_named("UIColor").unwrap(), "redColor", &[])?;
    objc::send(m, control, "setBackgroundColor:", &[red])?;
    let begin = exports::lookup("_UIGraphicsBeginImageContextWithOptions").unwrap();
    m.call(begin.address(), &[0], &[100.0, 40.0, 1.0])?;
    objc::send_f(
        m,
        control,
        "drawViewHierarchyInRect:afterScreenUpdates:",
        &[1],
        &[0.0, 0.0, 100.0, 40.0],
    )?;
    let snap = call(m, "_UIGraphicsGetImageFromCurrentImageContext", &[])?;
    call(m, "_UIGraphicsEndImageContext", &[])?;
    let ops = cerise_runtime::uikit::image::image_ops(snap, Rect::new(0.0, 0.0, 100.0, 40.0));
    let red_ops: Vec<&DrawOp> = ops
        .iter()
        .filter(|op| match op {
            DrawOp::Fill { color, .. } | DrawOp::Path { color, .. } => {
                color.r == 1.0 && color.g == 0.0
            }
            _ => false,
        })
        .collect();
    assert_eq!(red_ops.len(), 1, "{ops:?}");
    assert!(
        matches!(red_ops[0], DrawOp::Path { stroke: None, .. }),
        "a capsule, not a square: {red_ops:?}"
    );
    objc::release(m, control)
}

/// A toolbar shows its items as views, with flexible space pushing them
/// to the ends.
fn toolbar_items(m: &mut dyn Machine) -> Result<()> {
    let item_cls = objc::class_named("UIBarButtonItem").unwrap();
    let item = |m: &mut dyn Machine, title: &str| -> Result<u64> {
        let i = objc::send(m, item_cls, "alloc", &[])?;
        let t = foundation::string(title);
        objc::send(m, i, "initWithTitle:style:target:action:", &[t, 0, 0, 0])
    };
    let a = item(m, "Edit")?;
    let b = item(m, "Done")?;
    let space = objc::send(m, item_cls, "flexibleSpaceItem", &[])?;
    let bar = objc::send(m, objc::class_named("UIToolbar").unwrap(), "alloc", &[])?;
    let bar = objc::send_f(m, bar, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 44.0])?;
    let items = foundation::collections::array(&[a, space, b]);
    objc::send(m, bar, "setItems:", &[items])?;
    let subviews = objc::send(m, bar, "subviews", &[])?;
    let views = foundation::collections::items(subviews);
    assert_eq!(views.len(), 2);
    objc::send(m, views[0], "frame", &[])?;
    let first_x = m.d(0);
    objc::send(m, views[1], "frame", &[])?;
    let last_max = m.d(0) + m.d(2);
    assert_eq!((first_x, 402.0 - last_max), (28.0, 28.0));
    for o in [bar, a, b] {
        objc::release(m, o)?;
    }
    disabled_original_item(m)
}

/// A disabled item dims a template image but keeps an always-original
/// one at full strength, as Firefox's private tab tray shows its delete
/// button in the iOS 27.2 Simulator.
fn disabled_original_item(m: &mut dyn Machine) -> Result<()> {
    let bitmap = cerise_runtime::graphics::Bitmap {
        width: 1,
        height: 1,
        rgba: vec![255, 0, 0, 255],
    };
    let img = cerise_runtime::uikit::image::new_bitmap_image(Rc::new(bitmap), 1.0, None);
    let item_cls = objc::class_named("UIBarButtonItem").unwrap();
    let mut alphas = Vec::new();
    for mode in [2, 1] {
        let image = objc::send(m, img, "imageWithRenderingMode:", &[mode])?;
        let item = objc::send(m, item_cls, "alloc", &[])?;
        let item = objc::send(
            m,
            item,
            "initWithImage:style:target:action:",
            &[image, 0, 0, 0],
        )?;
        objc::send(m, item, "setEnabled:", &[0])?;
        let bar = objc::send(m, objc::class_named("UIToolbar").unwrap(), "alloc", &[])?;
        let bar = objc::send_f(m, bar, "initWithFrame:", &[], &[0.0, 0.0, 100.0, 44.0])?;
        objc::send(
            m,
            bar,
            "setItems:",
            &[foundation::collections::array(&[item])],
        )?;
        let begin = exports::lookup("_UIGraphicsBeginImageContextWithOptions").unwrap();
        m.call(begin.address(), &[0], &[100.0, 44.0, 1.0])?;
        objc::send_f(
            m,
            bar,
            "drawViewHierarchyInRect:afterScreenUpdates:",
            &[1],
            &[0.0, 0.0, 100.0, 44.0],
        )?;
        let snap = call(m, "_UIGraphicsGetImageFromCurrentImageContext", &[])?;
        call(m, "_UIGraphicsEndImageContext", &[])?;
        let ops = cerise_runtime::uikit::image::image_ops(snap, Rect::new(0.0, 0.0, 100.0, 44.0));
        let image_alpha = ops.iter().find_map(|op| match op {
            DrawOp::Image { alpha, .. } => Some(*alpha),
            _ => None,
        });
        alphas.push(image_alpha.expect("the item's image is drawn"));
        objc::release(m, bar)?;
        objc::release(m, item)?;
    }
    assert!(alphas[0] < 0.5, "a template image is dimmed: {alphas:?}");
    assert_eq!(alphas[1], 1.0, "an original one is not");
    objc::release(m, img)
}

/// A label's natural size is rounded up to the screen's pixels, not whole
/// points: in the iOS 27.2 Simulator at 3x, a 17pt line is 20.33pt tall and
/// two 13pt lines 31.33pt (Firefox's private tab tray, and its labels'
/// frames read with lldb).
fn label_pixel_sizes(m: &mut dyn Machine) -> Result<()> {
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "new", &[])?;
    objc::send(m, label, "setText:", &[foundation::string("Settings")])?;
    let font = objc::send_f(
        m,
        objc::class_named("UIFont").unwrap(),
        "systemFontOfSize:",
        &[],
        &[17.0],
    )?;
    objc::send(m, label, "setFont:", &[font])?;
    objc::send(m, label, "intrinsicContentSize", &[])?;
    let height = m.d(1);
    assert!((height - 61.0 / 3.0).abs() < 1e-6, "{height}");
    objc::release(m, label)
}

/// A row of squares, each an icon over a wrapping caption in a stack whose
/// bottom is only kept above its square's (Firefox's MenuSquareCell, inside
/// a horizontal stack that fills equally), fits the caption: 12 + 24 + 4 +
/// 13.33 + 8 = 61.33pt in the iOS 27.2 Simulator.
fn menu_squares_fit(m: &mut dyn Machine) -> Result<()> {
    let new = |m: &mut dyn Machine, c: &str| -> Result<u64> {
        let v = objc::send(m, objc::class_named(c).unwrap(), "new", &[])?;
        objc::send(m, v, "setTranslatesAutoresizingMaskIntoConstraints:", &[0])?;
        Ok(v)
    };
    let outer = new(m, "UIView")?;
    let row = new(m, "UIStackView")?;
    objc::send(m, row, "setDistribution:", &[1])?;
    objc::send(m, outer, "addSubview:", &[row])?;
    for (a, k) in [
        ("leadingAnchor", 0.0),
        ("trailingAnchor", 0.0),
        ("topAnchor", 0.0),
        ("bottomAnchor", 0.0),
    ] {
        pin(m, row, a, outer, a, k)?;
    }
    let font = objc::send_f(
        m,
        objc::class_named("UIFont").unwrap(),
        "systemFontOfSize:",
        &[],
        &[11.0],
    )?;
    for title in ["Bookmarks", "History"] {
        let square = new(m, "UIView")?;
        let background = new(m, "UIView")?;
        let stack = new(m, "UIStackView")?;
        objc::send(m, stack, "setAxis:", &[1])?;
        objc::send_f(m, stack, "setSpacing:", &[], &[4.0])?;
        let icon = new(m, "UIImageView")?;
        let label = new(m, "UILabel")?;
        objc::send(m, label, "setNumberOfLines:", &[0])?;
        objc::send(m, label, "setFont:", &[font])?;
        objc::send(m, label, "setText:", &[foundation::string(title)])?;
        objc::send(m, stack, "addArrangedSubview:", &[icon])?;
        objc::send(m, stack, "addArrangedSubview:", &[label])?;
        objc::send(m, background, "addSubview:", &[stack])?;
        objc::send(m, square, "addSubview:", &[background])?;
        objc::send(m, row, "addArrangedSubview:", &[square])?;
        for a in [
            "leadingAnchor",
            "trailingAnchor",
            "topAnchor",
            "bottomAnchor",
        ] {
            pin(m, background, a, square, a, 0.0)?;
        }
        pin(m, stack, "topAnchor", background, "topAnchor", 12.0)?;
        pin(m, stack, "leadingAnchor", background, "leadingAnchor", 4.0)?;
        pin(
            m,
            stack,
            "trailingAnchor",
            background,
            "trailingAnchor",
            -4.0,
        )?;
        let x = objc::send(m, stack, "bottomAnchor", &[])?;
        let y = objc::send(m, background, "bottomAnchor", &[])?;
        let c = objc::send_f(
            m,
            x,
            "constraintLessThanOrEqualToAnchor:constant:",
            &[y],
            &[-8.0],
        )?;
        objc::send(m, c, "setActive:", &[1])?;
        let h = objc::send(m, icon, "heightAnchor", &[])?;
        let c = objc::send_f(m, h, "constraintEqualToConstant:", &[], &[24.0])?;
        objc::send(m, c, "setActive:", &[1])?;
    }
    objc::send_f(
        m,
        outer,
        "systemLayoutSizeFittingSize:withHorizontalFittingPriority:verticalFittingPriority:",
        &[],
        &[
            370.0,
            0.0,
            foundation::props::as_float_reg(1000.0),
            foundation::props::as_float_reg(50.0),
        ],
    )?;
    let height = m.d(1);
    assert!((height - 184.0 / 3.0).abs() < 1e-6, "{height}");
    objc::release(m, outer)
}

/// A tap finds a scaled view where it's drawn, not where its frame would
/// put it unscaled: UIKit's partial-height sheets are scaled by 386/402.
fn scaled_view_hits(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("UIView").unwrap();
    let make = |m: &mut dyn Machine| -> Result<u64> {
        let v = objc::send(m, cls, "alloc", &[])?;
        objc::send_f(m, v, "initWithFrame:", &[], &[0.0, 0.0, 400.0, 400.0])
    };
    let outer = make(m)?;
    let scaled = make(m)?;
    let inner = make(m)?;
    objc::send(m, scaled, "addSubview:", &[inner])?;
    objc::send(m, outer, "addSubview:", &[scaled])?;
    let t = cerise_runtime::mem::alloc(48);
    for (i, v) in [0.5, 0.0, 0.0, 0.5, 0.0, 50.0].iter().enumerate() {
        // SAFETY: room for a CGAffineTransform was just allocated.
        unsafe { cerise_runtime::mem::write(t + 8 * i as u64, *v) };
    }
    objc::send(m, scaled, "setTransform:", &[t])?;
    cerise_runtime::mem::free(t);
    // Drawn from (100, 150) to (300, 350).
    let hit = |m: &mut dyn Machine, x: f64, y: f64| {
        objc::send_f(m, outer, "hitTest:withEvent:", &[0], &[x, y])
    };
    assert_eq!(hit(m, 50.0, 50.0)?, outer);
    assert_eq!(hit(m, 120.0, 120.0)?, outer);
    assert_eq!(hit(m, 120.0, 160.0)?, inner);
    assert_eq!(hit(m, 290.0, 340.0)?, inner);
    assert_eq!(hit(m, 310.0, 340.0)?, outer);
    for o in [inner, scaled, outer] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// A switch is its fixed size from the start, whatever it is made with:
/// 63 × 28pt on iOS 26 and later (Firefox's settings switches in the iOS
/// 27.2 Simulator), so `UISwitch()` can be measured before layout.
fn switch_size(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("UISwitch").unwrap();
    let plain = objc::send(m, cls, "new", &[])?;
    objc::send(m, plain, "frame", &[])?;
    assert_eq!((m.d(0), m.d(1), m.d(2), m.d(3)), (0.0, 0.0, 63.0, 28.0));
    let sized = objc::send(m, cls, "alloc", &[])?;
    let sized = objc::send_f(m, sized, "initWithFrame:", &[], &[10.0, 20.0, 200.0, 5.0])?;
    objc::send(m, sized, "frame", &[])?;
    assert_eq!((m.d(0), m.d(1), m.d(2), m.d(3)), (10.0, 20.0, 63.0, 28.0));
    objc::release(m, plain)?;
    objc::release(m, sized)
}

/// A value cell configuration set on a table view cell shows its text at
/// the leading edge and its secondary text at the trailing edge, through
/// the cell's own labels (Firefox's Autoplay setting row builds itself
/// with `UIListContentConfiguration.valueCell()`). The configuration is a
/// value: changing the one set afterwards changes nothing.
fn list_content_value_cell(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("UIListContentConfiguration").unwrap();
    let config = objc::send(m, cls, "valueCellConfiguration", &[])?;
    objc::send(m, config, "setText:", &[foundation::string("Autoplay")])?;
    objc::send(
        m,
        config,
        "setSecondaryText:",
        &[foundation::string("Allow Audio and Video")],
    )?;
    let cell = objc::send(
        m,
        objc::class_named("UITableViewCell").unwrap(),
        "alloc",
        &[],
    )?;
    let cell = objc::send_f(m, cell, "initWithFrame:", &[], &[0.0, 0.0, 370.0, 52.0])?;
    objc::send(m, cell, "setContentConfiguration:", &[config])?;
    objc::send(m, config, "setText:", &[foundation::string("Changed")])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    let text = objc::send(m, cell, "textLabel", &[])?;
    let detail = objc::send(m, cell, "detailTextLabel", &[])?;
    assert_ne!(detail, 0, "a value cell has a detail label");
    let string = |m: &mut dyn Machine, l: u64| -> Result<Option<String>> {
        let t = objc::send(m, l, "text", &[])?;
        Ok(foundation::string_value(t))
    };
    assert_eq!(string(m, text)?.as_deref(), Some("Autoplay"));
    assert_eq!(string(m, detail)?.as_deref(), Some("Allow Audio and Video"));
    objc::send(m, text, "frame", &[])?;
    let text_right = m.d(0) + m.d(2);
    objc::send(m, detail, "frame", &[])?;
    let (detail_x, detail_right) = (m.d(0), m.d(0) + m.d(2));
    assert!(detail_x > text_right, "{detail_x} after {text_right}");
    assert!(detail_right > 330.0, "at the trailing edge: {detail_right}");
    // The cell keeps a configuration of its own, of the same kind.
    let kept = objc::send(m, cell, "contentConfiguration", &[])?;
    assert!(objc::is_kind_of(kept, "UIListContentConfiguration"));
    assert_ne!(kept, config);
    objc::release(m, cell)
}

static SWIFT_DATA_BYTES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A 2 × 3 PNG.
const TINY_PNG: [u8; 74] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 3, 8, 6, 0,
    0, 0, 185, 234, 222, 129, 0, 0, 0, 17, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 240, 31,
    132, 25, 48, 24, 0, 161, 121, 11, 245, 77, 196, 154, 7, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66,
    96, 130,
];

/// `UIImage(data:)` decodes Swift's `Data`, which reaches Objective-C as
/// the overlay's own NSData subclass answering `length` and `bytes` (as
/// Firefox's search engine icons do, from Rust).
fn image_from_swift_data(m: &mut dyn Machine) -> Result<()> {
    let buf = cerise_runtime::mem::alloc(TINY_PNG.len());
    for (i, b) in TINY_PNG.iter().enumerate() {
        // SAFETY: `buf` has room for the PNG.
        unsafe { cerise_runtime::mem::write::<u8>(buf + i as u64, *b) };
    }
    SWIFT_DATA_BYTES.store(buf, std::sync::atomic::Ordering::Relaxed);
    let cls = objc::define_class("SwiftLikeData", objc::class_named("NSData"), false);
    objc::add_method(cls, "length", |m| {
        m.set_x(0, TINY_PNG.len() as u64);
        Ok(())
    });
    objc::add_method(cls, "bytes", |m| {
        m.set_x(
            0,
            SWIFT_DATA_BYTES.load(std::sync::atomic::Ordering::Relaxed),
        );
        Ok(())
    });
    let data = objc::send(m, cls, "new", &[])?;
    let image = objc::send(
        m,
        objc::class_named("UIImage").unwrap(),
        "imageWithData:",
        &[data],
    )?;
    assert_ne!(image, 0, "the PNG decodes");
    objc::send(m, image, "size", &[])?;
    assert_eq!((m.d(0), m.d(1)), (2.0, 3.0));
    objc::release(m, data)?;
    cerise_runtime::mem::free(buf);
    Ok(())
}

/// A subtitle cell with a 17pt title and a 12pt subtitle is 56pt tall,
/// the title 9pt from its top and the subtitle 2pt under it, as Firefox's
/// settings rows are in the iOS 27.2 Simulator; without a subtitle it
/// keeps the default height.
fn subtitle_cell_height(m: &mut dyn Machine) -> Result<()> {
    let cell = objc::send(
        m,
        objc::class_named("UITableViewCell").unwrap(),
        "alloc",
        &[],
    )?;
    let cell = objc::send(m, cell, "initWithStyle:reuseIdentifier:", &[3, 0])?;
    objc::send_f(m, cell, "setFrame:", &[], &[0.0, 0.0, 370.0, 44.0])?;
    let font = |m: &mut dyn Machine, size: f64| {
        objc::send_f(
            m,
            objc::class_named("UIFont").unwrap(),
            "systemFontOfSize:",
            &[],
            &[size],
        )
    };
    let text = objc::send(m, cell, "textLabel", &[])?;
    objc::send(
        m,
        text,
        "setText:",
        &[foundation::string("Show Link Previews")],
    )?;
    let f17 = font(m, 17.0)?;
    objc::send(m, text, "setFont:", &[f17])?;
    let detail = objc::send(m, cell, "detailTextLabel", &[])?;
    let f12 = font(m, 12.0)?;
    objc::send(m, detail, "setFont:", &[f12])?;
    let fit = |m: &mut dyn Machine| -> Result<f64> {
        objc::send_f(m, cell, "sizeThatFits:", &[], &[370.0, 0.0])?;
        Ok(m.d(1))
    };
    let plain = fit(m)?;
    assert!(plain < 56.0, "{plain}");
    objc::send(
        m,
        detail,
        "setText:",
        &[foundation::string("When long-pressing links")],
    )?;
    let with_subtitle = fit(m)?;
    assert!((with_subtitle - 56.0).abs() < 1e-6, "{with_subtitle}");
    objc::send_f(m, cell, "setFrame:", &[], &[0.0, 0.0, 370.0, 56.0])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    objc::send(m, text, "frame", &[])?;
    let (ty, th) = (m.d(1), m.d(3));
    objc::send(m, detail, "frame", &[])?;
    let dy = m.d(1);
    assert!((ty - 9.0).abs() < 1e-6, "title at {ty}");
    assert!((dy - (ty + th + 2.0)).abs() < 1e-6, "subtitle at {dy}");
    objc::release(m, cell)
}

static EDIT_CELL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// An editing table's row shows its editing accessory view, not its
/// normal one, and a reorder control when the row can move. The switch
/// sits 8pt before the 56pt control, as Firefox's search engine rows do
/// in the iOS 27.2 Simulator. A cell's content view has 15pt side margins.
fn editing_cell_accessories(m: &mut dyn Machine) -> Result<()> {
    let cell = objc::send(
        m,
        objc::class_named("UITableViewCell").unwrap(),
        "alloc",
        &[],
    )?;
    let cell = objc::send(m, cell, "initWithStyle:reuseIdentifier:", &[0, 0])?;
    let content = objc::send(m, cell, "contentView", &[])?;
    objc::send(m, content, "layoutMargins", &[])?;
    assert_eq!((m.d(1), m.d(3)), (15.0, 15.0));
    let switch = objc::send(m, objc::class_named("UISwitch").unwrap(), "new", &[])?;
    let normal = objc::send(m, objc::class_named("UIView").unwrap(), "new", &[])?;
    objc::send_f(m, normal, "setFrame:", &[], &[0.0, 0.0, 20.0, 20.0])?;
    objc::send(m, cell, "setAccessoryView:", &[normal])?;
    objc::send(m, cell, "setEditingAccessoryView:", &[switch])?;
    objc::send(m, cell, "setShowsReorderControl:", &[1])?;
    EDIT_CELL.store(cell, std::sync::atomic::Ordering::Relaxed);
    let ds_cls = objc::define_class("EditCellTestSource", objc::class_named("NSObject"), false);
    objc::add_method(ds_cls, "tableView:numberOfRowsInSection:", |m| {
        m.set_x(0, 1);
        Ok(())
    });
    objc::add_method(ds_cls, "tableView:cellForRowAtIndexPath:", |m| {
        m.set_x(0, EDIT_CELL.load(std::sync::atomic::Ordering::Relaxed));
        Ok(())
    });
    let ds = objc::send(m, ds_cls, "new", &[])?;
    let table = objc::send(m, objc::class_named("UITableView").unwrap(), "alloc", &[])?;
    let table = objc::send_f(
        m,
        table,
        "initWithFrame:style:",
        &[0],
        &[0.0, 0.0, 370.0, 400.0],
    )?;
    objc::send(m, table, "setDataSource:", &[ds])?;
    objc::send(m, table, "layoutIfNeeded", &[])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    // Not editing: the normal accessory, 20pt from the end.
    let superview = |m: &mut dyn Machine, v: u64| objc::send(m, v, "superview", &[]);
    assert_eq!(superview(m, normal)?, cell);
    assert_eq!(superview(m, switch)?, 0);
    objc::send(m, normal, "frame", &[])?;
    assert_eq!(m.d(0), 370.0 - 20.0 - 20.0);
    // Editing, without a way to move rows: the switch, 20pt from the end.
    objc::send(m, table, "setEditing:", &[1])?;
    objc::send(m, table, "layoutIfNeeded", &[])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    assert_eq!(objc::send(m, cell, "isEditing", &[])? & 0xff, 1);
    assert_eq!(superview(m, normal)?, 0);
    assert_eq!(superview(m, switch)?, cell);
    objc::send(m, switch, "frame", &[])?;
    assert_eq!(m.d(0), 370.0 - 20.0 - 63.0);
    // A data source that moves rows: the reorder control takes 56pt.
    objc::add_method(ds_cls, "tableView:moveRowAtIndexPath:toIndexPath:", |_| {
        Ok(())
    });
    objc::send(m, table, "reloadData", &[])?;
    objc::send(m, table, "layoutIfNeeded", &[])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    objc::send(m, switch, "frame", &[])?;
    assert_eq!(m.d(0), 370.0 - 56.0 - 8.0 - 63.0);
    objc::send(m, content, "frame", &[])?;
    assert!(
        m.d(2) <= 370.0 - 56.0 - 8.0 - 63.0,
        "content width {}",
        m.d(2)
    );
    objc::send(m, table, "setDataSource:", &[0])?;
    for o in [table, ds, switch, normal, cell] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// PDFKit draws a page into a Core Graphics context: its box, its fills
/// in the page's space through the context's transform, and an even-odd
/// fill as the path clipped to itself by that rule (Firefox draws its
/// DuckDuckGo and Perplexity engine icons, which are PDFs, this way).
fn pdf_page_draws(m: &mut dyn Machine) -> Result<()> {
    let content = "1 0 0 rg 0 0 16 16 re f 0 0 1 rg 0 0 m 8 0 l 8 8 l h 2 2 m 4 2 l 4 4 l h f*";
    let pdf = format!(
        "%PDF-1.4\n1 0 obj <</Type/Catalog/Pages 2 0 R>> endobj\n\
         2 0 obj <</Type/Pages/Kids[3 0 R]/Count 1/MediaBox[0 0 16 16]>> endobj\n\
         3 0 obj <</Type/Page/Parent 2 0 R/Contents 4 0 R>> endobj\n\
         4 0 obj <</Length {}>>\nstream\n{content}\nendstream endobj\n%%EOF\n",
        content.len()
    );
    let data = foundation::data::data(pdf.as_bytes());
    let cls = objc::class_named("PDFDocument").unwrap();
    let doc = objc::send(m, cls, "alloc", &[])?;
    let doc = objc::send(m, doc, "initWithData:", &[data])?;
    assert_ne!(doc, 0);
    assert_eq!(objc::send(m, doc, "pageCount", &[])?, 1);
    let page = objc::send(m, doc, "pageAtIndex:", &[0])?;
    assert_ne!(page, 0);
    assert_eq!(objc::send(m, doc, "pageAtIndex:", &[0])?, page);
    assert_eq!(objc::send(m, doc, "pageAtIndex:", &[1])?, 0);
    objc::send(m, page, "boundsForBox:", &[0])?;
    assert_eq!((m.d(0), m.d(1), m.d(2), m.d(3)), (0.0, 0.0, 16.0, 16.0));
    // Drawn into a recording context, as UIGraphicsImageRenderer gives.
    let size = cerise_runtime::graphics::Size {
        width: 32.0,
        height: 32.0,
    };
    let ctx = cerise_runtime::coregraphics::context::new_recording(size, 1.0);
    objc::send(m, page, "drawWithBox:toContext:", &[0, ctx])?;
    let ops = cerise_runtime::coregraphics::context::recorded_ops(ctx);
    use cerise_runtime::graphics::DrawOp;
    let fills: Vec<_> = ops
        .iter()
        .filter_map(|op| match op {
            DrawOp::Path {
                color,
                stroke: None,
                ..
            } => Some((color.r, color.b)),
            _ => None,
        })
        .collect();
    assert_eq!(fills, [(1.0, 0.0), (0.0, 1.0)]);
    let even_odd = ops
        .iter()
        .filter(|op| matches!(op, DrawOp::PushClip { even_odd: true, .. }))
        .count();
    assert_eq!(even_odd, 1);
    // The page is clipped to its box, and every clip is closed.
    let opens = ops
        .iter()
        .filter(|op| matches!(op, DrawOp::PushClip { .. }))
        .count();
    let closes = ops
        .iter()
        .filter(|op| matches!(op, DrawOp::PopClip))
        .count();
    assert_eq!((opens, closes), (2, 2));
    objc::release(m, doc)
}

/// A text field shows its right view while editing when its mode says so,
/// at its trailing edge and centred, and its text stops short of it
/// (Firefox shows its Google Lens button this way in the focused address
/// bar).
fn text_field_side_views(m: &mut dyn Machine) -> Result<()> {
    let field = objc::send(m, objc::class_named("UITextField").unwrap(), "alloc", &[])?;
    let field = objc::send_f(m, field, "initWithFrame:", &[], &[0.0, 0.0, 300.0, 44.0])?;
    let lens = objc::send(m, objc::class_named("UIView").unwrap(), "alloc", &[])?;
    let lens = objc::send_f(m, lens, "initWithFrame:", &[], &[0.0, 0.0, 30.0, 30.0])?;
    objc::send(m, field, "setRightView:", &[lens])?;
    // UITextFieldViewModeWhileEditing.
    objc::send(m, field, "setRightViewMode:", &[1])?;
    objc::send(m, field, "layoutIfNeeded", &[])?;
    assert_eq!(objc::send(m, lens, "superview", &[])?, 0, "not editing");
    objc::send(m, field, "becomeFirstResponder", &[])?;
    assert_eq!(objc::send(m, lens, "superview", &[])?, field, "editing");
    objc::send(m, lens, "frame", &[])?;
    assert_eq!((m.d(0), m.d(1), m.d(2), m.d(3)), (270.0, 7.0, 30.0, 30.0));
    objc::send_f(
        m,
        field,
        "textRectForBounds:",
        &[],
        &[0.0, 0.0, 300.0, 44.0],
    )?;
    assert_eq!(m.d(2), 270.0);
    objc::send(m, field, "resignFirstResponder", &[])?;
    assert_eq!(objc::send(m, lens, "superview", &[])?, 0, "done editing");
    objc::send_f(
        m,
        field,
        "textRectForBounds:",
        &[],
        &[0.0, 0.0, 300.0, 44.0],
    )?;
    assert_eq!(m.d(2), 300.0);
    objc::release(m, lens)?;
    objc::release(m, field)
}

/// A text field's text reads as empty, not nil, before it's set, and its
/// intrinsic size is its placeholder's until it has text.
fn text_field_sizes(m: &mut dyn Machine) -> Result<()> {
    let field = objc::send(m, objc::class_named("UITextField").unwrap(), "new", &[])?;
    let text = objc::send(m, field, "text", &[])?;
    assert_eq!(foundation::string_value(text).as_deref(), Some(""));
    let width = |m: &mut dyn Machine| -> Result<(f64, f64)> {
        objc::send(m, field, "intrinsicContentSize", &[])?;
        Ok((m.d(0), m.d(1)))
    };
    let (empty, line) = width(m)?;
    assert_eq!(empty, 0.0);
    assert!(line > 10.0, "a line of text is taller than {line}");
    let placeholder = foundation::string("Search or enter address");
    objc::send(m, field, "setPlaceholder:", &[placeholder])?;
    let (with_placeholder, _) = width(m)?;
    assert!(with_placeholder > 100.0, "{with_placeholder}");
    // An attributed placeholder is also the plain one.
    let attributed = objc::send(
        m,
        objc::class_named("NSAttributedString").unwrap(),
        "alloc",
        &[],
    )?;
    let attributed = objc::send(m, attributed, "initWithString:", &[placeholder])?;
    objc::send(m, field, "setAttributedPlaceholder:", &[attributed])?;
    let plain = objc::send(m, field, "placeholder", &[])?;
    assert_eq!(
        foundation::string_value(plain).as_deref(),
        Some("Search or enter address")
    );
    objc::release(m, attributed)?;
    objc::send(m, field, "setText:", &[foundation::string("Hi")])?;
    let (with_text, _) = width(m)?;
    assert!(
        with_text > 0.0 && with_text < with_placeholder,
        "{with_text}"
    );
    objc::send(m, field, "setBorderStyle:", &[3])?;
    let (rounded, rounded_height) = width(m)?;
    assert_eq!((rounded, rounded_height), (with_text + 14.0, line + 13.0));
    objc::release(m, field)?;
    custom_action(m)
}

/// An accessibility custom action keeps its name, target and selector.
fn custom_action(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("UIAccessibilityCustomAction").unwrap();
    let action = objc::send(m, cls, "alloc", &[])?;
    let name = foundation::string("Close Tab");
    let sel = objc::sel("closeTab:");
    let action = objc::send(
        m,
        action,
        "initWithName:target:selector:",
        &[name, cls, sel],
    )?;
    let got = objc::send(m, action, "name", &[])?;
    assert_eq!(foundation::string_value(got).as_deref(), Some("Close Tab"));
    assert_eq!(objc::send(m, action, "target", &[])?, cls);
    assert_eq!(objc::send(m, action, "selector", &[])?, sel);
    objc::release(m, action)
}

/// A pattern colour keeps its image and, as a single colour, is the
/// image's average.
fn pattern_color(m: &mut dyn Machine) -> Result<()> {
    let bitmap = cerise_runtime::graphics::Bitmap {
        width: 1,
        height: 2,
        rgba: vec![255, 0, 0, 255, 0, 0, 0, 0],
    };
    let img = cerise_runtime::uikit::image::new_bitmap_image(Rc::new(bitmap), 1.0, None);
    let cls = objc::class_named("UIColor").unwrap();
    let c = objc::send(m, cls, "colorWithPatternImage:", &[img])?;
    let v = cerise_runtime::uikit::style::color_value(c).unwrap();
    assert_eq!((v.r, v.g, v.b, v.a), (1.0, 0.0, 0.0, 0.5));

    // As a layer's border, it shows the image through the border's band
    // (Firefox draws its selected tab's gradient border this way).
    let view = objc::send(m, objc::class_named("UIView").unwrap(), "alloc", &[])?;
    let view = objc::send_f(m, view, "initWithFrame:", &[], &[0.0, 0.0, 10.0, 10.0])?;
    let layer = objc::send(m, view, "layer", &[])?;
    let cg = objc::send(m, c, "CGColor", &[])?;
    objc::send(m, layer, "setBorderColor:", &[cg])?;
    objc::send_f(m, layer, "setBorderWidth:", &[], &[2.0])?;
    let begin = exports::lookup("_UIGraphicsBeginImageContextWithOptions").unwrap();
    m.call(begin.address(), &[0], &[10.0, 10.0, 1.0])?;
    objc::send_f(
        m,
        view,
        "drawViewHierarchyInRect:afterScreenUpdates:",
        &[1],
        &[0.0, 0.0, 10.0, 10.0],
    )?;
    let snap = call(m, "_UIGraphicsGetImageFromCurrentImageContext", &[])?;
    call(m, "_UIGraphicsEndImageContext", &[])?;
    let ops = cerise_runtime::uikit::image::image_ops(snap, Rect::new(0.0, 0.0, 10.0, 10.0));
    let clip = ops
        .iter()
        .position(|op| matches!(op, DrawOp::PushClip { even_odd: true, .. }))
        .expect("the border's band clips");
    // Core Animation draws a pattern CGColor with Core Graphics' y axis,
    // so each tile shows the image's pixels upside down: the image's last
    // row, transparent, comes first. The pixels are flipped rather than
    // the tile, which a transform would draw at its unflipped place first
    // and lose where that falls outside the screen.
    match &ops[clip + 1] {
        DrawOp::Image { bitmap, .. } => assert_eq!(
            bitmap.rgba,
            vec![0, 0, 0, 0, 255, 0, 0, 255],
            "the pattern is drawn inside it, flipped: {ops:?}"
        ),
        _ => panic!("the pattern is drawn inside it: {ops:?}"),
    }
    assert!(
        !ops.iter().any(|op| matches!(
            op,
            DrawOp::Path {
                stroke: Some(_),
                ..
            }
        )),
        "no flat border: {ops:?}"
    );

    // A shape layer's stroke in it shows the image along the path, even
    // where the stroke reaches outside the layer.
    objc::send_f(m, layer, "setBorderWidth:", &[], &[0.0])?;
    let shape = objc::send(m, objc::class_named("CAShapeLayer").unwrap(), "new", &[])?;
    objc::send_f(m, shape, "setFrame:", &[], &[0.0, 0.0, 10.0, 10.0])?;
    let path = call(m, "_CGPathCreateWithRect", &[0])?;
    objc::send(m, shape, "setPath:", &[path])?;
    objc::send(m, shape, "setFillColor:", &[0])?;
    objc::send(m, shape, "setStrokeColor:", &[cg])?;
    objc::send_f(m, shape, "setLineWidth:", &[], &[2.0])?;
    objc::send(m, layer, "addSublayer:", &[shape])?;
    m.call(begin.address(), &[0], &[10.0, 10.0, 1.0])?;
    objc::send_f(
        m,
        view,
        "drawViewHierarchyInRect:afterScreenUpdates:",
        &[1],
        &[0.0, 0.0, 10.0, 10.0],
    )?;
    let snap = call(m, "_UIGraphicsGetImageFromCurrentImageContext", &[])?;
    call(m, "_UIGraphicsEndImageContext", &[])?;
    let ops = cerise_runtime::uikit::image::image_ops(snap, Rect::new(0.0, 0.0, 10.0, 10.0));
    let clip = ops
        .iter()
        .position(|op| {
            matches!(
                op,
                DrawOp::PushClip {
                    even_odd: false,
                    ..
                }
            )
        })
        .expect("the stroke's area clips: {ops:?}");
    // The stroke reaches a point past each edge, so tiles start one row
    // up, in step with the layer's origin (the snapshot keeps those that
    // reach into its 10x10 points).
    let tiles: Vec<(Rect, Option<Rect>)> = ops[clip + 1..]
        .iter()
        .take_while(|op| !matches!(op, DrawOp::PopClip))
        .filter_map(|op| match op {
            DrawOp::Image { rect, clip, .. } => Some((*rect, *clip)),
            _ => None,
        })
        .collect();
    assert!(
        tiles.iter().any(|(r, _)| r.x == 0.0 && r.y == -2.0),
        "{tiles:?}"
    );
    assert!(
        tiles.iter().any(|(r, _)| r.x == 0.0 && r.y == 0.0),
        "{tiles:?}"
    );
    // Every tile is clipped to the same area of the screen: the stroke's.
    // A flipping transform would have put each tile's clip in its own
    // space, losing the stroke where a tile falls outside the screen.
    assert!(
        tiles.windows(2).all(|w| w[0].1 == w[1].1),
        "the tiles share the stroke's clip: {tiles:?}"
    );
    call(m, "_CGPathRelease", &[path])?;
    objc::release(m, shape)?;
    objc::release(m, view)?;
    objc::release(m, img)
}

/// A layer added to a view's layer draws in the order it was added among
/// the view's subviews, as on iOS where both share one `sublayers` list:
/// Firefox adds its selected tab's border after the tab's subviews, and it
/// shows over their edge.
fn sublayer_order(m: &mut dyn Machine) -> Result<()> {
    use cerise_runtime::quartzcore::layer::{layered, Layered};
    let cls = objc::class_named("UIView").unwrap();
    let view = objc::send(m, cls, "new", &[])?;
    let first = objc::send(m, cls, "new", &[])?;
    let second = objc::send(m, cls, "new", &[])?;
    let layer = objc::send(m, view, "layer", &[])?;
    let new_layer =
        |m: &mut dyn Machine| objc::send(m, objc::class_named("CALayer").unwrap(), "new", &[]);
    let (top, bottom, between, under) =
        (new_layer(m)?, new_layer(m)?, new_layer(m)?, new_layer(m)?);
    objc::send(m, view, "addSubview:", &[first])?;
    objc::send(m, layer, "addSublayer:", &[top])?;
    objc::send(m, layer, "insertSublayer:atIndex:", &[bottom, 0])?;
    objc::send(m, view, "addSubview:", &[second])?;
    let second_layer = objc::send(m, second, "layer", &[])?;
    objc::send(m, layer, "insertSublayer:below:", &[between, second_layer])?;
    objc::send(m, layer, "insertSublayer:below:", &[under, top])?;
    assert_eq!(
        layered(layer),
        vec![
            Layered::Layer(bottom),
            Layered::View(first),
            Layered::Layer(under),
            Layered::Layer(top),
            Layered::Layer(between),
            Layered::View(second),
        ]
    );
    for o in [top, bottom, between, under, first, second, view] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// A subview that outlives its superview (a touch still holds it) has no
/// superview afterwards, as on iOS, instead of pointing at freed memory.
fn orphaned_subview(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("UIView").unwrap();
    let parent = objc::send(m, cls, "new", &[])?;
    let child = objc::send(m, cls, "new", &[])?;
    objc::send(m, parent, "addSubview:", &[child])?;
    assert_eq!(objc::send(m, child, "superview", &[])?, parent);
    objc::release(m, parent)?;
    assert_eq!(objc::send(m, child, "superview", &[])?, 0);
    objc::release(m, child)
}

static CLOSING_VIEW: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static CLOSING_TAP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static FREED_WHILE_DELIVERING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// A tap whose action removes the view its recognizer is on (as Firefox's
/// menu rows close the menu) doesn't free that view while the touch is
/// still being delivered: the views and recognizers on the way are held
/// until it is done, so delivery never walks into freed memory.
fn tap_closes_its_view(m: &mut dyn Machine) -> Result<()> {
    use std::sync::atomic::Ordering::SeqCst;
    let view_cls = objc::class_named("UIView");
    let row_cls = objc::define_class("ClosingRow", view_cls, false);
    objc::add_method(row_cls, "dealloc", |m| {
        // The tap is still ending (its state not yet reset) if the row goes
        // in the middle of delivery.
        let this = m.x(0);
        let state = objc::send(m, CLOSING_TAP.load(SeqCst), "state", &[])?;
        FREED_WHILE_DELIVERING.fetch_or(state != 0, SeqCst);
        objc::send_super(
            m,
            this,
            objc::class_named("UIView").unwrap(),
            "dealloc",
            &[],
            &[],
        )
        .map(drop)
    });
    let view_cls = view_cls.unwrap();
    let (root, row, label) = (
        objc::send(m, view_cls, "new", &[])?,
        objc::send(m, row_cls, "new", &[])?,
        objc::send(m, view_cls, "new", &[])?,
    );
    objc::send(m, root, "addSubview:", &[row])?;
    objc::send(m, row, "addSubview:", &[label])?;
    objc::release(m, row)?;
    CLOSING_VIEW.store(row, SeqCst);
    let target_cls = objc::define_class("RowCloser", objc::class_named("NSObject"), false);
    objc::add_method(target_cls, "close:", |m| {
        let row = CLOSING_VIEW.load(SeqCst);
        objc::send(m, row, "removeFromSuperview", &[]).map(drop)
    });
    let target = objc::send(m, target_cls, "new", &[])?;
    let tap = objc::send(
        m,
        objc::class_named("UITapGestureRecognizer").unwrap(),
        "alloc",
        &[],
    )?;
    let tap = objc::send(
        m,
        tap,
        "initWithTarget:action:",
        &[target, objc::sel("close:")],
    )?;
    objc::send(m, row, "addGestureRecognizer:", &[tap])?;
    CLOSING_TAP.store(tap, SeqCst);
    objc::release(m, tap)?;
    let touch = objc::send(m, objc::class_named("UITouch").unwrap(), "new", &[])?;
    cerise_runtime::uikit::touch::recognize_taps(m, touch, label)?;
    assert!(!FREED_WHILE_DELIVERING.load(SeqCst));
    assert_eq!(objc::send(m, label, "superview", &[])?, 0);
    for o in [touch, target, label, root] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// A scroll view resting at the top moves with its adjusted inset when
/// it lays out; one the app has scrolled stays where it is.
fn scroll_inset_offset(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("UIScrollView").unwrap();
    let sv = objc::send(m, cls, "alloc", &[])?;
    let sv = objc::send_f(m, sv, "initWithFrame:", &[], &[0.0, 0.0, 100.0, 100.0])?;
    let relayout = |m: &mut dyn Machine, top: f64| -> Result<f64> {
        objc::send_f(m, sv, "setContentInset:", &[], &[top, 0.0, 0.0, 0.0])?;
        objc::send(m, sv, "setNeedsLayout", &[])?;
        objc::send(m, sv, "layoutIfNeeded", &[])?;
        objc::send(m, sv, "contentOffset", &[])?;
        Ok(m.d(1))
    };
    assert_eq!(relayout(m, 10.0)?, -10.0);
    assert_eq!(relayout(m, 30.0)?, -30.0);
    objc::send_f(m, sv, "setContentOffset:", &[], &[0.0, 50.0])?;
    assert_eq!(relayout(m, 40.0)?, 50.0);
    objc::release(m, sv)
}

/// A view hierarchy drawn into an image context shows the view and its
/// subviews where they are.
fn snapshot(m: &mut dyn Machine) -> Result<()> {
    let color = objc::class_named("UIColor").unwrap();
    let make = |m: &mut dyn Machine, frame: [f64; 4], sel: &str| -> Result<u64> {
        let v = objc::send(m, objc::class_named("UIView").unwrap(), "alloc", &[])?;
        let v = objc::send_f(m, v, "initWithFrame:", &[], &frame)?;
        let c = objc::send(m, color, sel, &[])?;
        objc::send(m, v, "setBackgroundColor:", &[c])?;
        Ok(v)
    };
    let outer = make(m, [40.0, 40.0, 10.0, 10.0], "redColor")?;
    let inner = make(m, [5.0, 5.0, 5.0, 5.0], "blueColor")?;
    objc::send(m, outer, "addSubview:", &[inner])?;
    let begin = exports::lookup("_UIGraphicsBeginImageContextWithOptions").unwrap();
    m.call(begin.address(), &[0], &[10.0, 10.0, 1.0])?;
    objc::send_f(
        m,
        outer,
        "drawViewHierarchyInRect:afterScreenUpdates:",
        &[1],
        &[0.0, 0.0, 10.0, 10.0],
    )?;
    assert_eq!(m.x(0) & 0xff, 1);
    let img = call(m, "_UIGraphicsGetImageFromCurrentImageContext", &[])?;
    call(m, "_UIGraphicsEndImageContext", &[])?;
    // The image holds what was drawn: the red view, then the blue one
    // inside it.
    let ops = cerise_runtime::uikit::image::image_ops(img, Rect::new(0.0, 0.0, 10.0, 10.0));
    let fills: Vec<(Rect, [f64; 3])> = ops
        .iter()
        .filter_map(|op| match op {
            DrawOp::Fill { rect, color, .. } => Some((*rect, [color.r, color.g, color.b])),
            _ => None,
        })
        .collect();
    assert_eq!(
        fills,
        vec![
            (Rect::new(0.0, 0.0, 10.0, 10.0), [1.0, 0.0, 0.0]),
            (Rect::new(5.0, 5.0, 5.0, 5.0), [0.0, 0.0, 1.0]),
        ]
    );
    let snap = objc::send(m, outer, "snapshotViewAfterScreenUpdates:", &[0])?;
    objc::send(m, snap, "frame", &[])?;
    assert_eq!((m.d(2), m.d(3)), (10.0, 10.0));
    objc::release(m, inner)?;
    objc::release(m, outer)
}

thread_local! {
    static NESTED_HEIGHT: std::cell::Cell<f64> = const { std::cell::Cell::new(-1.0) };
}

/// Adds a constrained subview during its own layoutSubviews, as a
/// collection view's cell does, then lays out again and records the
/// subview's height.
fn nested_layout_subviews(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if NESTED_HEIGHT.with(|h| h.replace(0.0)) >= 0.0 {
        return Ok(());
    }
    let view_cls = objc::class_named("UIView").unwrap();
    let holder = objc::send(m, view_cls, "alloc", &[])?;
    let holder = objc::send_f(m, holder, "initWithFrame:", &[], &[0.0, 0.0, 100.0, 100.0])?;
    objc::send(m, obj, "addSubview:", &[holder])?;
    let inner = objc::send(m, view_cls, "new", &[])?;
    objc::send(
        m,
        inner,
        "setTranslatesAutoresizingMaskIntoConstraints:",
        &[0],
    )?;
    objc::send(m, holder, "addSubview:", &[inner])?;
    for anchor in ["topAnchor", "leadingAnchor"] {
        let a = objc::send(m, inner, anchor, &[])?;
        let b = objc::send(m, holder, anchor, &[])?;
        let c = objc::send(m, a, "constraintEqualToAnchor:", &[b])?;
        objc::send(m, c, "setActive:", &[1])?;
    }
    for anchor in ["widthAnchor", "heightAnchor"] {
        let a = objc::send(m, inner, anchor, &[])?;
        let c = objc::send_f(m, a, "constraintEqualToConstant:", &[], &[24.0])?;
        objc::send(m, c, "setActive:", &[1])?;
    }
    objc::send(m, holder, "layoutIfNeeded", &[])?;
    objc::send(m, inner, "frame", &[])?;
    let h = m.d(3);
    NESTED_HEIGHT.with(|c| c.set(h));
    objc::release(m, inner)?;
    objc::release(m, holder)
}

/// A layoutIfNeeded inside layoutSubviews solves the constraints added
/// since the last solve, so the frames it reads are current.
fn nested_layout_solves(m: &mut dyn Machine) -> Result<()> {
    let view_cls = objc::class_named("UIView").unwrap();
    let cls = objc::define_class("NestedLayoutView", Some(view_cls), false);
    objc::add_method(cls, "layoutSubviews", nested_layout_subviews);
    let v = objc::send(m, cls, "alloc", &[])?;
    let v = objc::send_f(m, v, "initWithFrame:", &[], &[0.0, 0.0, 100.0, 100.0])?;
    objc::send(m, v, "setNeedsLayout", &[])?;
    objc::send(m, v, "layoutIfNeeded", &[])?;
    assert_eq!(NESTED_HEIGHT.with(|h| h.get()), 24.0);
    objc::release(m, v)
}

/// A navigation bar shows the top controller's title and right item, and
/// a back button once there is a controller to go back to.
fn navigation_bar_content(m: &mut dyn Machine) -> Result<()> {
    let window = objc::send(m, objc::class_named("UIWindow").unwrap(), "alloc", &[])?;
    let window = objc::send_f(m, window, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 874.0])?;
    let vc_cls = objc::class_named("UIViewController").unwrap();
    let root = objc::send(m, vc_cls, "new", &[])?;
    objc::send(m, root, "setTitle:", &[foundation::string("Settings")])?;
    let item = objc::send(m, root, "navigationItem", &[])?;
    let title = objc::send(m, item, "title", &[])?;
    assert_eq!(foundation::string_value(title).as_deref(), Some("Settings"));
    let done = objc::send(
        m,
        objc::class_named("UIBarButtonItem").unwrap(),
        "alloc",
        &[],
    )?;
    let done = objc::send(
        m,
        done,
        "initWithTitle:style:target:action:",
        &[foundation::string("Done"), 0, 0, 0],
    )?;
    objc::send(m, item, "setRightBarButtonItem:", &[done])?;
    let nav = objc::send(
        m,
        objc::class_named("UINavigationController").unwrap(),
        "alloc",
        &[],
    )?;
    let nav = objc::send(m, nav, "initWithRootViewController:", &[root])?;
    let nav_view = objc::send(m, nav, "view", &[])?;
    objc::send(m, window, "addSubview:", &[nav_view])?;
    objc::send(m, nav_view, "layoutIfNeeded", &[])?;
    let bar = objc::send(m, nav, "navigationBar", &[])?;
    let frames = |m: &mut dyn Machine| -> Result<Vec<[f64; 4]>> {
        let subviews = objc::send(m, bar, "subviews", &[])?;
        let mut out = vec![];
        for v in foundation::collections::items(subviews) {
            objc::send(m, v, "frame", &[])?;
            out.push([m.d(0), m.d(1), m.d(2), m.d(3)]);
        }
        Ok(out)
    };
    let shown = frames(m)?;
    assert_eq!(shown.len(), 1, "{shown:?}");
    let [x, y, w, h] = shown[0];
    assert_eq!((x + w, y, h), (386.0, 0.0, 44.0));
    let next = objc::send(m, vc_cls, "new", &[])?;
    objc::send(m, nav, "pushViewController:animated:", &[next, 0])?;
    objc::send(m, nav_view, "layoutIfNeeded", &[])?;
    let shown = frames(m)?;
    assert_eq!(shown, vec![[16.0, 0.0, 44.0, 44.0]]);
    objc::send(m, nav_view, "removeFromSuperview", &[])?;
    for o in [next, done, root, nav, window] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// A cell's own label goes back into its content view at its next layout
/// after the app takes it out.
fn cell_labels_return(m: &mut dyn Machine) -> Result<()> {
    let cell = objc::send(
        m,
        objc::class_named("UITableViewCell").unwrap(),
        "alloc",
        &[],
    )?;
    let cell = objc::send(m, cell, "initWithStyle:reuseIdentifier:", &[1, 0])?;
    let label = objc::send(m, cell, "textLabel", &[])?;
    objc::send(m, label, "setText:", &[foundation::string("General")])?;
    let content = objc::send(m, cell, "contentView", &[])?;
    assert_eq!(objc::send(m, label, "superview", &[])?, content);
    objc::send(m, label, "removeFromSuperview", &[])?;
    objc::send(m, cell, "setNeedsLayout", &[])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    assert_eq!(objc::send(m, label, "superview", &[])?, content);
    objc::release(m, cell)
}

/// Setting a label's text colour colours the whole of its attributed
/// text, as UIKit documents.
fn label_color_over_attributed(m: &mut dyn Machine) -> Result<()> {
    let color_cls = objc::class_named("UIColor").unwrap();
    let red = objc::send(m, color_cls, "redColor", &[])?;
    let black = objc::send(m, color_cls, "blackColor", &[])?;
    let key = foundation::string("NSColor");
    let attrs = foundation::collections::dictionary(m, &[(key, red)])?;
    let s = objc::send(
        m,
        objc::class_named("NSAttributedString").unwrap(),
        "alloc",
        &[],
    )?;
    let s = objc::send(
        m,
        s,
        "initWithString:attributes:",
        &[foundation::string("Set as Default Browser"), attrs],
    )?;
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "new", &[])?;
    objc::send(m, label, "setAttributedText:", &[s])?;
    objc::send(m, label, "setTextColor:", &[black])?;
    let shown = objc::send(m, label, "attributedText", &[])?;
    let color = objc::send(m, shown, "attribute:atIndex:effectiveRange:", &[key, 5, 0])?;
    assert_eq!(color, black);
    let text = objc::send(m, label, "text", &[])?;
    assert_eq!(
        foundation::string_value(text).as_deref(),
        Some("Set as Default Browser")
    );
    objc::release(m, label)?;
    objc::release(m, s)?;

    // A colour set over an attributed text with its own font keeps the
    // font, as a menu's small captions do.
    let font_cls = objc::class_named("UIFont").unwrap();
    let small = objc::send_f(m, font_cls, "systemFontOfSize:", &[], &[11.0])?;
    let font_key = foundation::string("NSFont");
    let attrs = foundation::collections::dictionary(m, &[(font_key, small)])?;
    let s = objc::send(
        m,
        objc::class_named("NSAttributedString").unwrap(),
        "alloc",
        &[],
    )?;
    let s = objc::send(
        m,
        s,
        "initWithString:attributes:",
        &[foundation::string("Bookmarks"), attrs],
    )?;
    // Where an earlier, narrower layout left it.
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "alloc", &[])?;
    let label = objc::send_f(m, label, "initWithFrame:", &[], &[0.0, 0.0, 90.0, 180.0])?;
    objc::send(m, label, "setNumberOfLines:", &[0])?;
    objc::send(m, label, "setAttributedText:", &[s])?;
    objc::send(m, label, "setTextColor:", &[black])?;
    let shown = objc::send(m, label, "attributedText", &[])?;
    let font = objc::send(
        m,
        shown,
        "attribute:atIndex:effectiveRange:",
        &[font_key, 0, 0],
    )?;
    objc::send(m, font, "pointSize", &[])?;
    assert_eq!(m.d(0), 11.0);
    objc::send(m, label, "intrinsicContentSize", &[])?;
    assert!(m.d(1) < 15.0, "an 11pt line, not {}", m.d(1));
    objc::release(m, label)?;
    objc::release(m, s)
}

/// A vertical stack wraps a multi-line label at the stack's width, not at
/// the label's old, narrower frame.
fn stack_wraps_labels(m: &mut dyn Machine) -> Result<()> {
    let stack = objc::send(m, objc::class_named("UIStackView").unwrap(), "alloc", &[])?;
    let stack = objc::send_f(m, stack, "initWithFrame:", &[], &[0.0, 0.0, 300.0, 200.0])?;
    objc::send(m, stack, "setAxis:", &[1])?;
    // UIStackViewAlignmentLeading.
    objc::send(m, stack, "setAlignment:", &[1])?;
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "alloc", &[])?;
    let label = objc::send_f(m, label, "initWithFrame:", &[], &[0.0, 0.0, 40.0, 20.0])?;
    objc::send(m, label, "setNumberOfLines:", &[0])?;
    let text = "Sign in to sync tabs, bookmarks, passwords, and more.";
    objc::send(m, label, "setText:", &[foundation::string(text)])?;
    objc::send(m, stack, "addArrangedSubview:", &[label])?;
    objc::send(m, stack, "layoutIfNeeded", &[])?;
    objc::send(m, label, "frame", &[])?;
    let w = m.d(2);
    assert!(w > 200.0 && w <= 300.0, "wraps at the stack's width: {w}");
    objc::send(m, stack, "intrinsicContentSize", &[])?;
    let h = m.d(1);
    assert!(h > 30.0 && h < 60.0, "two lines: {h}");
    objc::release(m, label)?;
    objc::release(m, stack)
}

/// A value cell's multi-line detail label stays on one line when there is
/// room, however narrow its frame was before.
fn value_cell_detail_fits(m: &mut dyn Machine) -> Result<()> {
    let cell = objc::send(
        m,
        objc::class_named("UITableViewCell").unwrap(),
        "alloc",
        &[],
    )?;
    // UITableViewCellStyleValue1.
    let cell = objc::send(m, cell, "initWithStyle:reuseIdentifier:", &[1, 0])?;
    objc::send_f(m, cell, "setFrame:", &[], &[0.0, 0.0, 370.0, 52.0])?;
    let text = objc::send(m, cell, "textLabel", &[])?;
    objc::send(m, text, "setText:", &[foundation::string("New Tab")])?;
    let detail = objc::send(m, cell, "detailTextLabel", &[])?;
    objc::send(m, detail, "setNumberOfLines:", &[0])?;
    objc::send(m, detail, "setText:", &[foundation::string("Firefox Home")])?;
    objc::send_f(m, detail, "setFrame:", &[], &[0.0, 0.0, 40.0, 52.0])?;
    objc::send(m, cell, "setNeedsLayout", &[])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    objc::send(m, detail, "frame", &[])?;
    let w = m.d(2);
    assert!(w > 80.0, "one line wide: {w}");
    objc::release(m, cell)
}

/// The app can change its icon, but only to one its Info.plist declares.
fn alternate_icons(m: &mut dyn Machine) -> Result<()> {
    let app = objc::send(
        m,
        objc::class_named("UIApplication").unwrap(),
        "sharedApplication",
        &[],
    )?;
    assert_eq!(objc::send(m, app, "supportsAlternateIcons", &[])? & 0xff, 1);
    objc::send(
        m,
        app,
        "setAlternateIconName:completionHandler:",
        &[foundation::string("Undeclared"), 0],
    )?;
    assert_eq!(objc::send(m, app, "alternateIconName", &[])?, 0);
    Ok(())
}

/// A sheet starts at the top of the safe area, with round corners, and a
/// navigation bar in it starts a little below its top edge.
fn sheet_geometry(m: &mut dyn Machine) -> Result<()> {
    let window = objc::send(m, objc::class_named("UIWindow").unwrap(), "alloc", &[])?;
    let window = objc::send_f(m, window, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 874.0])?;
    let vc_cls = objc::class_named("UIViewController").unwrap();
    let root = objc::send(m, vc_cls, "new", &[])?;
    let root_view = objc::send(m, root, "view", &[])?;
    objc::send(m, window, "addSubview:", &[root_view])?;
    let sheet = objc::send(m, vc_cls, "new", &[])?;
    objc::send(
        m,
        root,
        "presentViewController:animated:completion:",
        &[sheet, 0, 0],
    )?;
    let view = objc::send(m, sheet, "view", &[])?;
    objc::send(m, view, "frame", &[])?;
    assert_eq!((m.d(1), m.d(3)), (62.0, 874.0 - 62.0));
    let layer = objc::send(m, view, "layer", &[])?;
    objc::send(m, layer, "cornerRadius", &[])?;
    assert_eq!(m.d(0), 38.0);
    objc::send(
        m,
        root,
        "dismissViewControllerAnimated:completion:",
        &[0, 0],
    )?;

    // A navigation controller in a sheet keeps its bar clear of the
    // sheet's round top corners.
    let child = objc::send(m, vc_cls, "new", &[])?;
    let nav = objc::send(
        m,
        objc::class_named("UINavigationController").unwrap(),
        "alloc",
        &[],
    )?;
    let nav = objc::send(m, nav, "initWithRootViewController:", &[child])?;
    objc::send(
        m,
        root,
        "presentViewController:animated:completion:",
        &[nav, 0, 0],
    )?;
    let bar = objc::send(m, nav, "navigationBar", &[])?;
    objc::send(m, bar, "frame", &[])?;
    assert_eq!((m.d(1), m.d(3)), (16.0, 44.0));
    let child_view = objc::send(m, child, "view", &[])?;
    objc::send(m, child_view, "safeAreaInsets", &[])?;
    assert_eq!(m.d(0), 70.0);
    // Only the sheet's top corners round.
    let nav_view = objc::send(m, nav, "view", &[])?;
    let nav_layer = objc::send(m, nav_view, "layer", &[])?;
    assert_eq!(objc::send(m, nav_layer, "maskedCorners", &[])?, 3);
    objc::send(
        m,
        root,
        "dismissViewControllerAnimated:completion:",
        &[0, 0],
    )?;
    // A sheet that stops at a medium detent floats above the screen's
    // edges, every corner round, half as tall as the largest it can be:
    // laid out at the screen's full width down to its bottom, and drawn
    // scaled by 386/402 with its bottom 8pt above the screen's, as UIKit's
    // UIDropShadowView is in the iOS 27.2 Simulator.
    let half = objc::send(m, vc_cls, "new", &[])?;
    let spc = objc::send(m, half, "sheetPresentationController", &[])?;
    let detent_cls = objc::class_named("UISheetPresentationControllerDetent").unwrap();
    let medium = objc::send(m, detent_cls, "mediumDetent", &[])?;
    let detents = foundation::collections::array(&[medium]);
    objc::send(m, spc, "setDetents:", &[detents])?;
    objc::send(
        m,
        root,
        "presentViewController:animated:completion:",
        &[half, 0, 0],
    )?;
    let half_view = objc::send(m, half, "view", &[])?;
    objc::send(m, half_view, "frame", &[])?;
    // The detent leaves out the 34pt bottom safe area; the sheet adds it.
    let max = 874.0 - 62.0 - 34.0;
    let tall = (max / 2.0_f64).round() + 34.0;
    assert_eq!(
        (m.d(0), m.d(1), m.d(2), m.d(3)),
        (0.0, 874.0 - tall, 402.0, tall)
    );
    let out = cerise_runtime::mem::alloc(48);
    m.set_x(8, out);
    objc::send(m, half_view, "transform", &[])?;
    // SAFETY: `transform` just wrote a CGAffineTransform there.
    let t: [f64; 6] =
        std::array::from_fn(|i| unsafe { cerise_runtime::mem::read::<f64>(out + 8 * i as u64) });
    cerise_runtime::mem::free(out);
    let s = 386.0 / 402.0;
    assert_eq!((t[0], t[3], t[4]), (s, s, 0.0));
    assert!(
        (t[5] - (tall / 2.0 * (1.0 - s) - 8.0)).abs() < 1e-9,
        "{t:?}"
    );
    let half_layer = objc::send(m, half_view, "layer", &[])?;
    assert_eq!(objc::send(m, half_layer, "maskedCorners", &[])?, 15);
    objc::send(
        m,
        root,
        "dismissViewControllerAnimated:completion:",
        &[0, 0],
    )?;
    objc::send(m, root_view, "removeFromSuperview", &[])?;
    for o in [half, nav, child, sheet, root, window] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// A text field takes typed text through UIKeyInput, as from a keyboard.
fn typed_text(m: &mut dyn Machine) -> Result<()> {
    let field = objc::send(m, objc::class_named("UITextField").unwrap(), "new", &[])?;
    assert_eq!(objc::send(m, field, "hasText", &[])? & 0xff, 0);
    objc::send(m, field, "becomeFirstResponder", &[])?;
    objc::send(
        m,
        field,
        "insertText:",
        &[foundation::string("example.con")],
    )?;
    objc::send(m, field, "deleteBackward", &[])?;
    objc::send(m, field, "insertText:", &[foundation::string("m")])?;
    let text = objc::send(m, field, "text", &[])?;
    assert_eq!(
        foundation::string_value(text).as_deref(),
        Some("example.com")
    );
    assert_eq!(objc::send(m, field, "hasText", &[])? & 0xff, 1);
    // Return doesn't add a line to a field.
    objc::send(m, field, "insertText:", &[foundation::string("\n")])?;
    let text = objc::send(m, field, "text", &[])?;
    assert_eq!(
        foundation::string_value(text).as_deref(),
        Some("example.com")
    );
    objc::send(m, field, "resignFirstResponder", &[])?;
    objc::release(m, field)
}

static SEARCH_CALLS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn search_note(m: &mut dyn Machine, what: &str) -> Result<()> {
    SEARCH_CALLS.lock().unwrap().push(what.to_string());
    m.set_x(0, 1);
    Ok(())
}

/// A search bar keeps a search field as its subview, passes its text,
/// placeholder and keyboard settings through to it, and tells its delegate
/// as the text changes, when Search (return) is pressed and when Cancel
/// is tapped. Firefox's History and Bookmarks panels build one.
fn search_bar(m: &mut dyn Machine) -> Result<()> {
    let nsobject = objc::class_named("NSObject");
    let cls = objc::define_class("SearchWatcher", nsobject, false);
    objc::add_method(cls, "searchBar:textDidChange:", |m| {
        let t = foundation::string_value(m.x(3)).unwrap_or_default();
        search_note(m, &format!("changed {t}"))
    });
    objc::add_method(cls, "searchBarSearchButtonClicked:", |m| {
        search_note(m, "search")
    });
    objc::add_method(cls, "searchBarCancelButtonClicked:", |m| {
        search_note(m, "cancel")
    });
    let watcher = objc::send(m, cls, "new", &[])?;
    let bar = objc::send(m, objc::class_named("UISearchBar").unwrap(), "alloc", &[])?;
    let bar = objc::send_f(m, bar, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 56.0])?;
    objc::send(m, bar, "setDelegate:", &[watcher])?;
    let field = objc::send(m, bar, "searchTextField", &[])?;
    assert!(objc::is_kind_of(field, "UISearchTextField"));
    assert!(objc::is_kind_of(field, "UITextField"));
    assert_eq!(objc::send(m, field, "superview", &[])?, bar);
    assert_eq!(objc::send(m, field, "delegate", &[])?, bar);
    objc::send(
        m,
        field,
        "setPlaceholder:",
        &[foundation::string("Search history")],
    )?;
    let p = objc::send(m, bar, "placeholder", &[])?;
    assert_eq!(
        foundation::string_value(p).as_deref(),
        Some("Search history")
    );
    objc::send(m, bar, "setReturnKeyType:", &[2])?;
    assert_eq!(objc::send(m, field, "returnKeyType", &[])?, 2);
    objc::send(m, bar, "intrinsicContentSize", &[])?;
    assert_eq!(m.d(1), 56.0);

    objc::send(m, bar, "becomeFirstResponder", &[])?;
    assert_eq!(objc::send(m, bar, "isFirstResponder", &[])? & 0xff, 1);
    objc::send(m, field, "insertText:", &[foundation::string("ab")])?;
    objc::send(m, field, "insertText:", &[foundation::string("\n")])?;
    let t = objc::send(m, bar, "text", &[])?;
    assert_eq!(foundation::string_value(t).as_deref(), Some("ab"));
    // Return searches and leaves the field editing.
    assert_eq!(objc::send(m, bar, "isFirstResponder", &[])? & 0xff, 1);
    objc::send(m, bar, "resignFirstResponder", &[])?;

    // The Cancel button takes room from the field, after it.
    objc::send(m, bar, "setShowsCancelButton:", &[1])?;
    objc::send(m, bar, "layoutSubviews", &[])?;
    objc::send(m, field, "frame", &[])?;
    let (x, y, w, h) = (m.d(0), m.d(1), m.d(2), m.d(3));
    assert_eq!((x, y, h), (8.0, 10.0, 36.0));
    assert!(w < 402.0 - 16.0 - 40.0, "{w}");
    let subviews = objc::send(m, bar, "subviews", &[])?;
    let cancel = foundation::collections::items(subviews)
        .into_iter()
        .find(|&v| objc::is_kind_of(v, "UIButton"))
        .expect("a Cancel button");
    objc::send(m, cancel, "sendActionsForControlEvents:", &[1 << 6])?;
    objc::send(m, bar, "setText:", &[foundation::string("")])?;
    assert_eq!(
        *SEARCH_CALLS.lock().unwrap(),
        ["changed ab", "search", "cancel"]
    );
    objc::release(m, bar)?;
    objc::release(m, watcher)
}

/// `overrideUserInterfaceStyle` dark reaches a view's subviews and a
/// controller's view: their trait collections are dark, and glass under
/// it draws as dark glass. Firefox's private tab tray sets it on its
/// navigation controller.
fn dark_appearance(m: &mut dyn Machine) -> Result<()> {
    let view_cls = objc::class_named("UIView").unwrap();
    let vc = objc::send(
        m,
        objc::class_named("UIViewController").unwrap(),
        "new",
        &[],
    )?;
    let root = objc::send(m, vc, "view", &[])?;
    let child = objc::send(m, view_cls, "new", &[])?;
    objc::send(m, root, "addSubview:", &[child])?;
    let style = |m: &mut dyn Machine, obj| -> Result<u64> {
        let t = objc::send(m, obj, "traitCollection", &[])?;
        objc::send(m, t, "userInterfaceStyle", &[])
    };
    assert_eq!(style(m, child)?, 1);
    objc::send(m, vc, "setOverrideUserInterfaceStyle:", &[2])?;
    assert_eq!(style(m, vc)?, 2);
    assert_eq!(style(m, root)?, 2);
    assert_eq!(style(m, child)?, 2);
    // A subview can turn it back.
    objc::send(m, child, "setOverrideUserInterfaceStyle:", &[1])?;
    assert_eq!(style(m, child)?, 1);
    objc::send(m, child, "setOverrideUserInterfaceStyle:", &[0])?;

    // Regular glass in it is a faint white sheen rather than the light
    // appearance's milky one.
    let glass = objc::send(m, objc::class_named("UIGlassEffect").unwrap(), "new", &[])?;
    let effect_view = objc::send(
        m,
        objc::class_named("UIVisualEffectView").unwrap(),
        "alloc",
        &[],
    )?;
    let effect_view = objc::send(m, effect_view, "initWithEffect:", &[glass])?;
    objc::send_f(m, effect_view, "setFrame:", &[], &[0.0, 0.0, 10.0, 10.0])?;
    objc::send(m, child, "addSubview:", &[effect_view])?;
    let render = |m: &mut dyn Machine, v: u64| -> Result<Vec<DrawOp>> {
        let begin = exports::lookup("_UIGraphicsBeginImageContextWithOptions").unwrap();
        m.call(begin.address(), &[0], &[10.0, 10.0, 1.0])?;
        objc::send_f(
            m,
            v,
            "drawViewHierarchyInRect:afterScreenUpdates:",
            &[1],
            &[0.0, 0.0, 10.0, 10.0],
        )?;
        let snap = call(m, "_UIGraphicsGetImageFromCurrentImageContext", &[])?;
        call(m, "_UIGraphicsEndImageContext", &[])?;
        Ok(cerise_runtime::uikit::image::image_ops(
            snap,
            Rect::new(0.0, 0.0, 10.0, 10.0),
        ))
    };
    let fill_alpha = |ops: &[DrawOp]| {
        ops.iter()
            .find_map(|op| match op {
                DrawOp::Fill { color, .. } => Some(color.a),
                DrawOp::Path {
                    color,
                    stroke: None,
                    ..
                } => Some(color.a),
                _ => None,
            })
            .unwrap_or(0.0)
    };
    let ops = render(m, effect_view)?;
    let dark = fill_alpha(&ops);
    objc::send(m, vc, "setOverrideUserInterfaceStyle:", &[0])?;
    let ops = render(m, effect_view)?;
    let light = fill_alpha(&ops);
    assert!(
        dark > 0.0 && dark < light / 2.0,
        "dark {dark}, light {light}"
    );
    objc::release(m, effect_view)?;
    objc::release(m, child)?;
    objc::release(m, vc)
}

static APPEARANCE_CALLS: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

/// A container managing its children's appearance itself tells a child
/// with `beginAppearanceTransition:animated:` and
/// `endAppearanceTransition`, and the child hears each change once.
/// Firefox's library (bookmarks, history) does this as it switches panels.
fn appearance_transition(m: &mut dyn Machine) -> Result<()> {
    let vc_cls = objc::class_named("UIViewController");
    let cls = objc::define_class("AppearanceWatcher", vc_cls, false);
    objc::add_method(cls, "viewWillAppear:", |_| {
        APPEARANCE_CALLS.lock().unwrap().push("will appear");
        Ok(())
    });
    objc::add_method(cls, "viewDidAppear:", |_| {
        APPEARANCE_CALLS.lock().unwrap().push("did appear");
        Ok(())
    });
    objc::add_method(cls, "viewWillDisappear:", |_| {
        APPEARANCE_CALLS.lock().unwrap().push("will disappear");
        Ok(())
    });
    objc::add_method(cls, "viewDidDisappear:", |_| {
        APPEARANCE_CALLS.lock().unwrap().push("did disappear");
        Ok(())
    });
    let vc = objc::send(m, cls, "new", &[])?;
    objc::send(m, vc, "beginAppearanceTransition:animated:", &[1, 0])?;
    objc::send(m, vc, "beginAppearanceTransition:animated:", &[1, 0])?;
    objc::send(m, vc, "endAppearanceTransition", &[])?;
    objc::send(m, vc, "endAppearanceTransition", &[])?;
    objc::send(m, vc, "beginAppearanceTransition:animated:", &[0, 0])?;
    objc::send(m, vc, "endAppearanceTransition", &[])?;
    assert_eq!(
        *APPEARANCE_CALLS.lock().unwrap(),
        [
            "will appear",
            "did appear",
            "will disappear",
            "did disappear"
        ]
    );
    objc::release(m, vc)
}

/// A stack view's arranged subview gives way, across the stack, to the
/// app's own constraints between it and the stack, as UIKit's stack holds
/// it only by its alignment. Firefox's bookmarks empty state is a centred
/// column 90% of the screen wide with labels inset 16pt inside it; holding
/// the labels at their first, narrow frames used to shrink the column.
fn stack_follows_constraints(m: &mut dyn Machine) -> Result<()> {
    let view_cls = objc::class_named("UIView").unwrap();
    let root = objc::send(m, view_cls, "alloc", &[])?;
    let root = objc::send_f(m, root, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 800.0])?;
    // The column's container is sized last, as Firefox's controller sizes
    // the empty state after the view set up its own constraints.
    let scroll = objc::send(m, objc::class_named("UIScrollView").unwrap(), "new", &[])?;
    let container = objc::send(m, view_cls, "new", &[])?;
    let stack = objc::send(m, objc::class_named("UIStackView").unwrap(), "new", &[])?;
    objc::send(m, stack, "setAxis:", &[1])?;
    objc::send(m, stack, "setAlignment:", &[3])?;
    // Where an earlier, narrower layout left it.
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "alloc", &[])?;
    let label = objc::send_f(m, label, "initWithFrame:", &[], &[0.0, 0.0, 90.0, 180.0])?;
    objc::send(m, label, "setNumberOfLines:", &[0])?;
    objc::send(
        m,
        label,
        "setText:",
        &[foundation::string(
            "Save sites as you browse. Sign in to grab bookmarks from other synced devices.",
        )],
    )?;
    for v in [scroll, container, stack, label] {
        objc::send(m, v, "setTranslatesAutoresizingMaskIntoConstraints:", &[0])?;
    }
    objc::send(m, root, "addSubview:", &[scroll])?;
    objc::send(m, scroll, "addSubview:", &[container])?;
    objc::send(m, container, "addSubview:", &[stack])?;
    objc::send(m, stack, "addArrangedSubview:", &[label])?;
    let anchor = |m: &mut dyn Machine, v: u64, name: &str| objc::send(m, v, name, &[]);
    let mut constraints = Vec::new();
    // The labels' insets first, as in Firefox's own setup.
    for (name, k) in [("leadingAnchor", 16.0), ("trailingAnchor", -16.0)] {
        let (x, y) = (anchor(m, label, name)?, anchor(m, stack, name)?);
        constraints.push(objc::send_f(
            m,
            x,
            "constraintEqualToAnchor:constant:",
            &[y],
            &[k],
        )?);
    }
    for (a, b, name) in [
        (stack, container, "centerXAnchor"),
        (stack, container, "centerYAnchor"),
    ] {
        let (x, y) = (anchor(m, a, name)?, anchor(m, b, name)?);
        constraints.push(objc::send(m, x, "constraintEqualToAnchor:", &[y])?);
    }
    let (w, rw) = (
        anchor(m, stack, "widthAnchor")?,
        anchor(m, root, "widthAnchor")?,
    );
    constraints.push(objc::send_f(
        m,
        w,
        "constraintEqualToAnchor:multiplier:",
        &[rw],
        &[0.9],
    )?);
    for name in ["leadingAnchor", "topAnchor", "widthAnchor", "heightAnchor"] {
        let (x, y) = (anchor(m, scroll, name)?, anchor(m, root, name)?);
        constraints.push(objc::send(m, x, "constraintEqualToAnchor:", &[y])?);
    }
    let content = anchor(m, scroll, "contentLayoutGuide")?;
    let frame = anchor(m, scroll, "frameLayoutGuide")?;
    for (name, guide) in [
        ("leadingAnchor", content),
        ("trailingAnchor", content),
        ("topAnchor", content),
        ("bottomAnchor", content),
        ("widthAnchor", frame),
        ("heightAnchor", frame),
    ] {
        let (x, y) = (anchor(m, container, name)?, anchor(m, guide, name)?);
        constraints.push(objc::send(m, x, "constraintEqualToAnchor:", &[y])?);
    }
    for c in constraints {
        objc::send(m, c, "setActive:", &[1])?;
    }
    objc::send(m, root, "layoutIfNeeded", &[])?;
    objc::send(m, stack, "frame", &[])?;
    let (x, w) = (m.d(0), m.d(2));
    assert!((w - 361.8).abs() < 0.5, "the stack is 90% wide: {w}");
    assert!((x - 20.1).abs() < 0.5, "and centred: {x}");
    objc::release(m, label)?;
    objc::release(m, stack)?;
    objc::release(m, container)?;
    objc::release(m, scroll)?;
    objc::release(m, root)
}

/// Content at least as tall as its scroll view, with a column centred in
/// it, follows the scroll view when it gets shorter, as UIKit's engine
/// keeps that bound tight: Firefox's bookmarks empty state is laid out
/// before the library's switcher takes its share of the height, and sits
/// in the middle of what is left in the Simulator.
fn content_follows_scroll_view(m: &mut dyn Machine) -> Result<()> {
    let view_cls = objc::class_named("UIView").unwrap();
    let root = objc::send(m, view_cls, "alloc", &[])?;
    let root = objc::send_f(m, root, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 734.0])?;
    let scroll = objc::send(m, objc::class_named("UIScrollView").unwrap(), "new", &[])?;
    let container = objc::send(m, view_cls, "new", &[])?;
    let column = objc::send(m, view_cls, "new", &[])?;
    for v in [scroll, container, column] {
        objc::send(m, v, "setTranslatesAutoresizingMaskIntoConstraints:", &[0])?;
    }
    objc::send(m, root, "addSubview:", &[scroll])?;
    objc::send(m, scroll, "addSubview:", &[container])?;
    objc::send(m, container, "addSubview:", &[column])?;
    let anchor = |m: &mut dyn Machine, v: u64, name: &str| objc::send(m, v, name, &[]);
    let mut constraints = Vec::new();
    for name in ["leadingAnchor", "topAnchor", "widthAnchor", "heightAnchor"] {
        let (x, y) = (anchor(m, scroll, name)?, anchor(m, root, name)?);
        constraints.push(objc::send(m, x, "constraintEqualToAnchor:", &[y])?);
    }
    let content = anchor(m, scroll, "contentLayoutGuide")?;
    let frame = anchor(m, scroll, "frameLayoutGuide")?;
    for (name, guide) in [
        ("leadingAnchor", content),
        ("trailingAnchor", content),
        ("topAnchor", content),
        ("bottomAnchor", content),
        ("widthAnchor", frame),
    ] {
        let (x, y) = (anchor(m, container, name)?, anchor(m, guide, name)?);
        constraints.push(objc::send(m, x, "constraintEqualToAnchor:", &[y])?);
    }
    let (h, fh) = (
        anchor(m, container, "heightAnchor")?,
        anchor(m, frame, "heightAnchor")?,
    );
    constraints.push(objc::send(
        m,
        h,
        "constraintGreaterThanOrEqualToAnchor:",
        &[fh],
    )?);
    for name in ["centerXAnchor", "centerYAnchor"] {
        let (x, y) = (anchor(m, column, name)?, anchor(m, container, name)?);
        constraints.push(objc::send(m, x, "constraintEqualToAnchor:", &[y])?);
    }
    let (t, ct) = (
        anchor(m, column, "topAnchor")?,
        anchor(m, container, "topAnchor")?,
    );
    constraints.push(objc::send(
        m,
        t,
        "constraintGreaterThanOrEqualToAnchor:",
        &[ct],
    )?);
    for name in ["widthAnchor", "heightAnchor"] {
        let x = anchor(m, column, name)?;
        constraints.push(objc::send_f(
            m,
            x,
            "constraintEqualToConstant:",
            &[],
            &[300.0],
        )?);
    }
    for c in constraints {
        objc::send(m, c, "setActive:", &[1])?;
    }
    objc::send(m, root, "layoutIfNeeded", &[])?;
    objc::send_f(m, root, "setFrame:", &[], &[0.0, 0.0, 402.0, 604.0])?;
    objc::send(m, root, "layoutIfNeeded", &[])?;
    objc::send(m, container, "frame", &[])?;
    assert_eq!(m.d(3), 604.0, "the content is as tall as the scroll view");
    objc::send(m, column, "frame", &[])?;
    assert_eq!(m.d(1), 152.0, "and the column is in its middle");
    objc::send(m, scroll, "contentSize", &[])?;
    assert_eq!((m.d(0), m.d(1)), (402.0, 604.0));
    for v in [column, container, scroll, root] {
        objc::release(m, v)?;
    }
    Ok(())
}

static CONFIG_UPDATES: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());

/// A cell updates its configuration with its current state before it
/// lays out, after it asks to and when it is selected; its default
/// background is a list cell's, and a background configuration shows as
/// its background colour. Firefox's History rows set their background
/// this way.
fn cell_configuration(m: &mut dyn Machine) -> Result<()> {
    let cell_cls = objc::class_named("UITableViewCell");
    let cls = objc::define_class("ConfiguredCell", cell_cls, false);
    objc::add_method(cls, "updateConfigurationUsingState:", |m| {
        let state = m.x(2);
        let selected = objc::send(m, state, "isSelected", &[])? & 0xff;
        CONFIG_UPDATES.lock().unwrap().push(selected);
        Ok(())
    });
    let cell = objc::send(m, cls, "alloc", &[])?;
    let cell = objc::send(m, cell, "initWithStyle:reuseIdentifier:", &[0, 0])?;
    objc::send(m, cell, "setNeedsUpdateConfiguration", &[])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    objc::send(m, cell, "setSelected:", &[1])?;
    objc::send(m, cell, "layoutIfNeeded", &[])?;
    assert_eq!(*CONFIG_UPDATES.lock().unwrap(), [0, 1]);
    let state = objc::send(m, cell, "configurationState", &[])?;
    assert!(objc::is_kind_of(state, "UICellConfigurationState"));
    assert_eq!(objc::send(m, state, "isSelected", &[])? & 0xff, 1);

    let bg = objc::send(m, cell, "defaultBackgroundConfiguration", &[])?;
    assert!(objc::is_kind_of(bg, "UIBackgroundConfiguration"));
    let red = objc::send(m, objc::class_named("UIColor").unwrap(), "redColor", &[])?;
    objc::send(m, bg, "setBackgroundColor:", &[red])?;
    objc::send(m, cell, "setBackgroundConfiguration:", &[bg])?;
    let c = objc::send(m, cell, "backgroundColor", &[])?;
    let v = cerise_runtime::uikit::style::color_value(c).unwrap();
    assert_eq!((v.r, v.g, v.b), (1.0, 0.0, 0.0));
    objc::release(m, cell)
}

static KEYBOARD_NOTES: std::sync::Mutex<Vec<(String, f64)>> = std::sync::Mutex::new(Vec::new());

fn keyboard_note(m: &mut dyn Machine) -> Result<()> {
    let note = m.x(2);
    let name = objc::send(m, note, "name", &[])?;
    let info = objc::send(m, note, "userInfo", &[])?;
    let key = foundation::string("UIKeyboardFrameEndUserInfoKey");
    let end = objc::send(m, info, "objectForKey:", &[key])?;
    objc::send(m, end, "CGRectValue", &[])?;
    let y = m.d(1);
    KEYBOARD_NOTES
        .lock()
        .unwrap()
        .push((foundation::string_value(name).unwrap_or_default(), y));
    Ok(())
}

/// Editing a field brings the keyboard up, telling observers where it
/// will be, and draws it with the return key the field asks for; ending
/// editing takes it down.
fn keyboard(m: &mut dyn Machine) -> Result<()> {
    let blue = cerise_runtime::graphics::Color {
        r: 0.0,
        g: 122.0 / 255.0,
        b: 1.0,
        a: 1.0,
    };
    let has_blue = || {
        cerise_runtime::uikit::app::current_frame()
            .ops
            .iter()
            .any(|op| matches!(op, DrawOp::Path { color, stroke: None, .. } if *color == blue))
    };
    let cls = objc::define_class("KeyboardTestObserver", objc::class_named("NSObject"), false);
    objc::add_method(cls, "note:", keyboard_note);
    let observer = objc::send(m, cls, "new", &[])?;
    let center = objc::class_named("NSNotificationCenter").unwrap();
    let center = objc::send(m, center, "defaultCenter", &[])?;
    for name in [
        "UIKeyboardWillShowNotification",
        "UIKeyboardWillHideNotification",
    ] {
        objc::send(
            m,
            center,
            "addObserver:selector:name:object:",
            &[observer, objc::sel("note:"), foundation::string(name), 0],
        )?;
    }
    let field = objc::send(m, objc::class_named("UITextField").unwrap(), "new", &[])?;
    // UIReturnKeyGo and UIKeyboardTypeWebSearch, as a browser's address
    // bar has.
    objc::send(m, field, "setReturnKeyType:", &[1])?;
    objc::send(m, field, "setKeyboardType:", &[10])?;
    assert!(!has_blue());
    objc::send(m, field, "becomeFirstResponder", &[])?;
    let h = cerise_runtime::env::device().height;
    assert_eq!(
        KEYBOARD_NOTES.lock().unwrap().clone(),
        vec![("UIKeyboardWillShowNotification".to_owned(), h - 301.33)]
    );
    assert!(has_blue(), "the go key is blue");
    objc::send(m, field, "resignFirstResponder", &[])?;
    assert_eq!(
        KEYBOARD_NOTES.lock().unwrap().last().cloned(),
        Some(("UIKeyboardWillHideNotification".to_owned(), h))
    );
    assert!(!has_blue());
    objc::send(m, center, "removeObserver:", &[observer])?;
    objc::release(m, field)?;
    objc::release(m, observer)
}

static MENU_CELL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Pins `a`'s anchor `ka` to `b`'s `kb` with `constant`, and activates it.
fn pin(m: &mut dyn Machine, a: u64, ka: &str, b: u64, kb: &str, constant: f64) -> Result<()> {
    let x = objc::send(m, a, ka, &[])?;
    let y = objc::send(m, b, kb, &[])?;
    let c = objc::send_f(m, x, "constraintEqualToAnchor:constant:", &[y], &[constant])?;
    objc::send(m, c, "setActive:", &[1])?;
    Ok(())
}

/// A table cell whose constraints hang a stack of a title and a wrapping
/// description from its own edges (as a browser menu's rows do) fits both
/// labels.
fn menu_cell_fits(m: &mut dyn Machine) -> Result<()> {
    let cell = objc::send(
        m,
        objc::class_named("UITableViewCell").unwrap(),
        "alloc",
        &[],
    )?;
    let cell = objc::send(
        m,
        cell,
        "initWithStyle:reuseIdentifier:",
        &[0, foundation::string("menu")],
    )?;
    let stack = objc::send(m, objc::class_named("UIStackView").unwrap(), "new", &[])?;
    objc::send(m, stack, "setAxis:", &[1])?;
    objc::send(
        m,
        stack,
        "setTranslatesAutoresizingMaskIntoConstraints:",
        &[0],
    )?;
    let label_cls = objc::class_named("UILabel").unwrap();
    let title = objc::send(m, label_cls, "new", &[])?;
    let detail = objc::send(m, label_cls, "new", &[])?;
    let font_cls = objc::class_named("UIFont").unwrap();
    let small = objc::send_f(m, font_cls, "systemFontOfSize:", &[], &[13.0])?;
    objc::send(m, detail, "setFont:", &[small])?;
    for (l, t) in [(title, "Sign In"), (detail, "Sync your data")] {
        objc::send(m, l, "setNumberOfLines:", &[0])?;
        objc::send(m, l, "setText:", &[foundation::string(t)])?;
        objc::send(m, stack, "addArrangedSubview:", &[l])?;
    }
    let icon = objc::send(m, objc::class_named("UIImageView").unwrap(), "new", &[])?;
    objc::send(
        m,
        icon,
        "setTranslatesAutoresizingMaskIntoConstraints:",
        &[0],
    )?;
    objc::send(m, cell, "addSubview:", &[stack])?;
    objc::send(m, cell, "addSubview:", &[icon])?;
    pin(m, stack, "leadingAnchor", cell, "leadingAnchor", 24.0)?;
    pin(m, stack, "topAnchor", cell, "topAnchor", 16.0)?;
    pin(m, stack, "bottomAnchor", cell, "bottomAnchor", -16.0)?;
    pin(m, icon, "leadingAnchor", stack, "trailingAnchor", 16.0)?;
    pin(m, icon, "trailingAnchor", cell, "trailingAnchor", -24.0)?;
    pin(m, icon, "centerYAnchor", cell, "centerYAnchor", 0.0)?;
    for k in ["widthAnchor", "heightAnchor"] {
        let a = objc::send(m, icon, k, &[])?;
        let c = objc::send_f(m, a, "constraintEqualToConstant:", &[], &[24.0])?;
        objc::send(m, c, "setActive:", &[1])?;
    }
    objc::send_f(
        m,
        cell,
        "systemLayoutSizeFittingSize:withHorizontalFittingPriority:verticalFittingPriority:",
        &[],
        &[354.0, 0.0, 1000.0, 50.0],
    )?;
    let h = m.d(1);
    assert!(h > 66.0 && h < 80.0, "title, detail and margins: {h}");
    // A table sizes such a row to fit it too.
    MENU_CELL.store(cell, std::sync::atomic::Ordering::Relaxed);
    let ds_cls = objc::define_class("MenuCellTestSource", objc::class_named("NSObject"), false);
    objc::add_method(ds_cls, "tableView:numberOfRowsInSection:", |m| {
        m.set_x(0, 1);
        Ok(())
    });
    objc::add_method(ds_cls, "tableView:cellForRowAtIndexPath:", |m| {
        m.set_x(0, MENU_CELL.load(std::sync::atomic::Ordering::Relaxed));
        Ok(())
    });
    let ds = objc::send(m, ds_cls, "new", &[])?;
    let table = objc::send(m, objc::class_named("UITableView").unwrap(), "alloc", &[])?;
    let table = objc::send_f(
        m,
        table,
        "initWithFrame:style:",
        &[0],
        &[0.0, 0.0, 354.0, 400.0],
    )?;
    objc::send(m, table, "setDataSource:", &[ds])?;
    objc::send(m, table, "layoutIfNeeded", &[])?;
    objc::send(m, cell, "frame", &[])?;
    let row = m.d(3);
    assert!(row > 66.0 && row < 80.0, "the row fits its cell: {row}");
    // Without separators it is a point shorter: UIKit's rows sized by
    // their constraints make room for one (Firefox's menu rows in the iOS
    // 27.2 Simulator are a point taller than their content).
    objc::send(m, table, "setSeparatorStyle:", &[0])?;
    objc::send(m, table, "reloadData", &[])?;
    objc::send(m, table, "layoutIfNeeded", &[])?;
    objc::send(m, cell, "frame", &[])?;
    assert_eq!(m.d(3), row - 1.0);
    objc::send(m, table, "setDataSource:", &[0])?;
    objc::release(m, table)?;
    // An inset grouped table's content runs 20pt past its last section.
    let inset = objc::send(m, objc::class_named("UITableView").unwrap(), "alloc", &[])?;
    let inset = objc::send_f(
        m,
        inset,
        "initWithFrame:style:",
        &[2],
        &[0.0, 0.0, 386.0, 400.0],
    )?;
    objc::send_f(m, inset, "setSectionHeaderHeight:", &[], &[8.0])?;
    objc::send_f(m, inset, "setSectionFooterHeight:", &[], &[0.0])?;
    objc::send(m, inset, "setDataSource:", &[ds])?;
    objc::send(m, inset, "layoutIfNeeded", &[])?;
    objc::send(m, cell, "frame", &[])?;
    let row = m.d(3);
    objc::send(m, inset, "contentSize", &[])?;
    assert_eq!(m.d(1), 8.0 + row + 20.0);
    objc::send(m, inset, "setDataSource:", &[0])?;
    objc::release(m, inset)?;
    objc::release(m, ds)?;
    for o in [icon, detail, title, stack, cell] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// A navigation controller's bars and a controller's additional insets
/// narrow the safe area of the controller's view and what is inside it.
fn controller_safe_area(m: &mut dyn Machine) -> Result<()> {
    let window = objc::send(m, objc::class_named("UIWindow").unwrap(), "alloc", &[])?;
    let window = objc::send_f(m, window, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 874.0])?;
    let child = objc::send(
        m,
        objc::class_named("UIViewController").unwrap(),
        "new",
        &[],
    )?;
    let nav = objc::send(
        m,
        objc::class_named("UINavigationController").unwrap(),
        "alloc",
        &[],
    )?;
    let nav = objc::send(m, nav, "initWithRootViewController:", &[child])?;
    objc::send(m, nav, "setToolbarHidden:", &[0])?;
    let nav_view = objc::send(m, nav, "view", &[])?;
    objc::send(m, window, "addSubview:", &[nav_view])?;
    objc::send(m, nav_view, "setNeedsLayout", &[])?;
    objc::send(m, nav_view, "layoutIfNeeded", &[])?;
    let view = objc::send(m, child, "view", &[])?;
    let insets = |m: &mut dyn Machine, v: u64| -> Result<[f64; 4]> {
        objc::send(m, v, "safeAreaInsets", &[])?;
        Ok([m.d(0), m.d(1), m.d(2), m.d(3)])
    };
    assert_eq!(insets(m, view)?, [106.0, 0.0, 86.0, 0.0]);
    objc::send_f(
        m,
        child,
        "setAdditionalSafeAreaInsets:",
        &[],
        &[0.0, 8.0, 10.0, 0.0],
    )?;
    assert_eq!(insets(m, view)?, [106.0, 8.0, 96.0, 0.0]);
    let sub = objc::send(m, objc::class_named("UIView").unwrap(), "alloc", &[])?;
    let sub = objc::send_f(m, sub, "initWithFrame:", &[], &[0.0, 0.0, 402.0, 100.0])?;
    objc::send(m, view, "addSubview:", &[sub])?;
    assert_eq!(insets(m, sub)?, [100.0, 8.0, 0.0, 0.0]);
    objc::send(m, nav_view, "removeFromSuperview", &[])?;
    objc::release(m, sub)?;
    objc::release(m, child)?;
    objc::release(m, nav)?;
    objc::release(m, window)
}

/// An empty attributed string has no attributes at index 0, rather than
/// raising, as Firefox for iOS's settings rely on.
fn empty_attributed_string(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::class_named("NSAttributedString").unwrap();
    let s = objc::send(m, cls, "alloc", &[])?;
    let s = objc::send(m, s, "initWithString:", &[foundation::string("")])?;
    let attrs = objc::send(m, s, "attributesAtIndex:effectiveRange:", &[0, 0])?;
    assert_ne!(attrs, 0);
    assert_eq!(objc::send(m, attrs, "count", &[])?, 0);
    let key = foundation::string("NSColor");
    assert_eq!(
        objc::send(m, s, "attribute:atIndex:effectiveRange:", &[key, 0, 0])?,
        0
    );
    objc::release(m, s)
}

const INFO: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>UIApplicationSceneManifest</key><dict>
    <key>UIApplicationSupportsMultipleScenes</key><false/>
    <key>UISceneConfigurations</key><dict>
      <key>UIWindowSceneSessionRoleApplication</key><array><dict>
        <key>UISceneConfigurationName</key><string>Default Configuration</string>
        <key>UISceneDelegateClassName</key><string>SceneDelegate</string>
      </dict></array>
    </dict>
  </dict>
</dict></plist>"#;

#[test]
fn hello_world_draws_a_centred_label_on_white() {
    let frames = Rc::new(RefCell::new(Vec::new()));
    cerise_runtime::system::install(std::sync::Arc::new(PommeSystem));
    cerise_runtime::start(Environment::with_front_end(
        Device {
            name: "Test".into(),
            width: 402.0,
            height: 874.0,
            scale: 3.0,
            safe_area: [62.0, 0.0, 34.0, 0.0],
        },
        plist::from_bytes(INFO).unwrap(),
        "/nonexistent".into(),
        Box::new(Capture(frames.clone())),
    ));
    let responder = objc::class_named("UIResponder").unwrap();
    let app_delegate = objc::define_class("AppDelegate", Some(responder), false);
    objc::add_method(
        app_delegate,
        "application:didFinishLaunchingWithOptions:",
        did_finish,
    );
    objc::add_method(
        app_delegate,
        "application:configurationForConnectingSceneSession:options:",
        configuration,
    );
    let scene_delegate = objc::define_class("SceneDelegate", Some(responder), false);
    objc::add_method(
        scene_delegate,
        "scene:willConnectToSession:options:",
        will_connect,
    );
    let vc = objc::define_class(
        "ViewController",
        objc::class_named("UIViewController"),
        false,
    );
    objc::add_method(vc, "viewDidLoad", view_did_load);

    let mut m = HostOnly::default();
    let name = foundation::string("AppDelegate");
    let result = call(&mut m, "_UIApplicationMain", &[0, 0, 0, name]);
    assert_eq!(result, Err(Trap::Exit(0)));

    let frames = frames.lock().unwrap();
    let frame = &frames[0];
    let window = &frame.windows[0];
    assert_eq!(window.class, "UIWindow");
    let root = &window.subviews[0];
    assert_eq!(root.class, "UIView");
    assert_eq!(root.frame.width, 402.0);
    let label = &root.subviews[0];
    assert_eq!(label.class, "UILabel");
    assert_eq!(label.text.as_deref(), Some("Hello, world"));
    assert_eq!(label.frame, root.frame);

    let DrawOp::Fill { color, .. } = &frame.ops[0] else {
        panic!("expected a fill: {:?}", frame.ops)
    };
    assert_eq!(color.r, 1.0);
    let DrawOp::Text { glyphs, .. } = &frame.ops[1] else {
        panic!("expected text: {:?}", frame.ops)
    };
    assert_eq!(glyphs.len(), "Hello, world".len());
    let mid = (glyphs[0].x + glyphs.last().unwrap().x) / 2.0;
    assert!((mid - 201.0).abs() < 20.0, "text is not centred: {mid}");
    assert!(
        (glyphs[0].y - 437.0).abs() < 20.0,
        "baseline is not centred: {}",
        glyphs[0].y
    );
}

/// A label in a stack view that gets new text (a reused top site cell in
/// Firefox) is laid out at the new text's width, not the old one's.
fn stack_follows_new_label_text(m: &mut dyn Machine) -> Result<()> {
    let stack = objc::send(m, objc::class_named("UIStackView").unwrap(), "alloc", &[])?;
    let stack = objc::send_f(m, stack, "initWithFrame:", &[], &[0.0, 0.0, 80.5, 14.33])?;
    objc::send(m, stack, "setAxis:", &[1])?;
    // UIStackViewAlignmentCenter.
    objc::send(m, stack, "setAlignment:", &[3])?;
    let label = objc::send(m, objc::class_named("UILabel").unwrap(), "new", &[])?;
    objc::send(m, label, "setText:", &[foundation::string("Amazon")])?;
    objc::send(m, stack, "addArrangedSubview:", &[label])?;
    objc::send(m, stack, "layoutIfNeeded", &[])?;
    objc::send(m, label, "frame", &[])?;
    let short = m.d(2);
    objc::send(m, label, "setText:", &[foundation::string("Facebook")])?;
    objc::send(m, stack, "layoutIfNeeded", &[])?;
    objc::send(m, label, "intrinsicContentSize", &[])?;
    let wanted = m.d(0);
    objc::send(m, label, "frame", &[])?;
    assert!(wanted > short, "{wanted} > {short}");
    assert_eq!(m.d(2), wanted);
    for o in [label, stack] {
        objc::release(m, o)?;
    }
    Ok(())
}

/// A gradient layer set as a view's layer mask fades what the view draws
/// by the gradient's opacity: Firefox's tab tray selector fades its
/// labels out at both ends.
fn gradient_layer_masks_a_view(m: &mut dyn Machine, scene: objc::Id) -> Result<()> {
    let window = objc::send(m, objc::class_named("UIWindow").unwrap(), "alloc", &[])?;
    let window = objc::send(m, window, "initWithWindowScene:", &[scene])?;
    let view = objc::send(m, objc::class_named("UIView").unwrap(), "alloc", &[])?;
    let view = objc::send_f(m, view, "initWithFrame:", &[], &[16.0, 727.0, 370.0, 45.0])?;
    objc::send(m, window, "addSubview:", &[view])?;
    let color = objc::class_named("UIColor").unwrap();
    let clear = objc::send(m, color, "clearColor", &[])?;
    let black = objc::send(m, color, "blackColor", &[])?;
    let (clear, black) = (
        objc::send(m, clear, "CGColor", &[])?,
        objc::send(m, black, "CGColor", &[])?,
    );
    let mask = objc::send(
        m,
        objc::class_named("CAGradientLayer").unwrap(),
        "layer",
        &[],
    )?;
    objc::send_f(m, mask, "setFrame:", &[], &[0.0, 0.0, 370.0, 45.0])?;
    let colors = foundation::collections::array(&[clear, black, black, clear]);
    objc::send(m, mask, "setColors:", &[colors])?;
    let number = objc::class_named("NSNumber").unwrap();
    let mut locations = Vec::new();
    for t in [0.0, 0.05, 0.95, 1.0] {
        locations.push(objc::send_f(m, number, "numberWithDouble:", &[], &[t])?);
    }
    let locations = foundation::collections::array(&locations);
    objc::send(m, mask, "setLocations:", &[locations])?;
    objc::send_f(m, mask, "setStartPoint:", &[], &[0.0, 0.5])?;
    objc::send_f(m, mask, "setEndPoint:", &[], &[1.0, 0.5])?;
    let layer = objc::send(m, view, "layer", &[])?;
    objc::send(m, layer, "setMask:", &[mask])?;
    objc::send(m, window, "setHidden:", &[0])?;
    let ops = cerise_runtime::uikit::app::current_frame().ops;
    objc::send(m, window, "setHidden:", &[1])?;
    let masks: Vec<_> = ops
        .iter()
        .filter_map(|op| match op {
            DrawOp::PushGradientMask {
                rect,
                start,
                end,
                stops,
            } => Some((*rect, start.x, end.x, stops.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(masks.len(), 1, "{masks:?}");
    let (rect, x0, x1, stops) = &masks[0];
    assert_eq!(*rect, Rect::new(16.0, 727.0, 370.0, 45.0));
    assert_eq!((*x0, *x1), (16.0, 386.0));
    let alphas: Vec<f64> = stops.iter().map(|s| s.1).collect();
    assert_eq!(alphas, [0.0, 1.0, 1.0, 0.0]);
    // The scene lets go of the window before it goes.
    objc::send(m, window, "setWindowScene:", &[0])?;
    for o in [view, window] {
        objc::release(m, o)?;
    }
    Ok(())
}

static BOX_LAYOUTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn box_layout(_m: &mut dyn Machine) -> Result<()> {
    BOX_LAYOUTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

/// Adding a view's front-most subview to it again lays the view out
/// again, as in UIKit.
fn readding_subview_lays_out(m: &mut dyn Machine) -> Result<()> {
    let cls = objc::define_class("LayoutBox", objc::class_named("UIView"), false);
    objc::add_method(cls, "layoutSubviews", box_layout);
    let b = objc::send(m, cls, "new", &[])?;
    let sub = objc::send(m, objc::class_named("UIView").unwrap(), "new", &[])?;
    objc::send(m, b, "addSubview:", &[sub])?;
    objc::send(m, b, "layoutIfNeeded", &[])?;
    let count = || BOX_LAYOUTS.load(std::sync::atomic::Ordering::Relaxed);
    let first = count();
    assert!(first >= 1);
    objc::send(m, b, "layoutIfNeeded", &[])?;
    assert_eq!(count(), first);
    objc::send(m, b, "addSubview:", &[sub])?;
    objc::send(m, b, "layoutIfNeeded", &[])?;
    assert_eq!(count(), first + 1);
    objc::release(m, sub)?;
    objc::release(m, b)
}

/// The OS's fonts and symbols, from Pomme.
struct PommeSystem;

impl cerise_runtime::system::System for PommeSystem {
    fn read(&self, path: &str) -> Option<&'static [u8]> {
        pomme_system::System::default().read(path)
    }
    fn list(&self, dir: &str) -> Vec<String> {
        pomme_system::System::default().list(dir)
    }
}
