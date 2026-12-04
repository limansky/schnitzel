use pulldown_cmark::{Options, Parser, html};

use crate::{Result, env::Env, item::Item};

pub fn markdown(item: Item, _: &Env) -> Result<Item> {
    item.text()?.map_text(|s| {
        let parser = Parser::new_ext(&s, Options::all());
        let mut out = String::new();
        html::push_html(&mut out, parser);
        Ok(out)
    })
}
