use std::{collections::HashMap, fs, path::PathBuf};

use minijinja::Value;

use crate::{Result, SchnitzelError};

pub type Metadata = HashMap<String, Value>;

#[derive(Debug)]
pub struct Item {
    pub path: PathBuf,
    pub content: Content,
    pub metadata: Metadata,
}

#[derive(Debug, PartialEq)]
pub enum Content {
    Text(String),
    Binary(Vec<u8>),
    Jinja(String),
    NotLoaded(PathBuf),
}

impl Item {
    pub fn new(path: impl Into<PathBuf>, content: Content) -> Self {
        Item {
            path: path.into(),
            content,
            metadata: HashMap::new(),
        }
    }

    pub fn text(mut self) -> Result<Item> {
        match self.content {
            Content::Text(_) => Ok(self),
            Content::NotLoaded(source) => {
                let text = fs::read_to_string(&source)?;
                let (c, m) = read_front_matter(&text)?;
                self.metadata = m;
                self.content = Content::Text(c);
                Ok(self)
            }
            Content::Binary(_) | Content::Jinja(_) => Err(SchnitzelError::CompileError(format!(
                "Text content expected for {}",
                self.path.display()
            ))),
        }
    }

    pub fn map_text(self, f: impl FnOnce(String) -> Result<String>) -> Result<Item> {
        self.map_text_content(|s| Ok(Content::Text(f(s)?)))
    }

    pub fn map_text_content(mut self, f: impl FnOnce(String) -> Result<Content>) -> Result<Item> {
        match self.content {
            Content::Text(s) => {
                self.content = f(s)?;
                Ok(self)
            }
            _ => Err(SchnitzelError::CompileError(format!(
                "Expect text content for path {}",
                self.path.display()
            ))),
        }
    }
}

fn extract_front_matter(s: &str) -> Option<(&str, &str)> {
    let rest = s.strip_prefix("---")?;
    let rest = rest
        .strip_prefix("\r\n")
        .or_else(|| rest.strip_prefix("\n"))?;
    let mut offset = 0;
    for line in rest.split_inclusive("\n") {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            return Some((&rest[..offset], &rest[offset + line.len()..]));
        }
        offset += line.len();
    }

    None
}

fn read_front_matter(s: &str) -> Result<(String, Metadata)> {
    if let Some((m, c)) = extract_front_matter(s) {
        let meta = yaml_serde::from_str(m)?;
        Ok((c.to_string(), meta))
    } else {
        Ok((s.to_string(), HashMap::new()))
    }
}

impl From<yaml_serde::Error> for SchnitzelError {
    fn from(value: yaml_serde::Error) -> Self {
        SchnitzelError::CompileError(format!("Invalid front matter {}", value))
    }
}

#[cfg(test)]
mod tests {
    use minijinja::Value;

    use crate::item::{extract_front_matter, read_front_matter};

    #[test]
    fn extract_front_matter_test() {
        assert_eq!(
            extract_front_matter("---\na: b\nc: d\n---\nfoo"),
            Some(("a: b\nc: d\n", "foo"))
        );
        assert_eq!(
            extract_front_matter("---\r\na: b\r\nc: d\r\n---\r\nfoo"),
            Some(("a: b\r\nc: d\r\n", "foo"))
        );
        assert_eq!(extract_front_matter("a: b\r\nc: d\r\n---\r\nfoo"), None);
        assert_eq!(extract_front_matter("---\na: b\nc: d\nfoo"), None);

        assert_eq!(extract_front_matter("---\nx: y\n---"), Some(("x: y\n", "")))
    }

    #[test]
    fn parse_front_matter_test() {
        let md = r#"---
title: The title
tags: [tag1, tag2, tag3]
---
and here is some text"#;

        let (t, m) = read_front_matter(md).unwrap();
        assert_eq!(t, "and here is some text");
        assert_eq!(m.len(), 2);
        assert_eq!(*m.get("title").unwrap(), Value::from("The title"));
        assert_eq!(
            *m.get("tags").unwrap(),
            Value::from(vec!["tag1", "tag2", "tag3"])
        );
    }
}
