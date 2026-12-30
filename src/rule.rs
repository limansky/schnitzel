use std::{
    fs,
    path::{Path, PathBuf},
};

use globset::{Glob, GlobMatcher};

use crate::{
    Result, SchnitzelError,
    compiler::{Compiler, copy},
    env::Env,
    item::{Content, Item},
    route::{Route, no_route},
};

pub struct Rule {
    pattern: GlobMatcher,
    pub(crate) route: Box<dyn Route>,
    pub(crate) compiler: Box<dyn Compiler>,
}

impl Rule {
    pub fn new(pattern: &str) -> Result<Self> {
        let glob = Glob::new(pattern)?;
        Ok(Rule {
            pattern: glob.compile_matcher(),
            route: Box::new(no_route()),
            compiler: Box::new(copy),
        })
    }

    pub fn route(mut self, r: impl Route + 'static) -> Self {
        self.route = Box::new(r);
        self
    }

    pub fn compile(mut self, c: impl Compiler + 'static) -> Self {
        self.compiler = Box::new(c);
        self
    }

    pub fn matches(&self, path: &Path) -> bool {
        self.pattern.is_match(path)
    }
}

#[derive(Default)]
pub struct Rules {
    rules: Vec<Rule>,
}

impl Rules {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn matches(mut self, pattern: &str, wrap: impl FnOnce(Rule) -> Rule) -> Result<Self> {
        self.rules.push(wrap(Rule::new(pattern)?));
        Ok(self)
    }

    pub fn run(&self, src: &Path, dst: &Path) -> Result<()> {
        fs::create_dir_all(dst)?;
        let cdst = dst.canonicalize()?;
        let srcs = walk(src, &cdst)?;
        let env = Env::new(src, &self.rules, srcs);

        for (p, r) in &env.sources {
            if let Some(out) = r.route.route(p) {
                let item = env.load(p)?;
                write(&item, &dst.join(out))?;
            }
        }

        Ok(())
    }
}

fn write(item: &Item, out: &Path) -> Result<()> {
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }

    match item.content {
        Content::Text(ref s) => fs::write(out, s)?,
        Content::Binary(ref b) => fs::write(out, b)?,
        Content::NotLoaded(ref source) => {
            fs::copy(source, out)?;
        }
        Content::Jinja(_) => {
            return Err(SchnitzelError::RouteError(format!(
                "Template {} can't be written",
                item.path.display()
            )));
        }
    }
    Ok(())
}

fn walk(path: &Path, skip: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(path)? {
        let file_path = entry?.path();
        if file_path.is_dir() {
            if file_path.canonicalize()? != skip {
                files.append(&mut walk(&file_path, skip)?);
            }
        } else {
            files.push(file_path);
        }
    }
    Ok(files)
}
