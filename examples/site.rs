use std::{path::Path, process::exit};

use schnitzel::{
    Result,
    compiler::{Compiler, copy},
    jinja::{apply_template, template},
    markdown::markdown,
    route::{id_route, set_extension},
    rule::Rules,
};

fn main() {
    println!("Building a site");

    let res = compile();

    match res {
        Ok(_) => println!("Site compiled"),
        Err(e) => {
            eprintln!("Site compilation error: {}", e);
            exit(1)
        }
    };
}

fn compile() -> Result<()> {
    Rules::new()
        .matches("templates/*", |r| r.compile(template))?
        .matches("images/**", |r| r.route(id_route()).compile(copy))?
        .matches("posts/*.md", |r| {
            r.route(set_extension("html"))
                .compile(markdown.then(apply_template("templates/default.html")))
        })?
        .run(Path::new("examples"), Path::new("examples/_site"))
}
