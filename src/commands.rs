//! Command modules for the YouTube Music/Video downloader and searcher.
//!
//! This package contains the core command implementations that handle:
//! - Downloading audio/video content from YouTube and YouTube Music
//! - Searching for tracks, videos, albums, and playlists
//! - Configuration management for download preferences
//!
//! Modules:
//! - `config`: Configuration management for fm-dlp using persistent TOML storage.
//! - `download`: Downloader module for extracting audio and video from 1000+ sites.
//! - `search`: Search across YouTube and YouTube Music with formatted results.

pub mod config;
pub mod download;
pub mod search;
