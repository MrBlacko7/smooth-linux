//! Moveable windows: left-click, hold, move, release.
//!
//! GTK 4 has no programmatic move on Wayland — the compositor owns
//! toplevel position and only a titlebar drag may ask it to move. So every
//! pop-up window and the bar (when it is a plain window, e.g. on GNOME/mutter
//! where layer-shell is unavailable) gets a slim grab handle set as its
//! titlebar. Pressing and dragging that handle moves the window; releasing
//! drops it. Layer-shell surfaces on wlroots compositors are anchored by the
//! protocol and cannot be moved — there the handle is inert, which is the
//! protocol's behaviour, not a bug.

use gtk::prelude::*;

/// A slim, transparent grab strip. Put it at the top of the window content
/// and pass it to [`make_draggable`].
pub fn grab_handle() -> gtk::Box {
    let h = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    h.add_css_class("drag-handle");
    h.set_size_request(-1, 10);
    h.set_tooltip_text(Some("Drag to move"));
    h
}

/// Make `win` moveable by dragging `handle` (left-button press, move, release).
/// The handle becomes the window's titlebar, which is the only drag source a
/// Wayland compositor honours for undecorated toplevels.
pub fn make_draggable<W: IsA<gtk::Window>>(win: &W, handle: &gtk::Box) {
    win.upcast_ref::<gtk::Window>().set_titlebar(Some(handle));
}
