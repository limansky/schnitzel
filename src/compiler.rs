use crate::{Result, env::Env, item::Item};

pub trait Compiler {
    fn compile(&self, item: Item, env: &Env) -> Result<Item>;

    fn then<C: Compiler>(self, next: C) -> Then<Self, C>
    where
        Self: Sized,
    {
        Then(self, next)
    }
}

impl<F> Compiler for F
where
    F: Fn(Item, &Env) -> Result<Item>,
{
    fn compile(&self, item: Item, env: &Env) -> Result<Item> {
        self(item, env)
    }
}

pub struct Then<A, B>(A, B);

impl<A: Compiler, B: Compiler> Compiler for Then<A, B> {
    fn compile(&self, item: Item, env: &Env) -> Result<Item> {
        self.1.compile(self.0.compile(item, env)?, env)
    }
}

pub fn copy(item: Item, _: &Env) -> Result<Item> {
    Ok(item)
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, path::PathBuf};

    use crate::{
        Result, SchnitzelError,
        compiler::Compiler,
        env::Env,
        item::{Content, Item},
    };

    fn capitalize(mut item: Item, _: &Env) -> Result<Item> {
        let content = match item.content {
            Content::Text(s) => Ok(Content::Text(s.to_uppercase())),
            _ => Err(SchnitzelError::CompileError(
                "Cannot capitalize non text content".to_string(),
            )),
        };
        item.content = content?;
        Ok(item)
    }

    fn reverse(mut item: Item, _: &Env) -> Result<Item> {
        item.content = match item.content {
            Content::Text(s) => Content::Text(s.chars().rev().collect()),
            Content::Binary(b) => Content::Binary(b.into_iter().rev().collect()),
            Content::NotLoaded(_) | Content::Jinja(_) => panic!("This should'n happen in test"),
        };
        Ok(item)
    }

    #[test]
    fn then_test() {
        let item = Item {
            path: PathBuf::from("foo.md"),
            content: Content::Text("Test me now".to_owned()),
            metadata: HashMap::new(),
        };

        let env = Env::new("", &[], Vec::new());

        assert_eq!(
            capitalize
                .then(reverse)
                .compile(item, &env)
                .unwrap()
                .content,
            Content::Text("WON EM TSET".to_owned())
        );
    }
}
