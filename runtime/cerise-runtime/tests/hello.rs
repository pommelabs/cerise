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
    sheet_geometry(m)?;
    alternate_icons(m)?;
    value_cell_detail_fits(m)?;
    stack_wraps_labels(m)?;
    label_color_over_attributed(m)?;
    navigation_bar_content(m)?;
    cell_labels_return(m)?;
    pattern_color(m)?;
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
    page_view_controller(m)?;
    table_view(m)?;
    table_header_views(m)?;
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

fn rows(m: &mut dyn Machine) -> Result<()> {
    let section = m.x(3);
    m.set_x(0, if section == 0 { 2 } else { 3 });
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
    Ok(())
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
        width: 2,
        height: 1,
        rgba: vec![255, 0, 0, 255, 0, 0, 0, 0],
    };
    let img = cerise_runtime::uikit::image::new_bitmap_image(Rc::new(bitmap), 1.0, None);
    let cls = objc::class_named("UIColor").unwrap();
    let c = objc::send(m, cls, "colorWithPatternImage:", &[img])?;
    let v = cerise_runtime::uikit::style::color_value(c).unwrap();
    assert_eq!((v.r, v.g, v.b, v.a), (1.0, 0.0, 0.0, 0.5));
    objc::release(m, img)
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
    objc::send(m, root_view, "removeFromSuperview", &[])?;
    for o in [nav, child, sheet, root, window] {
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
