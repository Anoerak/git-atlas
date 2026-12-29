//! The GitHub account dialog: the sign-in form while signed out, the account while signed in.

mod account_page;
mod sign_in_page;

pub use account_page::AccountPage;

use std::cell::RefCell;

use adw::prelude::*;
use gtk::glib;

use super::session::{self, State};
use crate::i18n::tr;

thread_local! {
    static OPEN: RefCell<Option<glib::WeakRef<adw::Dialog>>> = const { RefCell::new(None) };
}

/// Opens the dialog over `parent`; a dialog that is already open stays the only one.
pub fn present(parent: &impl IsA<gtk::Widget>) {
    if OPEN.with(|open| open.borrow().as_ref().and_then(glib::WeakRef::upgrade)).is_some() {
        return;
    }
    let session = session::shared();
    let (sign_in, account) = (sign_in_page::SignInPage::new(&session), account_page::AccountPage::new(&session));
    let stack = gtk::Stack::builder().transition_type(gtk::StackTransitionType::Crossfade).vhomogeneous(false).build();
    stack.add_named(sign_in.widget(), Some("sign-in"));
    stack.add_named(account.widget(), Some("account"));
    let content = adw::ToolbarView::new();
    content.add_top_bar(&adw::HeaderBar::new());
    content.set_content(Some(&stack));

    let show = move |state: &State| match state {
        State::SignedIn(signed_in) => {
            sign_in.forget_token();
            account.show(signed_in);
            stack.set_visible_child_name("account");
            account.focus();
        }
        other => {
            sign_in.show(other);
            stack.set_visible_child_name("sign-in");
        }
    };
    show(&session.state());
    // The listener holds the pages until the dialog closes.
    let id = session.connect(show);
    let dialog = adw::Dialog::builder()
        .title(tr("Account"))
        .content_width(440)
        .follows_content_size(true)
        .child(&content)
        .build();
    dialog.connect_closed(move |_| session.disconnect(id));
    OPEN.with(|open| *open.borrow_mut() = Some(dialog.downgrade()));
    dialog.present(Some(parent));
}
