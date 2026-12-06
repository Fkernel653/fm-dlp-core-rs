use super::{
    config::DownloadConfig,
    options::reader::ConfigReader,
    options::{builder::OptionsBuilder, opts::Opts},
    params::DownloadParams,
    parser::UrlParser,
};
use crate::{colors::error, config::error::ConfigError};
use futures::stream::{self, StreamExt};
use pyo3::{IntoPyObjectExt, Py, prelude::*, types::PyDict};
use std::sync::Arc;
use tokio::sync::Semaphore;

pub struct Download<'a> {
    params: &'a DownloadParams,
    config: DownloadConfig<'a>,
    reader: ConfigReader,
}

impl<'a> Download<'a> {
    pub fn new(params: &'a DownloadParams) -> Result<Self, ConfigError> {
        let config = DownloadConfig::new(params)?;
        config.save_config()?;

        let applied = config.apply_config()?;
        let reader = ConfigReader::new(applied);

        Ok(Self {
            params,
            config,
            reader,
        })
    }

    /// Downloads all URLs concurrently.
    ///
    /// Options are built once, then each URL is downloaded on a blocking
    /// thread (yt-dlp is synchronous and holds the GIL).
    pub async fn download_all(&self) {
        let jobs = self.reader.int_opt("jobs", self.params.jobs).max(1) as usize;

        let quiet = self.reader.bool_opt("quiet", self.params.quiet);
        let urls = UrlParser::new(self.params.urls, quiet).parse();

        // Build options once — they are immutable for the whole run.
        let opts = match OptionsBuilder::new(self.params, &self.config) {
            Ok(builder) => match builder.build() {
                Ok(o) => o,
                Err(e) => {
                    eprintln!("{}", error(&format!("Failed to build yt-dlp options: {e}")));
                    return;
                }
            },
            Err(e) => {
                eprintln!(
                    "{}",
                    error(&format!("Failed to load config for yt-dlp options: {e}"))
                );
                return;
            }
        };

        let sem = Arc::new(Semaphore::new(jobs));

        let mut tasks = stream::iter(urls)
            .map(|url| {
                let sem = Arc::clone(&sem);
                let opts = opts.clone();
                async move {
                    // Acquire permit; if the semaphore is closed, skip.
                    let _permit = sem.acquire_owned().await.ok()?;

                    // yt-dlp is blocking + GIL-bound → run on a blocking thread.
                    let joined =
                        tokio::task::spawn_blocking(move || download_blocking(opts, url)).await;

                    match joined {
                        Ok(Ok(())) => Some(()),
                        Ok(Err(e)) => {
                            eprintln!("yt-dlp error: {e}");
                            None
                        }
                        Err(e) => {
                            eprintln!("task join error: {e}");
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

    /// Synchronous single-URL download (kept for API compatibility).
    pub fn sync_download(
        &self,
        url: String,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let opts = OptionsBuilder::new(self.params, &self.config)?.build()?;
        download_blocking(opts, url)?;
        Ok(())
    }
}

/// Runs a single yt-dlp download. Free function so it can be used from
/// `spawn_blocking` without borrowing `Download`.
fn download_blocking(opts: Opts, url: String) -> PyResult<()> {
    Python::attach(|py| {
        let py_opts = opts_to_py(py, opts)?;
        let ydl = py
            .import("yt_dlp")?
            .getattr("YoutubeDL")?
            .call1((py_opts,))?;
        ydl.call_method1("download", (vec![url],))?;
        Ok(())
    })
}

/// Converts `Opts` into a Python `dict`.
fn opts_to_py(py: Python<'_>, opts: Opts) -> PyResult<Py<PyAny>> {
    let dict = PyDict::new(py);
    for (k, v) in opts.into_map() {
        dict.set_item(k, value_to_py(py, &v)?)?;
    }
    Ok(dict.into_any().unbind())
}

/// Recursively converts a `serde_json::Value` into a Python object.
///
/// If the `pythonize` crate is available, replace this with
/// `pythonize::pythonize(py, &value)`.
fn value_to_py(py: Python<'_>, v: &serde_json::Value) -> PyResult<Py<PyAny>> {
    use pyo3::types::PyList;
    use serde_json::Value;

    match v {
        Value::Null => Ok(py.None()),
        Value::Bool(b) => b.into_py_any(py),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(i.into_pyobject(py)?.into_any().unbind())
            } else if let Some(u) = n.as_u64() {
                Ok(u.into_pyobject(py)?.into_any().unbind())
            } else {
                Ok(n.as_f64()
                    .unwrap_or(0.0)
                    .into_pyobject(py)?
                    .into_any()
                    .unbind())
            }
        }
        Value::String(s) => Ok(s.into_pyobject(py)?.into_any().unbind()),
        Value::Array(arr) => {
            let list = PyList::empty(py);
            for item in arr {
                list.append(value_to_py(py, item)?)?;
            }
            Ok(list.into_any().unbind())
        }
        Value::Object(map) => {
            let dict = PyDict::new(py);
            for (k, val) in map {
                dict.set_item(k, value_to_py(py, val)?)?;
            }
            Ok(dict.into_any().unbind())
        }
    }
}
