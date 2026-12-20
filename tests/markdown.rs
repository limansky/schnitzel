use std::path::PathBuf;

use minijinja::Value;
use schnitzel::{
    compiler::Compiler,
    env::Env,
    item::{Content, Item},
    markdown::markdown,
};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn text(item: &Item) -> &str {
    match &item.content {
        Content::Text(s) => s,
        other => panic!("expected text content, got {other:?}"),
    }
}

#[test]
fn renders_text_content() {
    let item = Item::new(
        "a.md",
        Content::Text("# Title\n\nSome **bold** text.".into()),
    );

    let out = markdown
        .compile(item, &Env::new(fixtures(), &[], Vec::new()))
        .unwrap();

    assert!(text(&out).contains("<h1>Title</h1>"));
    assert!(text(&out).contains("<strong>bold</strong>"));
}

#[test]
fn loads_file_and_strips_front_matter() {
    let file = fixtures().join("posts/post.md");
    let item = Item::new("posts/post.md", Content::NotLoaded(file));

    let out = markdown
        .compile(item, &Env::new(fixtures(), &[], Vec::new()))
        .unwrap();

    assert!(text(&out).contains("<em>emphasis</em>"));
    assert!(
        !text(&out).contains("title:"),
        "front matter leaked into body"
    );
    assert!(
        !text(&out).contains("<hr"),
        "front matter rendered as a rule"
    );
    assert_eq!(out.metadata.get("title"), Some(&Value::from("Hello")));
}

#[test]
fn rejects_binary_content() {
    let item = Item::new("img.gif", Content::Binary(vec![0x47, 0x49, 0x46]));

    assert!(
        markdown
            .compile(item, &Env::new(fixtures(), &[], Vec::new()))
            .is_err()
    );
}
