use super::sync_download::SyncDownloader;
use crate::{
    colors::error,
    commands::{
        config::error::ConfigError,
        download::{options::reader::ConfigReader, params::DownloadParams, parser::UrlParser},
    },
};
use futures::stream::{self, StreamExt};
use std::sync::Arc;
use tokio::sync::Semaphore;

pub struct AsyncDownloader<'a> {
    params: &'a DownloadParams,
    sync: SyncDownloader<'a>,
    url_list: Vec<String>,
}

impl<'a> AsyncDownloader<'a> {
    pub fn new(params: &'a DownloadParams) -> Result<Self, ConfigError> {
        let sync = SyncDownloader::new(params)?;

        let applied = sync.config.apply_config()?;
        let reader = ConfigReader::new(applied);

        let quiet = reader.bool_opt("quiet", params.quiet);
        let urls = UrlParser::new(params.urls, quiet).parse();

        let url_list = if reader.bool_opt("playlist", params.playlist) {
            Self::expand(&sync, &urls)
        } else {
            urls
        };

        Ok(Self {
            params,
            sync,
            url_list,
        })
    }

    fn expand(sync: &SyncDownloader<'a>, urls: &[String]) -> Vec<String> {
        let mut out = Vec::new();
        for url in urls {
            out.extend(sync.extract_urls(url));
        }
        out
    }

    pub async fn download_all(&self) {
        let applied = match self.sync.config.apply_config() {
            Ok(a) => a,
            Err(e) => {
                eprintln!("{}", error(&format!("Failed to apply config: {e}")));
                return;
            }
        };
        let reader = ConfigReader::new(applied);
        let jobs = reader.int_opt("jobs", self.params.jobs).max(1) as usize;

        if self.url_list.is_empty() {
            eprintln!("{}", error("No URLs provided"));
            return;
        }

        let sem = Arc::new(Semaphore::new(jobs));

        let mut tasks = stream::iter(self.url_list.iter())
            .map(|url| {
                let sem = Arc::clone(&sem);
                let sync = &self.sync;
                async move {
                    let _permit = sem.acquire_owned().await.ok()?;

                    let result = tokio::task::block_in_place(|| sync.sync_download(url));

                    match result {
                        Ok(()) => Some(()),
                        Err(e) => {
                            eprintln!("{e}");
                            None
                        }
                    }
                }
            })
            .buffer_unordered(jobs);

        while let Some(result) = tasks.next().await {
            let _ = result;
        }
    }
}

pub async fn run_downloader(params: &DownloadParams) -> Result<(), ConfigError> {
    let dl = AsyncDownloader::new(params)?;
    dl.download_all().await;
    Ok(())
}
