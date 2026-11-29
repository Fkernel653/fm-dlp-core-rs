use std::{any::Any, collections::HashMap};

/// A dynamically-typed option map used to assemble yt-dlp arguments.
pub struct Opts {
    map: HashMap<String, Box<dyn Any>>,
}

impl Default for Opts {
    fn default() -> Self {
        Self {
            map: HashMap::new(),
        }
    }
}

impl Opts {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a value under `k`, replacing any previous value.
    pub fn set_opts<V: Any>(&mut self, k: &str, v: V) {
        self.map.insert(k.to_string(), Box::new(v));
    }

    /// Returns a mutable reference to the value under `k`, inserting
    /// `f()` if absent.
    ///
    /// Panics if the stored value is not of type `T`.
    pub fn get_or_insert_with<T: Any>(&mut self, k: &str, f: impl FnOnce() -> T) -> &mut T {
        self.map
            .entry(k.to_string())
            .or_insert_with(|| Box::new(f()))
            .downcast_mut::<T>()
            .expect("type mismatch in Opts::get_or_insert_with")
    }
}
