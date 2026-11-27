pub const AUDIO_CODECS: [&str; 8] = ["mp3", "aac", "alac", "m4a", "wav", "flac", "vorbis", "opus"];
pub const VIDEO_CONTAINERS: [&str; 6] = ["avi", "flv", "mp4", "mov", "mkv", "webm"];
pub const CONTAINER_AUDIO_MAP: [(&str, &str); 6] = [
    ("avi", "mp3"),
    ("flv", "aac"),
    ("mp4", "m4a"),
    ("mov", "m4a"),
    ("mkv", "opus"),
    ("webm", "opus"),
];

pub fn container_audio(container: &str) -> Option<&'static str> {
    CONTAINER_AUDIO_MAP
        .iter()
        .find(|(k, _)| *k == container)
        .map(|(_, v)| *v)
}

pub fn get_audio_codecs() -> Vec<String> {
    AUDIO_CODECS.iter().map(|s| s.to_string()).collect()
}

pub fn get_video_containers() -> Vec<String> {
    VIDEO_CONTAINERS.iter().map(|s| s.to_string()).collect()
}
