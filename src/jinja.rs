use std::path::PathBuf;

use minijinja::{Environment, Value};

use crate::{
    Result, SchnitzelError,
    compiler::Compiler,
    env::Env,
    item::{Content, Item},
};

pub fn apply_template(template_path: impl Into<PathBuf>) -> impl Compiler + 'static {
    let path = template_path.into();
    move |item: Item, env: &Env| -> Result<Item> {
        let template_item = env.load(&path)?;
        let Content::Jinja(template) = &template_item.content else {
            return Err(SchnitzelError::CompileError(format!(
                "Expected template in path {} (use `template` compiler)",
                path.display()
            )));
        };
        let jinja = Environment::new();
        let tmp = jinja.template_from_str(template)?;
        let item = item.text()?;
        let mut ctx = item.metadata.clone();
        item.map_text(|s| {
            ctx.insert("body".to_string(), Value::from_safe_string(s));
            Ok(tmp.render(ctx)?)
        })
    }
}

pub fn template(item: Item, _: &Env) -> Result<Item> {
    let path = item.path.clone();
    item.text()?.map_text_content(|s| {
        let jinja = Environment::new();
        jinja
            .template_from_str(&s)
            .map_err(|e| SchnitzelError::CompileError(format!("{}: {e}", path.display())))?;
        Ok(Content::Jinja(s))
    })
}

impl From<minijinja::Error> for SchnitzelError {
    fn from(value: minijinja::Error) -> Self {
        Self::CompileError(format!("Failed to compile template: {}", value))
    }
}
