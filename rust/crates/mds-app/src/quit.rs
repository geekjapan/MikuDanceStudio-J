//! ⌘Q, 「終了」 in the Dock and logging out of macOS ask the application to end, not its window, and
//! winit has no answer to that, so it would end with the unsaved edits. This is the answer: what
//! the close button does. The window then puts the question (`ui::file::Closing`).

use crate::ui::file::{on_close, Close};
use crate::ui::Ctx;
use objc2::ffi::class_addMethod;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{class, msg_send, sel};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// `NSApplicationTerminateReply`.
const CANCEL: usize = 0;
const NOW: usize = 1;

static WINDOW: OnceLock<egui::Context> = OnceLock::new();
static ASKS: AtomicBool = AtomicBool::new(false);

/// Each pass notes whether closing the window would ask something. Only then is an end put off, so
/// that nothing else stops a log out.
pub fn asks(ctx: &Ctx) {
    ASKS.store(on_close(ctx, false) != Close::Quit, Ordering::Relaxed);
}

/// Answers for the application of this process, whose delegate winit has set.
pub fn install(window: &egui::Context) {
    // SAFETY: eframe creates its windows on the main thread, and these are the types of
    // `sharedApplication`, `delegate` and `setDelegate:`.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        let delegate: *mut AnyObject = msg_send![app, delegate];
        if let Some(delegate) = delegate.as_ref() {
            answer(delegate.class(), window);
            // AppKit looks at what a delegate answers when it is set.
            let () = msg_send![app, setDelegate: delegate];
        }
    }
}

/// Gives the delegates of `class` the answer: `window` closes when there is something to ask.
pub fn answer(class: &AnyClass, window: &egui::Context) {
    WINDOW.get_or_init(|| window.clone());
    let answer: extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject) -> usize = should_terminate;
    // SAFETY: the types are those of the method: it returns an `NSUInteger` and takes an object.
    // A class that has the method already keeps its own.
    unsafe {
        class_addMethod(
            std::ptr::from_ref(class).cast_mut(),
            sel!(applicationShouldTerminate:),
            std::mem::transmute::<
                extern "C-unwind" fn(&AnyObject, Sel, *mut AnyObject) -> usize,
                Imp,
            >(answer),
            c"Q@:@".as_ptr(),
        );
    }
}

extern "C-unwind" fn should_terminate(_: &AnyObject, _: Sel, _: *mut AnyObject) -> usize {
    match WINDOW.get() {
        Some(window) if ASKS.load(Ordering::Relaxed) => {
            window.send_viewport_cmd(egui::ViewportCommand::Close);
            CANCEL
        }
        _ => NOW,
    }
}
