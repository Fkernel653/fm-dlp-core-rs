use fm_dlp_core_rs::colors::error;
use fm_dlp_core_rs::commands::download::{downloader::Download, params::DownloadParams};

#[tokio::main]
async fn main() {
    let params = &DownloadParams {
        urls: ("https://music.youtube.com/watch?v=DVDiOMoW0wU"),
        codec: (Option::None),
        container: (Option::None),
        kbps: (128),
        quality: (Option::None),
        jobs: (1),
        quiet: (false),
        keep: (false),
        save_config: (false),
        use_saving: (false),
        color: (true),
        only_video: (false),
        metadata: (true),
        subtitles: (false),
        embed_subs: (false),
        auto_subs: (false),
        subtitle_langs: (vec![]),
        path: (Option::None),
        ffmpeg_path: (Option::None),
        config_file: (Option::None),
        cookies: (Option::None),
        remote: (Option::None),
        ytdlp_args: (Option::None),
    };
    let downloader = Download::new(params);

    match downloader {
        Ok(downloader) => downloader.download_all().await,
        Err(e) => panic!("{}", error(&e.to_string())),
    }
}
