use crate::finder::FoundData;
use colored::*;

pub fn print(data: FoundData) {
    let text = &data.data;

    let mut ranges: Vec<(usize, usize, String)> = Vec::new();
    for segment in data.color_of_out {
        if let Some((start, rest)) = segment.split_once(':') {
            if let Some((end, color)) = rest.split_once(':') {
                if let (Ok(start), Ok(end)) = (start.parse::<usize>(), end.parse::<usize>()) {
                    ranges.push((start, end, color.to_string()));
                }
            }
        }
    }

    ranges.sort_by_key(|r| r.0);

    let byte_map: Vec<usize> = text
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(text.len()))
        .collect();

    let mut last_byte_end = 0;

    for (start_char, end_char, color_name) in ranges {
        let start_byte = byte_map.get(start_char).copied().unwrap_or(text.len());
        let end_byte = byte_map.get(end_char).copied().unwrap_or(text.len());

        if start_byte >= end_byte || start_byte > text.len() {
            continue;
        }

        if start_byte > last_byte_end {
            print!("{}", &text[last_byte_end..start_byte]);
        }

        let target = &text[start_byte..end_byte];
        let colored = match color_name.to_lowercase().as_str() {
            "red" => target.red(),
            "green" => target.green(),
            "blue" => target.blue(),
            "yellow" => target.yellow(),
            "cyan" => target.cyan(),
            "magenta" => target.magenta(),
            _ => target.normal(),
        };
        print!("{}", colored);

        last_byte_end = end_byte;
    }

    if last_byte_end < text.len() {
        print!("{}", &text[last_byte_end..]);
    }

    println!();
}
