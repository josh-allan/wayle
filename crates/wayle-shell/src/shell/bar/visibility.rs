//! Bar show/hide that waits for open popovers.
//!
//! Hiding the bar unmaps its surface, which takes any open dropdown or tray
//! menu with it. A hide that arrives while one is open (e.g. from an external
//! autohide script once the cursor moves down into the menu) is deferred until
//! the popover closes.

use std::{cell::Cell, rc::Rc, time::Duration};

use gtk::prelude::*;
use relm4::gtk::{self, glib};

const POPOVER_POLL: Duration = Duration::from_millis(200);

#[derive(Debug, PartialEq, Eq)]
enum DeferredHide {
    Hide,
    Wait,
    Cancel,
}

fn deferred_hide_step(wants_visible: bool, popover_open: bool) -> DeferredHide {
    match (wants_visible, popover_open) {
        (true, _) => DeferredHide::Cancel,
        (false, true) => DeferredHide::Wait,
        (false, false) => DeferredHide::Hide,
    }
}

fn has_open_popover(widget: &gtk::Widget) -> bool {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if (current.is::<gtk::Popover>() && current.is_visible()) || has_open_popover(&current) {
            return true;
        }
        child = current.next_sibling();
    }
    false
}

/// Shows or hides `root`, deferring a hide while one of its popovers is open.
/// `wants_visible` holds the latest request so a pending hide is dropped when
/// a show arrives first.
pub(super) fn set_bar_visible(root: &gtk::Window, show: bool, wants_visible: &Rc<Cell<bool>>) {
    wants_visible.set(show);
    if show || !has_open_popover(root.upcast_ref()) {
        root.set_visible(show);
        return;
    }

    let root = root.clone();
    let wants_visible = Rc::clone(wants_visible);
    glib::timeout_add_local(POPOVER_POLL, move || {
        match deferred_hide_step(wants_visible.get(), has_open_popover(root.upcast_ref())) {
            DeferredHide::Wait => glib::ControlFlow::Continue,
            DeferredHide::Hide => {
                root.set_visible(false);
                glib::ControlFlow::Break
            }
            DeferredHide::Cancel => glib::ControlFlow::Break,
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_once_no_popover_is_open() {
        assert_eq!(deferred_hide_step(false, false), DeferredHide::Hide);
    }

    #[test]
    fn waits_while_a_popover_is_open() {
        assert_eq!(deferred_hide_step(false, true), DeferredHide::Wait);
    }

    #[test]
    fn cancels_when_the_bar_was_shown_again() {
        assert_eq!(deferred_hide_step(true, true), DeferredHide::Cancel);
        assert_eq!(deferred_hide_step(true, false), DeferredHide::Cancel);
    }
}
