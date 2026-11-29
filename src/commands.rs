//! Command modules for the YouTube Music/Video downloader and searcher.
//!
//! This package contains the core command implementations that handle:
//! - Downloading audio/video content from YouTube and YouTube Music
//! - Searching for tracks, videos, albums, and playlists
//! - Configuration management for download preferences
//!
//! Modules:
//! - `download`: Core download functionality with concurrent downloads
//!   and format conversion.
//! - `search`: Search across YouTube and YouTube Music with formatted results.

pub mod download;
pub mod search;
