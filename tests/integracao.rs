use ara1331::grafico::chart_svg;
use ara1331::json::parse_plan;
use ara1331::nucleo::{demo_books, demo_trail, plan, reading_minutes, trail_json, Book};
use ara1331::web::PAGE;
use std::path::PathBuf;

fn book(title: &str, year: i32, pages: u32, theme: &str, difficulty: u32) -> Book {
    Book {
        title: title.into(),
        author: "Someone".into(),
        year,
        pages,
        theme: theme.into(),
        difficulty,
    }
}

#[test]
fn demo_trail_is_thematic_and_complete() {
    let t = demo_trail();
    assert_eq!(t.stops.len(), 6);
    assert_eq!(t.order, "thematic");
    // adventure (The Odyssey, Grande Sertão) opens the thematic trail.
    assert_eq!(t.stops[0].title, "The Odyssey");
    assert_eq!(t.stops[1].title, "Grande Sertão: Veredas");
    assert_eq!(t.total_pages, 2550);
    assert_eq!(t.span_years, 2717);
    assert_eq!(t.longest_title, "Grande Sertão: Veredas");
}

#[test]
fn reading_minutes_heuristic() {
    // 100 pages, difficulty 1 -> 2.2 min/page = 220 min.
    assert_eq!(reading_minutes(&book("A", 2000, 100, "x", 1)), 220);
    // 100 pages, difficulty 5 -> 3.8 min/page = 380 min.
    assert_eq!(reading_minutes(&book("A", 2000, 100, "x", 5)), 380);
}

#[test]
fn days_are_contiguous_and_ceil() {
    let t = plan(&[book("A", 2000, 100, "x", 1)], 30, "input").unwrap();
    assert_eq!(t.stops[0].minutes, 220);
    assert_eq!(t.stops[0].days, 8); // ceil(220/30)
    assert_eq!(t.stops[0].start_day, 1);
    assert_eq!(t.stops[0].end_day, 8);
    assert_eq!(t.total_days, 8);

    let d = demo_trail();
    for w in d.stops.windows(2) {
        assert_eq!(w[1].start_day, w[0].end_day + 1);
    }
    assert_eq!(d.total_days, d.stops.last().unwrap().end_day);
}

#[test]
fn chronological_order_puts_homer_first() {
    let t = plan(&demo_books(), 35, "chronological").unwrap();
    assert_eq!(t.stops[0].title, "The Odyssey");
    assert_eq!(t.stops[0].year, -750);
    assert_eq!(t.stops.last().unwrap().year, 1967);
    for w in t.stops.windows(2) {
        assert!(w[0].year <= w[1].year);
    }
}

#[test]
fn difficulty_order_is_ascending() {
    let t = plan(&demo_books(), 35, "difficulty").unwrap();
    for w in t.stops.windows(2) {
        assert!(w[0].difficulty <= w[1].difficulty);
    }
    assert_eq!(t.stops[0].difficulty, 3);
    assert_eq!(t.stops.last().unwrap().difficulty, 5);
}

#[test]
fn order_aliases_in_pt_and_es() {
    assert_eq!(plan(&demo_books(), 35, "cronológica").unwrap().order, "chronological");
    assert_eq!(plan(&demo_books(), 35, "temática").unwrap().order, "thematic");
    assert_eq!(plan(&demo_books(), 35, "dificultad").unwrap().order, "difficulty");
}

#[test]
fn validation_rejects_bad_input() {
    assert!(plan(&[], 35, "thematic").is_err());
    assert!(plan(&demo_books(), 4, "thematic").is_err());
    assert!(plan(&demo_books(), 601, "thematic").is_err());
    assert!(plan(&[book("", 2000, 100, "x", 3)], 35, "input").is_err());
    assert!(plan(&[book("A", 2000, 0, "x", 3)], 35, "input").is_err());
    assert!(plan(&[book("A", 2000, 100, "x", 6)], 35, "input").is_err());
    assert!(plan(&[book("A", 2200, 100, "x", 3)], 35, "input").is_err());
    assert!(plan(&demo_books(), 35, "random").is_err());
}

#[test]
fn narrative_opens_and_closes() {
    let t = demo_trail();
    assert!(t.stops[0].narrative.starts_with("The trail opens"));
    assert!(t.stops.last().unwrap().narrative.starts_with("The trail closes"));
    assert!(t.stops[0].narrative.contains("750 BC"));
}

#[test]
fn parse_plan_wrapper_and_bare_array() {
    let (books, mpd, order) = parse_plan(
        r#"{"minutes_per_day":40,"order":"chronological","books":[{"title":"A","author":"X","year":-44,"pages":120,"theme":"love","difficulty":2}]}"#,
    )
    .unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].year, -44);
    assert_eq!(mpd, 40);
    assert_eq!(order, "chronological");

    let (books, mpd, order) =
        parse_plan(r#"[{"title":"B","pages":90}]"#).unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(mpd, 30);
    assert_eq!(order, "thematic");
    assert_eq!(books[0].difficulty, 3);
}

#[test]
fn parse_plan_rejects_garbage() {
    assert!(parse_plan("").is_err());
    assert!(parse_plan("{}").is_err());
    assert!(parse_plan(r#"{"books":[{"title":"No pages"}]}"#).is_err());
}

#[test]
fn trail_json_shape() {
    let j = trail_json(&demo_trail());
    assert!(j.contains("\"agente\":\"ara1331\""));
    assert!(j.contains("\"total_pages\":2550"));
    assert!(j.contains("\"stops\":["));
    assert!(j.contains("Dom Casmurro"));
}

#[test]
fn chart_is_deterministic_and_labeled() {
    let a = chart_svg(&demo_trail());
    let b = chart_svg(&demo_trail());
    assert_eq!(a, b);
    assert!(a.starts_with("<svg"));
    assert!(a.contains("The Odyssey"));
    assert!(a.contains("#34d399"));
}

#[test]
fn page_is_trilingual_with_selector_and_storage() {
    // Selector, persistence, English default.
    assert!(PAGE.contains("data-lang=\"en\""));
    assert!(PAGE.contains("data-lang=\"pt\""));
    assert!(PAGE.contains("data-lang=\"es\""));
    assert!(PAGE.contains("localStorage.getItem(\"ara1331-lang\") || \"en\""));
    assert!(PAGE.contains("localStorage.setItem(\"ara1331-lang\""));
    assert!(PAGE.contains("document.documentElement.lang"));
    assert!(PAGE.contains("<html lang=\"en\">"));
    // No external resources.
    assert!(!PAGE.contains("http://"));
    assert!(!PAGE.contains("https://"));
    assert!(!PAGE.contains("cdn"));
}

#[test]
fn i18n_dictionaries_have_equivalent_keys() {
    let start = PAGE.find("const I18N").expect("i18n dict");
    let end = PAGE.find("const BOOKS").expect("books after dict");
    let dict = &PAGE[start..end];
    assert!(dict.contains("en:{") && dict.contains("pt:{") && dict.contains("es:{"));
    let keys = [
        "kicker", "heading", "subtitle", "days", "pages", "hours", "span", "panel",
        "pace", "perDay", "thematic", "chronological", "difficulty", "input", "stop",
        "dayRange", "minutes", "pageWord", "level", "narrOpen", "narrNext", "narrClose",
        "narrTail", "theme_adventure", "theme_creation", "theme_love", "theme_memory",
        "foot", "error",
    ];
    for k in keys {
        // Keys follow "{" (first) or ","; this avoids matching prose such
        // as "Next stop:" inside a translated string.
        let count = dict.matches(&format!("{{{}:", k)).count()
            + dict.matches(&format!(",{}:", k)).count()
            + dict.matches(&format!("\n{}:", k)).count();
        assert_eq!(count, 3, "key {} must exist in en, pt and es", k);
    }
    // Real translations, not copies.
    assert!(dict.contains("Literature Guide"));
    assert!(dict.contains("Guia de Literatura"));
    assert!(dict.contains("Guía de Literatura"));
}

#[test]
fn three_readmes_exist_and_cross_link() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let en = std::fs::read_to_string(root.join("README.md")).expect("README.md");
    let pt = std::fs::read_to_string(root.join("README.pt-BR.md")).expect("README.pt-BR.md");
    let es = std::fs::read_to_string(root.join("README.es.md")).expect("README.es.md");
    for doc in [&en, &pt, &es] {
        assert!(doc.contains("README.md"));
        assert!(doc.contains("README.pt-BR.md"));
        assert!(doc.contains("README.es.md"));
        assert!(doc.contains("assets/demo.gif"));
        assert!(doc.contains("127.0.0.1:13310"));
    }
    assert!(en.contains("Literature Guide"));
    assert!(pt.contains("Guia de Literatura"));
    assert!(es.contains("Guía de Literatura"));
}
