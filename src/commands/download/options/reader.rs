use toml::{Value, map::Map};

pub struct ConfigReader {
    applied: Map<String, Value>,
}

impl ConfigReader {
    pub fn new(applied: Map<String, Value>) -> Self {
        Self { applied }
    }

    pub fn bool_opt(&self, key: &str, default: bool) -> bool {
        self.applied
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(default)
    }

    pub fn int_opt(&self, key: &str, default: usize) -> usize {
        self.applied
            .get(key)
            .and_then(Value::as_integer)
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(default)
    }

    pub fn str_opt(&self, key: &str) -> Option<String> {
        self.applied
            .get(key)
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    pub fn str_or(&self, key: &str, default: &str) -> String {
        self.str_opt(key).unwrap_or_else(|| default.to_owned())
    }
}
