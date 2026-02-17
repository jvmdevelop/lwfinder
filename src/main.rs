use std::{collections::HashMap, env};

mod finder;
mod printer;

use crate::finder::{Finder, FinderArgs};

fn main() {
    let parsed_args: Vec<String> = env::args().collect();

    let args: HashMap<String, String> = parsed_args
        .iter()
        .skip(1)
        .filter_map(|element| {
            element
                .split_once('=')
                .map(|(k, v)| (k.to_string(), v.to_string()))
        })
        .collect();

    if args.is_empty() {
        eprintln!(
            "Usage: program main=<search_term> text=<content> [count=<limit>] [colors=<ranges>]"
        );
        return;
    }

    let finder_args = FinderArgs::new(args);

    let search_text = finder_args.text_to_search.clone();

    let finder = Finder::new(finder_args, search_text);

    match finder.find() {
        Ok(found) => printer::print(found),
        Err(e) => eprintln!("Error: {}", e),
    }
}
