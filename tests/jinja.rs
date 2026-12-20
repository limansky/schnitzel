use std::path::PathBuf;

use minijinja::Value;
use schnitzel::{
    compiler::Compiler,
    env::Env,
    item::{Content, Item},
    jinja::apply_template,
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
fn renders_body_and_metadata() {
    let mut item = Item::new("a.html", Content::Text("hello".into()));
    item.metadata
        .insert("title".into(), Value::from("My title"));

    let out = apply_template("templates/page.html")
        .compile(item, &Env::new(fixtures(), &[], Vec::new()))
        .unwrap();

    assert_eq!(
        text(&out).trim_end(),
        "<title>My title</title><main>hello</main>"
    );
}

#[test]
fn does_not_escape_body() {
    let item = Item::new("a.html", Content::Text("<p>a & b</p>".into()));

    let out = apply_template("templates/page.html")
        .compile(item, &Env::new(fixtures(), &[], Vec::new()))
        .unwrap();

    assert!(text(&out).contains("<main><p>a & b</p></main>"));
}

/// The template is the only compiler, so the item is still `NotLoaded` when
/// `apply_template` runs: its front matter must be loaded before rendering.
#[test]
fn uses_front_matter_of_unloaded_item() {
    let file = fixtures().join("pages/about.html");
    let item = Item::new("pages/about.html", Content::NotLoaded(file));

    let out = apply_template("templates/page.html")
        .compile(item, &Env::new(fixtures(), &[], Vec::new()))
        .unwrap();

    assert!(text(&out).contains("<title>About</title>"));
    assert!(text(&out).contains("<main><p>About me</p>"));
}

#[test]
fn markdown_then_template_keeps_metadata() {
    let file = fixtures().join("posts/post.md");
    let item = Item::new("posts/post.md", Content::NotLoaded(file));

    let out = markdown
        .then(apply_template("templates/page.html"))
        .compile(item, &Env::new(fixtures(), &[], Vec::new()))
        .unwrap();

    assert!(text(&out).contains("<title>Hello</title>"));
    assert!(text(&out).contains("<em>emphasis</em>"));
    assert_eq!(out.metadata.get("title"), Some(&Value::from("Hello")));
}

#[test]
fn missing_template_is_an_error() {
    let item = Item::new("a.html", Content::Text("hello".into()));

    let res = apply_template("templates/missing.html")
        .compile(item, &Env::new(fixtures(), &[], Vec::new()));

    assert!(res.is_err());
}
