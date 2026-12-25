//! What only an open window has. `tests/live` opens one.

use super::Elsewhere;

const SET: &str = "tests/live/window.rs: every_part_of_the_window_can_be_set";
const SCROLL: &str = "tests/live/window.rs: the_timeline_goes_where_it_is_told";
const SPACE: &str = "tests/live/window.rs: the_space_of_the_gizmo_is_that_of_the_mode";
const APP: &str = "tests/live/window.rs: the_language_and_the_folders_are_those_of_the_program";

const fn window(row: &'static str, why: &'static str) -> Elsewhere {
    Elsewhere {
        row,
        op: "window.set",
        why,
    }
}

const fn app(row: &'static str) -> Elsewhere {
    Elsewhere {
        row,
        op: "app.set",
        why: APP,
    }
}

pub const ELSEWHERE: &[Elsewhere] = &[
    window("", SET),
    window("ctl:427", SCROLL),
    window("ctl:428", SCROLL),
    window("ctl:429", SCROLL),
    window("mouse:timeline-margin-click", SET),
    window("key:L", SPACE),
    window("mouse:tool-coordinate-cycle", SPACE),
    window("menu:280", SET),
    window("menu:281", SET),
    window("menu:290", SET),
    window("key:Alt+Enter", SET),
    window("key:Esc@fullscreen", SET),
    window("mouse:sidebar-resize", SET),
    window("ctl:502", SET),
    window("ctl:503", SET),
    window("ctl:528", SET),
    window("ctl:529", SET),
    window("ctl:453", SET),
    window("ctl:454", SET),
    window("ctl:469", SET),
    window("ctl:470", SET),
    window("ctl:488", SET),
    window("ctl:489", SET),
    window("ctl:566", SET),
    window("ctl:567", SET),
    app(""),
    app("menu:301"),
    app("menu:260"),
];
