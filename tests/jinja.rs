use std::path::PathBuf;

use minijinja::Value;
use schnitzel::{
    compiler::{Compiler, copy},
    env::Env,
    item::{Content, Item},
    jinja::{apply_template, template},
    markdown::markdown,
    rule::Rule,
};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// Templates are compiled with `template`; pages are plain files.
fn rules() -> Vec<Rule> {
    vec![
        Rule::new("templates/*").unwrap().compile(template),
        Rule::new("pages/*").unwrap().compile(copy),
    ]
}

/// An `Env` over the fixtures that knows about the template and the page.
fn env(rules: &[Rule]) -> Env<'_> {
    let paths = ["templates/page.html", "pages/about.html"]
        .iter()
        .map(|id| fixtures().join(id))
        .collect();
    Env::new(fixtures(), rules, paths)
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
        .compile(item, &env(&rules()))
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
        .compile(item, &env(&rules()))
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
        .compile(item, &env(&rules()))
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
        .compile(item, &env(&rules()))
        .unwrap();

    assert!(text(&out).contains("<title>Hello</title>"));
    assert!(text(&out).contains("<em>emphasis</em>"));
    assert_eq!(out.metadata.get("title"), Some(&Value::from("Hello")));
}

#[test]
fn missing_template_is_an_error() {
    let item = Item::new("a.html", Content::Text("hello".into()));

    let res = apply_template("templates/missing.html").compile(item, &env(&rules()));

    assert!(res.is_err());
}

#[test]
fn non_template_item_is_an_error() {
    let item = Item::new("a.html", Content::Text("hello".into()));

    // pages/about.html exists in the Env, but it's compiled with `copy`.
    let res = apply_template("pages/about.html").compile(item, &env(&rules()));

    assert!(res.is_err());
}

#[test]
fn template_compiler_produces_jinja_content() {
    let item = Item::new("t.html", Content::Text("<b>{{ body }}</b>".into()));

    let out = template(item, &env(&rules())).unwrap();

    assert_eq!(out.content, Content::Jinja("<b>{{ body }}</b>".into()));
}

#[test]
fn template_compiler_rejects_invalid_syntax() {
    let item = Item::new("t.html", Content::Text("{% if %}".into()));

    assert!(template(item, &env(&rules())).is_err());
}
