use std::{
    fs,
    path::{Path, PathBuf},
};

use globset::{Glob, GlobMatcher};

use crate::{
    Result,
    compiler::{Compiler, copy},
    env::Env,
    item::{Content, Item},
    route::{Route, no_route},
};

pub struct Rule {
    pattern: GlobMatcher,
    route: Box<dyn Route>,
    compiler: Box<dyn Compiler>,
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
        let env = Env::new(src);
        let cdst = dst.canonicalize()?;
        for file in walk(src, &cdst)? {
            let normalized = file.strip_prefix(src).unwrap(); // Shall not fail, cause src is always a prefix
            if let Some(rule) = self.rules.iter().find(|r| r.pattern.is_match(normalized))
                && let Some(out) = rule.route.route(normalized)
            {
                println!("Compile {}", file.display());
                let item = Item {
                    path: normalized.to_path_buf(),
                    content: Content::NotLoaded(file),
                };
                let compiled = rule.compiler.compile(item, &env)?;
                let out = dst.join(out);
                if let Some(parent) = out.parent() {
                    fs::create_dir_all(parent)?;
                }

                match compiled.content {
                    Content::Text(s) => fs::write(out, s)?,
                    Content::Binary(b) => fs::write(out, b)?,
                    Content::NotLoaded(source) => {
                        fs::copy(&source, &out)?;
                    }
                }
            }
        }

        Ok(())
    }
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
