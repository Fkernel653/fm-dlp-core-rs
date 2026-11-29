//! yt-dlp options assembly.
//!
//! Splits option building into focused pieces:
//! - `builder`: orchestrates the full assembly (`OptionsBuilder`).
//! - `extras`: cookies and subtitles.
//! - `media`: format and postprocessor selection.
//! - `opts`: dynamically-typed option map (`Opts`).
//! - `reader`: typed accessors over the resolved TOML config.

pub mod builder;
pub mod extras;
pub mod media;
pub mod opts;
pub mod reader;
