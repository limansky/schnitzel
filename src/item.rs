use std::{fs, path::PathBuf};

use crate::{Result, SchnitzelError};

#[derive(Debug)]
pub struct Item {
    pub path: PathBuf,
    pub content: Content,
}

#[derive(Debug, PartialEq)]
pub enum Content {
    Text(String),
    Binary(Vec<u8>),
    NotLoaded(PathBuf),
}

impl Item {
    pub fn text(mut self) -> Result<Item> {
        match self.content {
            Content::Text(_) => Ok(self),
            Content::NotLoaded(source) => {
                let text = fs::read_to_string(&source)?;
                self.content = Content::Text(text);
                Ok(self)
            }
            Content::Binary(_) => Err(SchnitzelError::CompileError(format!(
                "Text content expected for {}",
                self.path.display()
            ))),
        }
    }

    pub fn map_text(mut self, f: impl FnOnce(String) -> Result<String>) -> Result<Item> {
        match self.content {
            Content::Text(s) => {
                self.content = Content::Text(f(s)?);
                Ok(self)
            }
            _ => Err(SchnitzelError::CompileError(format!(
                "Expect text content for path {}",
                self.path.display()
            ))),
        }
    }
}
