//! The MikuDanceStudio application: an editor window on an `mds-doc` document, and the headless
//! frame dump.
//!
//! * [`editor`]: the open document, and the meshes, physics world, view camera and playback
//!   cursor derived from it; one pump per window pass, as the C++ `FrameDriver` runs
//!   `PlaybackCatchup` and `PhysicsFrame`.
//! * `edit`: what the window and an agent do to a scene in the same way.
//! * [`transact`]: an edit by an agent on that document, apart from the person's selection and
//!   frame, whole or not at all.
//! * [`file`]: reading and writing PMM files through the document, and the
//!   unsaved-changes prompts (`src/window/command_impl.cpp`, `src/window/wndproc.cpp`).
//! * [`actions`]: the action table, keyed by the ids of `tools/ui_inventory/inventory.tsv`.
//! * [`ui`]: one file per inventory area, with the contract the UI slices follow.
//! * [`viewport`]: the window's picture, drawn by `mds-render` into a texture that egui shows.
//! * [`scene`]: the meshes, accessories and picture of a document, and the frame and stage that
//!   draw it in a physics state.
//! * [`playback`]: the play, stop and loop timing of `src/app/playback_catchup.cpp`,
//!   `src/app/playback_state.cpp` and the play button (`src/window/command_frame_edit.cpp`).
//! * [`navigation`]: the camera-mode viewport input of `src/app/pump_navigation.cpp`, the
//!   wheel (`src/window/ui_scroll_mouse.cpp`) and the view buttons 402 to 407.
//! * [`dump`]: `--frame-dump`, the twin of the C++ `--mds-frame-dump`.
//! * [`record`]: recording to an uncompressed AVI or a PNG sequence (menu 223), the frame-step
//!   loop of `src/app/avi_record_start.cpp` and `src/app/playback_catchup.cpp`.
//! * [`mme`]: the effects of the embedded MMEffect: the `.emm` beside the PMM and the frame drawn
//!   through `mds-mmert`.
//! * [`audio`]: the WAV played along with playback and frame moves (`src/media/wave_audio.cpp`,
//!   `src/app/subsystem_init.cpp`), out through cpal with the `audio` feature.
//! * [`agent`]: `--agent`, the editor for programs: the command line, MCP and the API.

pub mod actions;
pub mod agent;
pub mod audio;
mod camera_track;
pub mod dump;
mod edit;
pub mod editor;
pub mod file;
pub mod mme;
pub mod navigation;
pub mod playback;
#[cfg(target_os = "macos")]
pub mod quit;
pub mod record;
pub mod revision;
pub mod scene;
pub mod script;
pub mod transact;
pub mod ui;
pub mod viewport;
