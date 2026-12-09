//! UISearchBar: a search field, with an optional Cancel button, that tells
//! its delegate as its text changes, when Search is pressed and when
//! Cancel is tapped. Its field is a `UISearchTextField`
//! (`searchTextField`), whose delegate is the bar, as in UIKit.
//!
//! Sources: Apple's public UISearchBar, UISearchBarDelegate and
//! UISearchTextField documentation
//! (developer.apple.com/documentation/uikit/uisearchbar) for the API and
//! its behaviour. The bar's default height (56pt) and its field's (36pt)
//! are UIKit's long-standing sizes.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, ret, ret_bool, ret_size, view};
use crate::foundation::{self, props};
use crate::graphics::{Color, Rect, Size};
use crate::objc::{self, Id};

/// The bar's height.
pub(crate) const HEIGHT: f64 = 56.0;
/// The field's height, and its inset from the bar's sides.
const FIELD_HEIGHT: f64 = 36.0;
const FIELD_INSET: f64 = 8.0;
/// The space the field's magnifying glass takes before its text.
pub(crate) const ICON_SPACE: f64 = 30.0;
/// The same in a navigation bar's search field.
pub(crate) const BAR_ICON_SPACE: f64 = 40.0;
/// Space between the field and the Cancel button.
const CANCEL_SPACING: f64 = 8.0;
/// `UIControlEventEditingChanged`, `UIControlEventTouchUpInside`.
const EDITING_CHANGED: u64 = 1 << 17;
const TOUCH_UP_INSIDE: u64 = 1 << 6;
/// `UISearchBarIconSearch`.
const ICON_SEARCH: u64 = 0;

/// The bar's field, made on first use and kept as its subview.
fn field(m: &mut dyn Machine, bar: Id) -> Result<Id> {
    let existing = props::get(bar, "_searchField");
    if existing != 0 {
        return Ok(existing);
    }
    let cls = objc::class_named("UISearchTextField").unwrap_or(0);
    let f = objc::send(m, cls, "alloc", &[])?;
    let f = objc::send_f(m, f, "initWithFrame:", &[], &[0.0, 0.0, 0.0, FIELD_HEIGHT])?;
    props::set_object(m, bar, "_searchField", f)?;
    objc::release(m, f)?;
    // The bar hears the field: as its delegate, and for each edit.
    props::set_raw(f, "delegate", bar);
    // UITextFieldViewModeWhileEditing: the clear button shows as you type.
    props::set_raw(f, "clearButtonMode", 1);
    props::set_raw(f, "returnKeyType", 6); // UIReturnKeySearch
    let action = objc::sel("_ceriseSearchTextChanged:");
    objc::send(
        m,
        f,
        "addTarget:action:forControlEvents:",
        &[bar, action, EDITING_CHANGED],
    )?;
    view::add_subview(m, bar, f)?;
    layout(m, bar)?;
    Ok(f)
}

/// Shows or hides the Cancel button.
fn set_shows_cancel(m: &mut dyn Machine, bar: Id, shows: bool) -> Result<()> {
    props::set_raw(bar, "showsCancelButton", shows as u64);
    let mut button = props::get(bar, "_cancelButton");
    if shows && button == 0 {
        let cls = objc::class_named("UIButton").unwrap_or(0);
        // UIButtonTypeSystem.
        button = objc::send(m, cls, "buttonWithType:", &[1])?;
        let title = foundation::string("Cancel");
        objc::send(m, button, "setTitle:forState:", &[title, 0])?;
        let action = objc::sel("_ceriseSearchCancel:");
        objc::send(
            m,
            button,
            "addTarget:action:forControlEvents:",
            &[bar, action, TOUCH_UP_INSIDE],
        )?;
        props::set_object(m, bar, "_cancelButton", button)?;
        view::add_subview(m, bar, button)?;
    }
    if button != 0 {
        objc::send(m, button, "setHidden:", &[(!shows) as u64])?;
    }
    layout(m, bar)
}

/// Places the field, centred in the bar, and the Cancel button after it.
fn layout(m: &mut dyn Machine, bar: Id) -> Result<()> {
    let f = props::get(bar, "_searchField");
    if f == 0 {
        return Ok(());
    }
    let frame = view::view(bar, |v| v.frame);
    let button = props::get(bar, "_cancelButton");
    if props::get(bar, "_inNavigationBar") != 0 {
        // In the navigation bar the field is the bar's glass capsule, and
        // the bar's close button stands in for Cancel.
        if button != 0 {
            view::view(button, |v| v.hidden = true);
        }
        return view::set_frame(m, f, Rect::new(0.0, 0.0, frame.width, frame.height));
    }
    if button != 0 {
        let shows = props::get(bar, "showsCancelButton") != 0;
        view::view(button, |v| v.hidden = !shows);
    }
    let mut right = frame.width - FIELD_INSET;
    if button != 0 && props::get(bar, "showsCancelButton") != 0 {
        objc::send(m, button, "sizeToFit", &[])?;
        let size = view::view(button, |v| v.frame);
        let x = right - size.width;
        let y = ((frame.height - size.height) / 2.0).max(0.0);
        view::set_frame(m, button, Rect::new(x, y, size.width, size.height))?;
        right = x - CANCEL_SPACING;
    }
    let y = ((frame.height - FIELD_HEIGHT) / 2.0).max(0.0);
    let width = (right - FIELD_INSET).max(0.0);
    view::set_frame(m, f, Rect::new(FIELD_INSET, y, width, FIELD_HEIGHT))
}

/// Sends `sel` to the bar's delegate with the bar, if it implements it.
fn tell(m: &mut dyn Machine, bar: Id, sel: &str, extra: &[u64]) -> Result<Option<u64>> {
    let delegate = props::get(bar, "delegate");
    if delegate == 0 {
        return Ok(None);
    }
    let mut args = vec![bar];
    args.extend_from_slice(extra);
    objc::send_if_responds(m, delegate, sel, &args)
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let text_field = objc::class_named("UITextField").expect("UITextField first");
    let search_field = objc::class_named("UISearchTextField")
        .unwrap_or_else(|| define_class("UISearchTextField", Some(text_field), true));
    props::objects(search_field, &["tokens", "_searchIcon"]);
    props::scalars(
        search_field,
        &[("allowsDeletingTokens", 1), ("allowsCopyingTokens", 1)],
    );
    im(search_field, "tokens", |m| {
        let v = props::get(m.x(0), "tokens");
        let v = if v == 0 {
            foundation::collections::array(&[])
        } else {
            v
        };
        ret(m, v)
    });

    let uiview = objc::class_named("UIView").expect("UIView first");
    let bar = objc::class_named("UISearchBar")
        .unwrap_or_else(|| define_class("UISearchBar", Some(uiview), true));
    props::scalars(
        bar,
        &[
            ("delegate", 0),
            ("showsCancelButton", 0),
            ("showsBookmarkButton", 0),
            ("showsSearchResultsButton", 0),
            ("showsScopeBar", 0),
            ("searchResultsButtonSelected", 0),
            ("selectedScopeButtonIndex", 0),
            // UISearchBarStyleDefault, UIBarStyleDefault.
            ("searchBarStyle", 0),
            ("barStyle", 0),
            ("translucent", 1),
            ("lookToDismiss", 0),
        ],
    );
    props::copies(bar, &["prompt", "scopeButtonTitles"]);
    props::objects(
        bar,
        &[
            "barTintColor",
            "backgroundImage",
            "scopeBarBackgroundImage",
            "inputAccessoryView",
            "_searchField",
            "_cancelButton",
        ],
    );
    for (sel, f) in [
        (
            "searchTextField",
            (|m| {
                let obj = m.x(0);
                let f = field(m, obj)?;
                ret(m, f)
            }) as HostFn,
        ),
        ("text", |m| {
            let obj = m.x(0);
            let f = field(m, obj)?;
            let t = objc::send(m, f, "text", &[])?;
            ret(m, t)
        }),
        ("setText:", |m| {
            let (obj, t) = (m.x(0), m.x(2));
            let f = field(m, obj)?;
            objc::send(m, f, "setText:", &[t]).map(drop)
        }),
        ("placeholder", |m| {
            let obj = m.x(0);
            let f = field(m, obj)?;
            let t = objc::send(m, f, "placeholder", &[])?;
            ret(m, t)
        }),
        ("setPlaceholder:", |m| {
            let (obj, t) = (m.x(0), m.x(2));
            let f = field(m, obj)?;
            objc::send(m, f, "setPlaceholder:", &[t]).map(drop)
        }),
        ("setShowsCancelButton:", |m| {
            let (obj, shows) = (m.x(0), bool_arg(m, 2));
            set_shows_cancel(m, obj, shows)
        }),
        ("setShowsCancelButton:animated:", |m| {
            let (obj, shows) = (m.x(0), bool_arg(m, 2));
            set_shows_cancel(m, obj, shows)
        }),
        ("setShowsScope:animated:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "showsScopeBar", bool_arg(m, 2) as u64);
            Ok(())
        }),
        ("setImage:forSearchBarIcon:state:", |m| {
            let (obj, image, icon) = (m.x(0), m.x(2), m.x(3));
            if icon == ICON_SEARCH {
                let f = field(m, obj)?;
                props::set_object(m, f, "_searchIcon", image)?;
            }
            Ok(())
        }),
        ("imageForSearchBarIcon:state:", |m| {
            let (obj, icon) = (m.x(0), m.x(2));
            let v = if icon == ICON_SEARCH {
                let f = field(m, obj)?;
                props::get(f, "_searchIcon")
            } else {
                0
            };
            ret(m, v)
        }),
        ("setPositionAdjustment:forSearchBarIcon:", |_| Ok(())),
        ("setSearchFieldBackgroundImage:forState:", |_| Ok(())),
        ("setBackgroundImage:forBarPosition:barMetrics:", |m| {
            let (obj, image) = (m.x(0), m.x(2));
            props::set_object(m, obj, "backgroundImage", image)
        }),
        ("setScopeBarButtonTitleTextAttributes:forState:", |_| Ok(())),
        ("isFirstResponder", |m| {
            let obj = m.x(0);
            let f = field(m, obj)?;
            let v = objc::send(m, f, "isFirstResponder", &[])?;
            ret(m, v)
        }),
        ("canBecomeFirstResponder", |m| ret_bool(m, true)),
        ("becomeFirstResponder", |m| {
            let obj = m.x(0);
            let f = field(m, obj)?;
            let v = objc::send(m, f, "becomeFirstResponder", &[])?;
            ret(m, v)
        }),
        ("resignFirstResponder", |m| {
            let obj = m.x(0);
            let f = field(m, obj)?;
            let v = objc::send(m, f, "resignFirstResponder", &[])?;
            ret(m, v)
        }),
        ("layoutSubviews", |m| {
            let obj = m.x(0);
            layout(m, obj)
        }),
        ("intrinsicContentSize", |m| {
            // UIViewNoIntrinsicMetric across.
            ret_size(
                m,
                Size {
                    width: -1.0,
                    height: HEIGHT,
                },
            )
        }),
        ("sizeThatFits:", |m| {
            let width = view::view(m.x(0), |v| v.frame.width);
            ret_size(
                m,
                Size {
                    width,
                    height: HEIGHT,
                },
            )
        }),
        // The field's delegate methods, passed on to the bar's delegate.
        ("textFieldShouldBeginEditing:", |m| {
            let obj = m.x(0);
            let v = tell(m, obj, "searchBarShouldBeginEditing:", &[])?;
            ret_bool(m, v.is_none_or(|v| v & 0xff != 0))
        }),
        ("textFieldDidBeginEditing:", |m| {
            let obj = m.x(0);
            tell(m, obj, "searchBarTextDidBeginEditing:", &[]).map(drop)
        }),
        ("textFieldShouldEndEditing:", |m| {
            let obj = m.x(0);
            let v = tell(m, obj, "searchBarShouldEndEditing:", &[])?;
            ret_bool(m, v.is_none_or(|v| v & 0xff != 0))
        }),
        ("textFieldDidEndEditing:", |m| {
            let obj = m.x(0);
            tell(m, obj, "searchBarTextDidEndEditing:", &[]).map(drop)
        }),
        (
            "textField:shouldChangeCharactersInRange:replacementString:",
            |m| {
                let (obj, at, len, with) = (m.x(0), m.x(3), m.x(4), m.x(5));
                let v = tell(
                    m,
                    obj,
                    "searchBar:shouldChangeTextInRange:replacementText:",
                    &[at, len, with],
                )?;
                ret_bool(m, v.is_none_or(|v| v & 0xff != 0))
            },
        ),
        // Return is the Search button: the bar's delegate hears it, and
        // the field keeps editing.
        ("textFieldShouldReturn:", |m| {
            let obj = m.x(0);
            tell(m, obj, "searchBarSearchButtonClicked:", &[])?;
            ret_bool(m, false)
        }),
        ("textFieldShouldClear:", |m| ret_bool(m, true)),
        ("_ceriseSearchTextChanged:", |m| {
            let obj = m.x(0);
            let f = field(m, obj)?;
            let text = objc::send(m, f, "text", &[])?;
            tell(m, obj, "searchBar:textDidChange:", &[text]).map(drop)
        }),
        ("_ceriseSearchCancel:", |m| {
            let obj = m.x(0);
            tell(m, obj, "searchBarCancelButtonClicked:", &[]).map(drop)
        }),
    ] {
        im(bar, sel, f);
    }
    // UITextInputTraits: the bar's are its field's.
    for name in [
        "returnKeyType",
        "keyboardType",
        "keyboardAppearance",
        "autocapitalizationType",
        "autocorrectionType",
        "spellCheckingType",
        "smartQuotesType",
        "smartDashesType",
        "smartInsertDeleteType",
        "enablesReturnKeyAutomatically",
    ] {
        let setter = format!("set{}{}:", name[..1].to_uppercase(), &name[1..]);
        let getter: HostFn = match name {
            "returnKeyType" => |m| forward_get(m, "returnKeyType"),
            "keyboardType" => |m| forward_get(m, "keyboardType"),
            "keyboardAppearance" => |m| forward_get(m, "keyboardAppearance"),
            "autocapitalizationType" => |m| forward_get(m, "autocapitalizationType"),
            "autocorrectionType" => |m| forward_get(m, "autocorrectionType"),
            "spellCheckingType" => |m| forward_get(m, "spellCheckingType"),
            "smartQuotesType" => |m| forward_get(m, "smartQuotesType"),
            "smartDashesType" => |m| forward_get(m, "smartDashesType"),
            "smartInsertDeleteType" => |m| forward_get(m, "smartInsertDeleteType"),
            _ => |m| forward_get(m, "enablesReturnKeyAutomatically"),
        };
        let set: HostFn = match name {
            "returnKeyType" => |m| forward_set(m, "returnKeyType"),
            "keyboardType" => |m| forward_set(m, "keyboardType"),
            "keyboardAppearance" => |m| forward_set(m, "keyboardAppearance"),
            "autocapitalizationType" => |m| forward_set(m, "autocapitalizationType"),
            "autocorrectionType" => |m| forward_set(m, "autocorrectionType"),
            "spellCheckingType" => |m| forward_set(m, "spellCheckingType"),
            "smartQuotesType" => |m| forward_set(m, "smartQuotesType"),
            "smartDashesType" => |m| forward_set(m, "smartDashesType"),
            "smartInsertDeleteType" => |m| forward_set(m, "smartInsertDeleteType"),
            _ => |m| forward_set(m, "enablesReturnKeyAutomatically"),
        };
        im(bar, name, getter);
        im(bar, &setter, set);
    }
}

fn forward_get(m: &mut dyn Machine, name: &str) -> Result<()> {
    let obj = m.x(0);
    let f = field(m, obj)?;
    ret(m, props::get(f, name))
}

fn forward_set(m: &mut dyn Machine, name: &str) -> Result<()> {
    let (obj, v) = (m.x(0), m.x(2));
    let f = field(m, obj)?;
    props::set_raw(f, name, v);
    Ok(())
}

/// The search field's capsule: UIKit's tertiary system fill
/// (118,118,128 at 12%).
pub(crate) fn field_fill() -> Color {
    Color::rgba(118.0 / 255.0, 118.0 / 255.0, 128.0 / 255.0, 0.12)
}

/// Activates or dismisses a search controller, telling its delegate and
/// results updater as UIKit does. Active, the navigation item that holds
/// it shows its search bar in the navigation bar (navbar.rs), and the
/// bar's field takes the keyboard.
fn set_active(m: &mut dyn Machine, obj: Id, on: bool) -> Result<()> {
    if (props::get(obj, "isActive") != 0) == on {
        return Ok(());
    }
    let delegate = props::get(obj, "delegate");
    let (will, did) = if on {
        (
            "willPresentSearchController:",
            "didPresentSearchController:",
        )
    } else {
        (
            "willDismissSearchController:",
            "didDismissSearchController:",
        )
    };
    if delegate != 0 {
        objc::send_if_responds(m, delegate, will, &[obj])?;
    }
    props::set_raw(obj, "isActive", on as u64);
    let item = props::get(obj, "_navigationItem");
    let bar = if item == 0 {
        0
    } else {
        props::get(item, "_navigationBar")
    };
    if bar != 0 {
        objc::send(m, bar, "setNeedsLayout", &[])?;
        objc::send(m, bar, "layoutIfNeeded", &[])?;
    }
    let sb = objc::send(m, obj, "searchBar", &[])?;
    if on {
        if bar != 0 {
            objc::send(m, sb, "becomeFirstResponder", &[])?;
        }
        let updater = props::get(obj, "searchResultsUpdater");
        if updater != 0 {
            objc::send_if_responds(
                m,
                updater,
                "updateSearchResultsForSearchController:",
                &[obj],
            )?;
        }
    } else {
        objc::send(m, sb, "resignFirstResponder", &[])?;
    }
    if delegate != 0 {
        objc::send_if_responds(m, delegate, did, &[obj])?;
    }
    Ok(())
}

/// `UISearchController`: its search bar (made on first use) and the
/// settings apps give it. Its results controller isn't presented; a
/// navigation item that holds one shows its field in the bar only while
/// it is active.
pub(crate) fn setup_controller() {
    use objc::add_method as im;
    let Some(vc) = objc::class_named("UIViewController") else {
        return;
    };
    let cls = objc::class_named("UISearchController")
        .unwrap_or_else(|| objc::define_class("UISearchController", Some(vc), true));
    props::objects(cls, &["_searchResultsController", "_searchBar"]);
    props::scalars(
        cls,
        &[
            // Weak, like UIKit's.
            ("searchResultsUpdater", 0),
            ("delegate", 0),
            ("isActive", 0),
            ("obscuresBackgroundDuringPresentation", 1),
            ("dimsBackgroundDuringPresentation", 1),
            ("hidesNavigationBarDuringPresentation", 1),
            ("automaticallyShowsCancelButton", 1),
            ("automaticallyShowsSearchResultsController", 1),
            ("showsSearchResultsController", 0),
            ("automaticallyShowsScopeBar", 1),
            ("scopeBarActivation", 0),
            ("ignoresSearchSuggestionsForSearchBarPlacementStacked", 0),
        ],
    );
    props::copies(cls, &["searchSuggestions"]);
    for (sel, f) in [
        (
            "initWithSearchResultsController:",
            (|m: &mut dyn Machine| {
                let (obj, results) = (m.x(0), m.x(2));
                // UIViewController's own initializer.
                let vc = objc::class_named("UIViewController").unwrap_or(0);
                let obj = objc::send_super(m, obj, vc, "initWithNibName:bundle:", &[0, 0], &[])?;
                if obj != 0 {
                    props::set_object(m, obj, "_searchResultsController", results)?;
                }
                ret(m, obj)
            }) as HostFn,
        ),
        ("searchResultsController", |m| {
            let v = props::get(m.x(0), "_searchResultsController");
            ret(m, v)
        }),
        ("searchBar", |m| {
            let obj = m.x(0);
            let mut bar = props::get(obj, "_searchBar");
            if bar == 0 {
                let cls = objc::class_named("UISearchBar").unwrap_or(0);
                bar = objc::send(m, cls, "alloc", &[])?;
                bar = objc::send_f(m, bar, "initWithFrame:", &[], &[0.0, 0.0, 0.0, 56.0])?;
                props::set_object(m, obj, "_searchBar", bar)?;
                objc::release(m, bar)?;
            }
            ret(m, bar)
        }),
        ("setActive:", |m| {
            let obj = m.x(0);
            let on = bool_arg(m, 2);
            set_active(m, obj, on)
        }),
        // The integrated search button in the navigation bar.
        ("_ceriseActivateSearch:", |m| {
            let obj = m.x(0);
            set_active(m, obj, true)
        }),
        // The close button an active search shows in the navigation bar:
        // as Cancel, it ends the search.
        ("_ceriseCloseSearch:", |m| {
            let obj = m.x(0);
            let sb = objc::send(m, obj, "searchBar", &[])?;
            tell(m, sb, "searchBarCancelButtonClicked:", &[])?;
            set_active(m, obj, false)
        }),
    ] {
        im(cls, sel, f);
    }
}
