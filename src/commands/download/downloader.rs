use crate::colors::error;
use crate::commands::download::options::builder::OptionsBuilder;
/// Async YouTube audio/video downloader built on top of yt-dlp.
use crate::commands::download::{
    config::DownloadConfig, options::reader::ConfigReader, params::DownloadParams,
    parser::UrlParser,
};
use futures::stream::{self, StreamExt};
use pyo3::prelude::*;
use std::sync::Arc;
use tokio::sync::Semaphore;

pub struct Download<'a> {
    params: &'a DownloadParams,
    config: DownloadConfig<'a>,
    reader: ConfigReader,
}

impl<'a> Download<'a> {
    pub fn new(params: &'a DownloadParams) -> Self {
        let config = DownloadConfig::new(params);
        config.save_config();

        let applied = config.apply_config();
        let reader = ConfigReader::new(applied);

        Self {
            params,
            config,
            reader,
        }
    }

    pub async fn download_all(&self) {
        let j = self.reader.int_opt("jobs", self.params.jobs);
        let sem = Arc::new(Semaphore::new(j));
        let urls = UrlParser::new(
            self.params.urls,
            self.reader.bool_opt("quiet", self.params.quiet),
        )
        .parse();

        let mut tasks = stream::iter(urls)
            .map(|url| {
                let sem = sem.clone();
                async move {
                    let _permit = sem.acquire().await.unwrap();
                    self.download_url(url).await
                }
            })
            .buffer_unordered(j);
    }

    async fn download_url(&self, url: String) {
        //tokio::task::spawn_blocking().await.unwrap();
    }

    pub fn sync_download(&self, url: String) {
        Python::attach(|py| {
            let opts = OptionsBuilder::new(self.params, &self.config).build();
            let Ok(yt_dlp) = py.import("yt_dlp") else {
                panic!("{}", error("Failed to find yt_dlp"));
            };
            let Ok(ydl_class) = yt_dlp.getattr("YoutubeDL") else {
                panic!("{}", error("Failed to find YoutubeDL"))
            };
            let ydl = ydl_class.call1((opts.into(),));
            //ydl.call_method1("download", (vec![url],))?;
        })
    }
}
