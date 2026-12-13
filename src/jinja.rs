use std::{fs, path::PathBuf};

use minijinja::{Environment, Value};

use crate::{Result, SchnitzelError, compiler::Compiler, env::Env, item::Item};

pub fn apply_template(template_path: impl Into<PathBuf>) -> impl Compiler + 'static {
    let path = template_path.into();
    move |item: Item, env: &Env| -> Result<Item> {
        let template = fs::read_to_string(env.root.join(&path))?;
        let jinja = Environment::new();
        let tmp = jinja.template_from_str(&template)?;
        let item = item.text()?;
        let mut ctx = item.metadata.clone();
        item.map_text(|s| {
            ctx.insert("body".to_string(), Value::from_safe_string(s));
            Ok(tmp.render(ctx)?)
        })
    }
}

impl From<minijinja::Error> for SchnitzelError {
    fn from(value: minijinja::Error) -> Self {
        Self::CompileError(format!("Failed to compile template: {}", value))
    }
}
