use serde_json::Value;
use std::collections::HashMap;

/// A dynamically-typed option map used to assemble yt-dlp arguments.
///
/// Values are stored as `serde_json::Value` so they can be:
/// - merged safely without downcast panics,
/// - converted to Python objects for `yt_dlp.YoutubeDL`,
/// - serialized for logging/debugging.
#[derive(Debug, Clone, Default)]
pub struct Opts {
    map: HashMap<String, Value>,
}

impl Opts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a value under `k`, replacing any previous value.
    pub fn set_opts<V: Into<Value>>(&mut self, k: &str, v: V) {
        self.map.insert(k.to_string(), v.into());
    }

    /// Returns a mutable reference to the value under `k`, inserting
    /// `f()` if absent.
    pub fn get_or_insert_with(&mut self, k: &str, f: impl FnOnce() -> Value) -> &mut Value {
        self.map.entry(k.to_string()).or_insert_with(f)
    }

    /// Returns the value under `k`, if present.
    pub fn get(&self, k: &str) -> Option<&Value> {
        self.map.get(k)
    }

    /// Consumes `self`, returning the underlying map.
    pub fn into_map(self) -> HashMap<String, Value> {
        self.map
    }

    /// Borrows the underlying map.
    pub fn as_map(&self) -> &HashMap<String, Value> {
        &self.map
    }

    /// Returns a mutable reference to the `postprocessors` array,
    /// creating it (or replacing a non-array value) if needed.
    pub fn postprocessors_mut(&mut self) -> &mut Vec<Value> {
        match self
            .map
            .entry("postprocessors".to_string())
            .or_insert_with(|| Value::Array(Vec::new()))
        {
            Value::Array(v) => v,
            slot => {
                *slot = Value::Array(Vec::new());
                match slot {
                    Value::Array(v) => v,
                    _ => unreachable!(),
                }
            }
        }
    }
}

impl From<Opts> for HashMap<String, Value> {
    fn from(opts: Opts) -> Self {
        opts.map
    }
}

impl FromIterator<(String, Value)> for Opts {
    fn from_iter<I: IntoIterator<Item = (String, Value)>>(iter: I) -> Self {
        Self {
            map: iter.into_iter().collect(),
        }
    }
}
