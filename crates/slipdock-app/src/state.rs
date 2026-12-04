//! The one piece of state every screen shares.
//!
//! GPUI concept: **Global**. A global is a single value of a type, stored in
//! the application itself. Any code that has an `App` (or a `Context`, which
//! derefs to `App`) can read it with `cx.global::<Core>()`. We keep the
//! core's `Context` there: config folder, settings, where to look for tools,
//! and the keychain.

use std::rc::Rc;

use gpui_kit::{App, Global, SystemNotification};
use slipdock_core::job;
use slipdock_core::report::Notice;

/// The log level of every dump and load the app starts: mydumper's and
/// myloader's most detailed one ("info"). The app has no choice of level:
/// a full log is always written beside the dump, and the Dumps screen
/// shows it. (The command line tool still takes `--log-level`.)
///
/// "Show command" puts it on the command line as `--verbose` instead; the
/// core's `job::preview_dump` and `job::preview_load` say why.
pub const LOG_LEVEL: Option<u8> = Some(3);

/// The server of a profile as its label shows it (`user@host:port`), read
/// from the profile's file. Asked for when a profile is chosen, not at every
/// draw. `None` when the file cannot be read; the form then says why.
pub fn server_of(profile: &str, cx: &App) -> Option<String> {
    core(cx)
        .profile(profile)
        .ok()
        .map(|profile| profile.target())
}

pub struct Core(pub job::Context);

impl Global for Core {}

/// A copy of the core context. Cheap, and a copy can be moved to a
/// background thread, which a reference into the app cannot.
pub fn core(cx: &App) -> job::Context {
    cx.global::<Core>().0.clone()
}

/// Shows a desktop notification when a run ends. `main` sets the real one
/// ([`Notifier::system`]); tests set none, or one that records the notices.
#[derive(Clone)]
pub struct Notifier(pub Rc<ShowNotice>);

pub type ShowNotice = dyn Fn(&Notice, &App);

impl Global for Notifier {}

impl Notifier {
    /// The system's own notifications, under the app's name and icon.
    ///
    /// macOS shows them only for the app started from its bundle
    /// (`Slipdock.app`); a build run from `target/` shows none. The first
    /// one asks the user for permission.
    pub fn system() -> Notifier {
        Notifier(Rc::new(|notice, cx| {
            cx.show_system_notification(SystemNotification {
                // One tag: a new notice replaces the last one.
                tag: "run".into(),
                title: notice.title.clone().into(),
                body: notice.body.clone().into(),
                actions: Vec::new(),
            })
        }))
    }
}

pub fn notify(notice: &Notice, cx: &App) {
    if let Some(notifier) = cx.try_global::<Notifier>() {
        (notifier.0.clone())(notice, cx);
    }
}
