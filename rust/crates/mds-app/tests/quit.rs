//! What macOS gets as the answer when it wants the application to end (⌘Q, the Dock, a log out).
#![cfg(target_os = "macos")]

use egui::{ViewportCommand, ViewportId};
use mds_app::editor::Editor;
use mds_app::quit;
use mds_app::ui::Ctx;
use objc2::runtime::{AnyObject, ClassBuilder};
use objc2::{class, msg_send, sel};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn an_end_with_unsaved_edits_closes_the_window_instead() {
    let window = egui::Context::default();
    let woken = Arc::new(AtomicUsize::new(0));
    let count = woken.clone();
    window.set_request_repaint_callback(move |_| {
        count.fetch_add(1, Ordering::Relaxed);
    });
    let mut editor = Editor::empty();
    let mut status = String::new();
    // One pass, and what it tells the window to do.
    let mut pass = |modified| {
        editor.modified = modified;
        let mut output = window.run_logic(&egui::RawInput::default(), |egui| {
            quit::asks(&Ctx {
                editor: &mut editor,
                now_ms: 0,
                egui: Some(egui.clone()),
                viewport: None,
                status: &mut status,
            });
        });
        let commands = output.viewport_commands.remove(&ViewportId::ROOT);
        commands.unwrap_or_default()
    };

    // Like winit's delegate: without an answer.
    let class = ClassBuilder::new(c"QuitTestDelegate", class!(NSObject)).unwrap();
    let class = class.register();
    let delegate: *mut AnyObject = unsafe { msg_send![class, new] };
    let answers = || -> bool {
        unsafe { msg_send![delegate, respondsToSelector: sel!(applicationShouldTerminate:)] }
    };
    assert!(!answers());
    quit::answer(class, &window);
    assert!(answers());
    let end = || -> usize {
        let app = std::ptr::null_mut::<AnyObject>();
        unsafe { msg_send![delegate, applicationShouldTerminate: app] }
    };

    // Nothing to lose: it ends, and the window has nothing to do.
    assert_eq!(pass(false), []);
    assert_eq!(end(), 1, "NSTerminateNow");
    assert_eq!(pass(false), []);

    // Unsaved: the window wakes up, even a hidden one, and closes, which asks.
    assert_eq!(pass(true), []);
    let before = woken.load(Ordering::Relaxed);
    assert_eq!(end(), 0, "NSTerminateCancel");
    assert!(woken.load(Ordering::Relaxed) > before);
    assert_eq!(pass(true), [ViewportCommand::Close]);

    // Saved in the meantime.
    assert_eq!(pass(false), []);
    assert_eq!(end(), 1);
}
