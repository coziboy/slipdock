//! What the Dump and Load screens share between a click on "Show command"
//! or "Start" and its answer: the work runs on a background thread, one
//! click at a time, and an error takes the place of the command on show.
//!
//! The work itself (plan, prepare, preview) is the core's; each screen hands
//! it over as a closure and says what to do with a good result.

use gpui_kit::*;
use slipdock_core::job::CommandPreview;
use slipdock_core::report::Line;

/// The summary and the command on show, or why there is none.
pub type Preview = std::result::Result<(Vec<Line>, String), String>;

#[derive(Default)]
pub struct Flow {
    /// The result of "Show command", or what went wrong.
    pub preview: Option<Preview>,
    /// A command is being prepared. Nothing is drawn for it: preparing takes
    /// a moment too short to read a loader in, so one would only flash. It
    /// keeps a second click from starting the same thing twice.
    busy: bool,
}

/// A screen with a [`Flow`].
pub trait HasFlow: 'static {
    fn flow(&mut self) -> &mut Flow;
}

impl Flow {
    pub fn busy(&self) -> bool {
        self.busy
    }

    /// "Show command": runs `work` in the background and shows what it
    /// gives. The command on show stays until the new one takes its place,
    /// so the page does not jump.
    pub fn show<V: HasFlow>(
        view: &mut V,
        cx: &mut Context<V>,
        work: impl FnOnce() -> slipdock_core::Result<CommandPreview> + Send + 'static,
    ) {
        if !view.flow().begin(false, cx) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { work() }).await;
            let _ = this.update(cx, |view, cx| {
                let flow = view.flow();
                flow.busy = false;
                flow.preview = Some(
                    result
                        .map(|preview| (preview.summary, preview.command))
                        .map_err(|error| error.to_string()),
                );
                cx.notify();
            });
        })
        .detach();
    }

    /// "Start": clears what is on show, runs `work` in the background and
    /// hands a good result to `done`.
    pub fn start<V: HasFlow, T: Send + 'static>(
        view: &mut V,
        cx: &mut Context<V>,
        work: impl FnOnce() -> slipdock_core::Result<T> + Send + 'static,
        done: impl FnOnce(&mut V, T, &mut Context<V>) + 'static,
    ) {
        if !view.flow().begin(true, cx) {
            return;
        }
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { work() }).await;
            let _ = this.update(cx, |view, cx| {
                if let Some(value) = view.flow().finish(result, cx) {
                    done(view, value, cx);
                }
            });
        })
        .detach();
    }

    /// As [`Flow::start`], for a `done` that needs the window, for example
    /// to open a dialog.
    pub fn start_in<V: HasFlow, T: Send + 'static>(
        view: &mut V,
        window: &mut Window,
        cx: &mut Context<V>,
        work: impl FnOnce() -> slipdock_core::Result<T> + Send + 'static,
        done: impl FnOnce(&mut V, T, &mut Window, &mut Context<V>) + 'static,
    ) {
        if !view.flow().begin(true, cx) {
            return;
        }
        cx.spawn_in(window, async move |this, cx| {
            let result = cx.background_executor().spawn(async move { work() }).await;
            let _ = this.update_in(cx, |view, window, cx| {
                if let Some(value) = view.flow().finish(result, cx) {
                    done(view, value, window, cx);
                }
            });
        })
        .detach();
    }

    /// Marks the flow busy; `false` when it already was. `clear` takes the
    /// command on show away.
    fn begin<V: 'static>(&mut self, clear: bool, cx: &mut Context<V>) -> bool {
        if self.busy {
            return false;
        }
        self.busy = true;
        if clear {
            self.preview = None;
            cx.notify();
        }
        true
    }

    /// Ends the busy state. A good result is given back; an error is shown.
    fn finish<V: 'static, T>(
        &mut self,
        result: slipdock_core::Result<T>,
        cx: &mut Context<V>,
    ) -> Option<T> {
        self.busy = false;
        cx.notify();
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.preview = Some(Err(error.to_string()));
                None
            }
        }
    }
}
