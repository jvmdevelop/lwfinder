use std::{
    collections::HashMap,
    io::{Error, ErrorKind},
};

pub struct Finder {
    pub args: FinderArgs,
    pub where_find: String,
}

pub struct FinderArgs {
    pub main_arg: String,
    pub text_to_search: String,
    pub count_of_chars: u64,
    pub color_of_out: Vec<String>,
}

pub struct FoundData {
    pub data: String,
    pub color_of_out: Vec<String>,
}

impl FinderArgs {
    pub fn new(mut args: HashMap<String, String>) -> Self {
        let main_arg = args.remove("main").unwrap_or_default();
        let text_to_search = args
            .remove("text")
            .unwrap_or_else(|| "let me now".to_string());
        let count_of_chars = args
            .remove("count")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);

        let color_of_out = args
            .remove("colors")
            .map(|v| v.split('/').map(|s| s.to_string()).collect())
            .unwrap_or_default();

        Self {
            main_arg,
            text_to_search,
            count_of_chars,
            color_of_out,
        }
    }
}

impl Finder {
    pub fn new(args: FinderArgs, where_find: String) -> Self {
        Self { args, where_find }
    }

    pub fn find(&self) -> Result<FoundData, Error> {
        if self.where_find.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "input stream doesn't exist",
            ));
        }

        match self.where_find.find(&self.args.main_arg) {
            Some(index) => {
                let prefix = &self.where_find[..index];
                let line_number = prefix.lines().count() + 1;

                let message = format!("found on line {}: {}", line_number, &self.args.main_arg);

                Ok(FoundData {
                    data: message,
                    color_of_out: self.args.color_of_out.clone(),
                })
            }
            None => Err(Error::new(
                ErrorKind::NotFound,
                format!("string '{}' not found", &self.args.main_arg),
            )),
        }
    }
}
