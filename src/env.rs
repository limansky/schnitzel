use std::path::PathBuf;

pub struct Env {
    pub root: PathBuf,
}

impl Env {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { root: path.into() }
    }
}
