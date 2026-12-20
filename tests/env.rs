use std::{cell::Cell, path::Path, path::PathBuf, rc::Rc};

use schnitzel::{
    Result, SchnitzelError,
    env::Env,
    item::{Content, Item},
    rule::Rule,
};

/// Source paths as the provider would return them: under the `site` root.
fn paths(ids: &[&str]) -> Vec<PathBuf> {
    ids.iter().map(|id| Path::new("site").join(id)).collect()
}

fn text(item: &Item) -> &str {
    match &item.content {
        Content::Text(s) => s,
        other => panic!("expected text content, got {other:?}"),
    }
}

fn error_message(res: Result<Rc<Item>>) -> String {
    match res {
        Err(SchnitzelError::CompileError(msg)) => msg,
        Err(other) => panic!("expected CompileError, got {other:?}"),
        Ok(item) => panic!("expected an error, got {item:?}"),
    }
}

/// A compiler that doesn't touch the disk: the body is just "post <id>".
fn fake_post(mut item: Item, _: &Env) -> Result<Item> {
    item.content = Content::Text(format!("post {}", item.path.display()));
    Ok(item)
}

#[test]
fn dependency_declared_after_dependent_rule() {
    let rules = vec![
        // The index rule comes first on purpose: rule order must not matter.
        Rule::new("index.html")
            .unwrap()
            .compile(|mut item: Item, env: &Env| -> Result<Item> {
                let a = env.load(Path::new("posts/a.md"))?;
                let b = env.load(Path::new("posts/b.md"))?;
                item.content = Content::Text(format!("{}, {}", text(&a), text(&b)));
                Ok(item)
            }),
        Rule::new("posts/*.md").unwrap().compile(fake_post),
    ];
    let env = Env::new(
        "site",
        &rules,
        paths(&["index.html", "posts/a.md", "posts/b.md"]),
    );

    let index = env.load(Path::new("index.html")).unwrap();

    assert_eq!(text(&index), "post posts/a.md, post posts/b.md");
}

#[test]
fn compiles_each_item_once() {
    let calls = Rc::new(Cell::new(0));
    let counter = calls.clone();
    let rules = vec![Rule::new("posts/*.md").unwrap().compile(
        move |item: Item, env: &Env| -> Result<Item> {
            counter.set(counter.get() + 1);
            fake_post(item, env)
        },
    )];
    let env = Env::new("site", &rules, paths(&["posts/a.md"]));

    let first = env.load(Path::new("posts/a.md")).unwrap();
    let second = env.load(Path::new("posts/a.md")).unwrap();

    assert_eq!(calls.get(), 1);
    assert!(
        Rc::ptr_eq(&first, &second),
        "second load must come from the store"
    );
}

#[test]
fn first_matching_rule_wins() {
    let rules = vec![
        Rule::new("posts/*.md").unwrap().compile(fake_post),
        Rule::new("**/*.md")
            .unwrap()
            .compile(|_: Item, _: &Env| -> Result<Item> { panic!("second rule must not be used") }),
    ];
    let env = Env::new("site", &rules, paths(&["posts/a.md"]));

    assert_eq!(
        text(&env.load(Path::new("posts/a.md")).unwrap()),
        "post posts/a.md"
    );
}

#[test]
fn detects_dependency_cycle() {
    let rules = vec![
        Rule::new("a.md")
            .unwrap()
            .compile(|item: Item, env: &Env| -> Result<Item> {
                env.load(Path::new("b.md"))?;
                Ok(item)
            }),
        Rule::new("b.md")
            .unwrap()
            .compile(|item: Item, env: &Env| -> Result<Item> {
                env.load(Path::new("a.md"))?;
                Ok(item)
            }),
    ];
    let env = Env::new("site", &rules, paths(&["a.md", "b.md"]));

    let msg = error_message(env.load(Path::new("a.md")));

    assert!(
        msg.contains("Circular dependency"),
        "unexpected error: {msg}"
    );
}

#[test]
fn unknown_path_is_an_error() {
    let rules = vec![Rule::new("posts/*.md").unwrap().compile(fake_post)];
    // readme.txt exists on disk, but no rule matches it
    let env = Env::new("site", &rules, paths(&["posts/a.md", "readme.txt"]));

    assert!(error_message(env.load(Path::new("missing.md"))).contains("Unknown path"));
    assert!(error_message(env.load(Path::new("readme.txt"))).contains("Unknown path"));
}

#[test]
fn failed_compile_is_not_reported_as_cycle() {
    let rules = vec![
        Rule::new("bad.md")
            .unwrap()
            .compile(|_: Item, _: &Env| -> Result<Item> {
                Err(SchnitzelError::CompileError("boom".into()))
            }),
    ];
    let env = Env::new("site", &rules, paths(&["bad.md"]));

    assert_eq!(error_message(env.load(Path::new("bad.md"))), "boom");
    // A second attempt must fail the same way, not with "Circular dependency".
    assert_eq!(error_message(env.load(Path::new("bad.md"))), "boom");
}
