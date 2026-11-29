//! Downloader module for extracting audio and video from YouTube/YouTube Music.
//!
//! This module provides the core download functionality with support for:
//! - Audio extraction in various formats (mp3, m4a, flac, wav, opus, etc.)
//! - Video downloading with quality selection
//! - Concurrent downloads with configurable job count
//! - Metadata embedding (tags and thumbnails)
//! - Persistent configuration for download preferences
//! - Cookie-based authentication for private/age-restricted content
//!
//! Types:
//! - `Download`: Main async downloader with context manager support.
//! - `DownloadConfig`: Configuration container for download settings.
//! - `DownloadParams`: Data container for all download configuration parameters.
//! - `OptionsBuilder`: yt-dlp options builder with format/quality handling.
//! - `UrlParser`: Parses single URLs or bulk imports from text files.

pub mod config;
pub mod downloader;
pub mod options;
pub mod params;
pub mod parser;
