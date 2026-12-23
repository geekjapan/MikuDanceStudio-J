//! The agent interface without the editor: what an operation accepts, how it fails, how a
//! request comes in, and how a client reaches a running window.

pub mod args;
pub mod child;
pub mod endpoint;
pub mod error;
pub mod mcp;
pub mod net;
pub mod rpc;
pub mod spec;
