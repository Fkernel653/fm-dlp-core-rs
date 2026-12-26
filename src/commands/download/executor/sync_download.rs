use crate::commands::{
    config::error::ConfigError,
    download::{
        config::DownloadConfig,
        options::{builder::OptionsBuilder, opts::Opts},
        params::DownloadParams,
    },
};
use pyo3::{IntoPyObjectExt, Py, prelude::*, types::PyDict};

/// Synchronous single-URL download layer built on top of yt-dlp.
///
/// Blocking parts of the download lifecycle: option building, playlist
/// expansion, and the synchronous download call. Driven from async code
/// via `tokio::task::spawn_blocking` by `AsyncDownloader`.
pub struct SyncDownloader<'a> {
    pub params: &'a DownloadParams,
    pub config: DownloadConfig<'a>,
    pub opts: Opts,
}

impl<'a> SyncDownloader<'a> {
    pub fn new(params: &'a DownloadParams) -> Result<Self, ConfigError> {
        let config = DownloadConfig::new(params)?;
        config.save_config()?;

        let opts = OptionsBuilder::new(params, &config)?.build().map_err(|e| {
            ConfigError::ParamsConversion(format!("Failed to build yt-dlp options: {e}"))
        })?;

        Ok(Self {
            params,
            config,
            opts,
        })
    }

    fn get_yt_dlp(&self, opts: Opts) -> PyResult<Py<PyAny>> {
        Python::attach(|py| -> PyResult<Py<PyAny>> {
            let py_opts = opts_to_py(py, opts)?;
            let ydl = py
                .import("yt_dlp")?
                .getattr("YoutubeDL")?
                .call1((py_opts,))?;
            Ok(ydl.unbind())
        })
    }

    /// Extract individual video URLs from a playlist URL.
    pub fn extract_urls(&self, url: &str) -> Vec<String> {
        let mut opts = Opts::new();
        opts.set_opts("quiet", true);
        opts.set_opts("no_warnings", true);
        opts.set_opts("extract_flat", "in_playlist");
        opts.set_opts("skip_download", true);

        let ydl = self.get_yt_dlp(opts);

        let result = match ydl {
            Ok(ydl) => Python::attach(|py| -> PyResult<Vec<String>> {
                let ydl = ydl.bind(py);

                let info = ydl.call_method1("extract_info", (url, false))?;

                if info.is_none() {
                    return Ok(vec![url.to_string()]);
                }

                let entries = info.getattr("get")?.call1(("entries",))?;
                if entries.is_none() {
                    return Ok(vec![url.to_string()]);
                }

                let mut urls: Vec<String> = Vec::new();
                for e in entries.try_iter()? {
                    let e = e?;
                    if e.is_none() {
                        continue;
                    }
                    if let Ok(u) = e.getattr("get").and_then(|g| g.call1(("url",))) {
                        if !u.is_none() {
                            urls.push(u.extract::<String>()?);
                            continue;
                        }
                    }
                    if let Ok(id) = e.getattr("get").and_then(|g| g.call1(("id",))) {
                        if !id.is_none() {
                            let id: String = id.extract()?;
                            urls.push(format!("https://youtu.be/{id}"));
                        }
                    }
                }

                if urls.is_empty() {
                    Ok(vec![url.to_string()])
                } else {
                    Ok(urls)
                }
            }),
            Err(_) => Ok(vec![url.to_string()]),
        };

        result.unwrap_or_else(|_| vec![url.to_string()])
    }

    /// Download the URL synchronously using configured yt-dlp options.
    pub fn sync_download(&self, url: &str) -> PyResult<()> {
        let ydl = self.get_yt_dlp(self.opts.clone())?;
        let url = url.to_string();

        Python::attach(|py| {
            let ydl = ydl.bind(py);
            ydl.call_method1("download", (vec![url],))?;
            Ok(())
        })
    }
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
