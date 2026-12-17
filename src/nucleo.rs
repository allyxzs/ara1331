//! Core of ARA 1331 Literature Guide: turns a list of books into a guided
//! reading trail ("trilha de leitura") with stops, estimated reading time
//! per work, thematic / chronological / difficulty ordering and a short
//! guided narrative for every stop. Pure, deterministic, stdlib only.

use crate::json::escape;

#[derive(Debug, Clone, PartialEq)]
pub struct Book {
    pub title: String,
    pub author: String,
    pub year: i32,
    pub pages: u32,
    pub theme: String,
    /// 1 (light) ..= 5 (demanding).
    pub difficulty: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    pub position: usize,
    pub title: String,
    pub author: String,
    pub year: i32,
    pub pages: u32,
    pub theme: String,
    pub difficulty: u32,
    pub minutes: u32,
    pub days: u32,
    pub start_day: u32,
    pub end_day: u32,
    /// Guided narrative sentence (English; the web UI localizes its own).
    pub narrative: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trail {
    pub stops: Vec<Stop>,
    pub order: String,
    pub minutes_per_day: u32,
    pub total_pages: u32,
    pub total_minutes: u32,
    pub total_days: u32,
    pub total_weeks: f64,
    pub mean_difficulty: f64,
    pub longest_title: String,
    pub span_years: i32,
}

/// Estimated minutes for one book: 1.8 min/page plus 0.4 per difficulty
/// level, rounded to whole minutes. A transparent heuristic, not a promise.
pub fn reading_minutes(book: &Book) -> u32 {
    let tenths = book.pages * (18 + 4 * book.difficulty);
    (tenths + 5) / 10
}

pub fn normalize_order(order: &str) -> Result<&'static str, String> {
    match order.trim().to_lowercase().as_str() {
        "thematic" | "tematica" | "temática" | "theme" => Ok("thematic"),
        "chronological" | "cronologica" | "cronológica" | "chrono" => Ok("chronological"),
        "difficulty" | "dificuldade" | "dificultad" => Ok("difficulty"),
        "input" | "original" => Ok("input"),
        other => Err(format!(
            "unknown order '{}' (use thematic, chronological, difficulty or input)",
            other
        )),
    }
}

fn validate(books: &[Book], minutes_per_day: u32) -> Result<(), String> {
    if books.is_empty() {
        return Err("no books given: the trail needs at least one stop".into());
    }
    if books.len() > 200 {
        return Err("too many books (max 200 stops per trail)".into());
    }
    if !(5..=600).contains(&minutes_per_day) {
        return Err("minutes_per_day must be between 5 and 600".into());
    }
    for b in books {
        if b.title.trim().is_empty() {
            return Err("every book needs a title".into());
        }
        if b.pages == 0 || b.pages > 10_000 {
            return Err(format!("'{}': pages must be between 1 and 10000", b.title));
        }
        if !(1..=5).contains(&b.difficulty) {
            return Err(format!("'{}': difficulty must be between 1 and 5", b.title));
        }
        if !(-3000..=2100).contains(&b.year) {
            return Err(format!("'{}': year must be between -3000 and 2100", b.title));
        }
    }
    Ok(())
}

fn narrative(book: &Book, position: usize, total: usize) -> String {
    let era = if book.year < 0 {
        format!("{} BC", -book.year)
    } else {
        book.year.to_string()
    };
    let opening = match position {
        1 => "The trail opens with",
        p if p == total => "The trail closes with",
        _ => "Next stop:",
    };
    let theme = if book.theme.trim().is_empty() { "timeless" } else { &book.theme };
    let article = if theme.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    format!(
        "{} {} by {} ({}) — {} {} work to read slowly, noting how its voice answers the stops before it.",
        opening,
        book.title,
        if book.author.trim().is_empty() { "an unknown author" } else { &book.author },
        era,
        article,
        theme,
    )
}

/// Build the reading trail. Deterministic: same input, same trail.
pub fn plan(books: &[Book], minutes_per_day: u32, order: &str) -> Result<Trail, String> {
    let order = normalize_order(order)?;
    validate(books, minutes_per_day)?;

    let mut sorted: Vec<Book> = books.to_vec();
    match order {
        "chronological" => sorted.sort_by(|a, b| {
            a.year.cmp(&b.year).then_with(|| a.title.cmp(&b.title))
        }),
        "thematic" => sorted.sort_by(|a, b| {
            a.theme
                .to_lowercase()
                .cmp(&b.theme.to_lowercase())
                .then_with(|| a.year.cmp(&b.year))
                .then_with(|| a.title.cmp(&b.title))
        }),
        "difficulty" => sorted.sort_by(|a, b| {
            a.difficulty
                .cmp(&b.difficulty)
                .then_with(|| a.pages.cmp(&b.pages))
                .then_with(|| a.title.cmp(&b.title))
        }),
        _ => {}
    }

    let total = sorted.len();
    let mut stops = Vec::with_capacity(total);
    let mut day_cursor = 1u32;
    let mut total_pages = 0u32;
    let mut total_minutes = 0u32;
    let mut difficulty_sum = 0u32;
    let mut longest_title = String::new();
    let mut longest_pages = 0u32;
    let mut min_year = i32::MAX;
    let mut max_year = i32::MIN;

    for (i, book) in sorted.iter().enumerate() {
        let minutes = reading_minutes(book);
        let days = minutes.div_ceil(minutes_per_day).max(1);
        stops.push(Stop {
            position: i + 1,
            title: book.title.clone(),
            author: book.author.clone(),
            year: book.year,
            pages: book.pages,
            theme: book.theme.clone(),
            difficulty: book.difficulty,
            minutes,
            days,
            start_day: day_cursor,
            end_day: day_cursor + days - 1,
            narrative: narrative(book, i + 1, total),
        });
        day_cursor += days;
        total_pages += book.pages;
        total_minutes += minutes;
        difficulty_sum += book.difficulty;
        if book.pages > longest_pages {
            longest_pages = book.pages;
            longest_title = book.title.clone();
        }
        min_year = min_year.min(book.year);
        max_year = max_year.max(book.year);
    }

    let total_days = day_cursor - 1;
    Ok(Trail {
        stops,
        order: order.to_string(),
        minutes_per_day,
        total_pages,
        total_minutes,
        total_days,
        total_weeks: total_days as f64 / 7.0,
        mean_difficulty: difficulty_sum as f64 / total as f64,
        longest_title,
        span_years: max_year - min_year,
    })
}

/// Fixed offline demo shelf (reference date 2026-12-17): six classics that
/// make a thematic trail from adventure to love.
pub fn demo_books() -> Vec<Book> {
    let b = |title: &str, author: &str, year: i32, pages: u32, theme: &str, difficulty: u32| Book {
        title: title.into(),
        author: author.into(),
        year,
        pages,
        theme: theme.into(),
        difficulty,
    };
    vec![
        b("Dom Casmurro", "Machado de Assis", 1899, 256, "love", 3),
        b("The Odyssey", "Homer", -750, 541, "adventure", 5),
        b("Pride and Prejudice", "Jane Austen", 1813, 432, "love", 3),
        b("Frankenstein", "Mary Shelley", 1818, 280, "creation", 3),
        b("Grande Sertão: Veredas", "João Guimarães Rosa", 1956, 624, "adventure", 5),
        b("One Hundred Years of Solitude", "Gabriel García Márquez", 1967, 417, "memory", 4),
    ]
}

pub fn demo_trail() -> Trail {
    plan(&demo_books(), 35, "thematic").expect("demo trail is valid")
}

pub fn trail_json(t: &Trail) -> String {
    let stops: Vec<String> = t
        .stops
        .iter()
        .map(|s| {
            format!(
                "{{\"position\":{},\"title\":\"{}\",\"author\":\"{}\",\"year\":{},\"pages\":{},\"theme\":\"{}\",\"difficulty\":{},\"minutes\":{},\"days\":{},\"start_day\":{},\"end_day\":{},\"narrative\":\"{}\"}}",
                s.position,
                escape(&s.title),
                escape(&s.author),
                s.year,
                s.pages,
                escape(&s.theme),
                s.difficulty,
                s.minutes,
                s.days,
                s.start_day,
                s.end_day,
                escape(&s.narrative),
            )
        })
        .collect();
    format!(
        "{{\"agente\":\"ara1331\",\"order\":\"{}\",\"minutes_per_day\":{},\"total_pages\":{},\"total_minutes\":{},\"total_hours\":{:.1},\"total_days\":{},\"total_weeks\":{:.1},\"mean_difficulty\":{:.2},\"longest_title\":\"{}\",\"span_years\":{},\"stops\":[{}]}}",
        t.order,
        t.minutes_per_day,
        t.total_pages,
        t.total_minutes,
        t.total_minutes as f64 / 60.0,
        t.total_days,
        t.total_weeks,
        t.mean_difficulty,
        escape(&t.longest_title),
        t.span_years,
        stops.join(","),
    )
}
