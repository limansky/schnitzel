use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    rc::Rc,
};

use globset::Glob;

use crate::{
    Result,
    SchnitzelError::CompileError,
    item::{Content, Item},
    rule::Rule,
};

pub struct Env<'r> {
    pub root: PathBuf,
    pub(crate) sources: HashMap<PathBuf, &'r Rule>,
    store: RefCell<HashMap<PathBuf, Rc<Item>>>,
    in_progress: RefCell<HashSet<PathBuf>>,
}

impl<'r> Env<'r> {
    pub fn new(path: impl Into<PathBuf>, rules: &'r [Rule], paths: Vec<PathBuf>) -> Self {
        let root = path.into();
        let sources = paths
            .into_iter()
            .filter_map(|p| {
                let id = p.strip_prefix(&root).ok()?.to_path_buf();
                rules.iter().find(|r| r.matches(&id)).map(|r| (id, r))
            })
            .collect();
        Self {
            root,
            sources,
            store: RefCell::default(),
            in_progress: RefCell::default(),
        }
    }

    pub fn load(&self, path: &Path) -> Result<Rc<Item>> {
        let cached = self.store.borrow().get(path).cloned();
        if let Some(item) = cached {
            return Ok(item);
        }

        let rule = self
            .sources
            .get(path)
            .ok_or_else(|| CompileError(format!("Unknown path: {}", path.display())))?;

        if !self.in_progress.borrow_mut().insert(path.to_path_buf()) {
            return Err(CompileError(format!(
                "Circular dependency: {}",
                path.display()
            )));
        }

        let i = Item::new(path, Content::NotLoaded(self.root.join(path)));

        let result = rule.compiler.compile(i, self);
        self.in_progress.borrow_mut().remove(path);
        let item = Rc::new(result?);

        self.store
            .borrow_mut()
            .insert(path.to_path_buf(), item.clone());

        Ok(item)
    }

    pub fn load_all(&self, pattern: &str) -> Result<Vec<Rc<Item>>> {
        let glob = Glob::new(pattern)?.compile_matcher();
        let mut paths: Vec<&PathBuf> = self.sources.keys().filter(|p| glob.is_match(p)).collect();
        paths.sort();
        paths.into_iter().map(|p| self.load(p)).collect()
    }
}
