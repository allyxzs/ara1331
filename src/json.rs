//! Minimal JSON helpers (no external crates): parse the plan request,
//! escape strings for output.

use crate::nucleo::Book;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    // Scan honoring \" escapes.
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => break,
            },
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse {"minutes_per_day":35,"order":"thematic","books":[{...}, ...]}.
/// Also accepts a bare array of books (defaults: 30 min/day, thematic).
/// Returns (books, minutes_per_day, order).
pub fn parse_plan(input: &str) -> Result<(Vec<Book>, u32, String), String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("empty input: expected JSON with a \"books\" array".into());
    }
    let minutes_per_day = field_num(input, "minutes_per_day").unwrap_or(30.0) as u32;
    let order = field_str(input, "order").unwrap_or_else(|| "thematic".into());

    // Book objects sit one brace level below the outer object (or at the
    // top level for a bare array).
    let target_depth: i32 = if trimmed.starts_with('[') { 0 } else { 1 };
    let mut books = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_string = false;
    let mut escaped = false;
    for (i, c) in input.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '{' => {
                if depth == target_depth {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == target_depth {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(title) = field_str(obj, "title") {
                            books.push(Book {
                                title,
                                author: field_str(obj, "author").unwrap_or_default(),
                                year: field_num(obj, "year").unwrap_or(0.0) as i32,
                                pages: field_num(obj, "pages")
                                    .ok_or("each book needs \"pages\"")?
                                    as u32,
                                theme: field_str(obj, "theme").unwrap_or_default(),
                                difficulty: field_num(obj, "difficulty").unwrap_or(3.0) as u32,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if books.is_empty() {
        return Err("no books found: expected {\"books\":[{\"title\":...,\"pages\":...}]}".into());
    }
    Ok((books, minutes_per_day, order))
}
