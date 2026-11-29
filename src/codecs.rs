//! Codec and container constants for media processing.
//!
//! Lists supported audio codecs, video containers, and the mapping from a
//! video container to its default audio extension.

/// Supported audio codecs.
pub const AUDIO_CODECS: [&str; 8] = ["mp3", "aac", "alac", "m4a", "wav", "flac", "vorbis", "opus"];
/// Supported video containers.
pub const VIDEO_CONTAINERS: [&str; 6] = ["avi", "flv", "mp4", "mov", "mkv", "webm"];
/// Mapping from video container to its default audio extension.
pub const CONTAINER_AUDIO_MAP: [(&str, &str); 6] = [
    ("avi", "mp3"),
    ("flv", "aac"),
    ("mp4", "m4a"),
    ("mov", "m4a"),
    ("mkv", "opus"),
    ("webm", "opus"),
];

/// Returns the default audio extension for a video container.
pub fn container_audio(container: &str) -> Option<&'static str> {
    CONTAINER_AUDIO_MAP
        .iter()
        .find(|(k, _)| *k == container)
        .map(|(_, v)| *v)
}

/// Returns all supported audio codecs as owned strings.
pub fn get_audio_codecs() -> Vec<String> {
    AUDIO_CODECS.iter().map(|s| s.to_string()).collect()
}

/// Returns all supported video containers as owned strings.
pub fn get_video_containers() -> Vec<String> {
    VIDEO_CONTAINERS.iter().map(|s| s.to_string()).collect()
}
