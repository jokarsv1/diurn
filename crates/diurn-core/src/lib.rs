//! `diurn-core` — Pure, local-first calendar engine (MIT).
//!
//! Zero UI coupling; shared across macOS, Windows, Linux, and future mobile targets.

pub mod ai;
pub mod db;
pub mod models;
pub mod nlp;
pub mod sync;
pub mod tasks;
pub mod time;
pub mod video;
pub mod weather;

pub use db::CalendarStore;
pub use models::*;
