use ara1331::grafico::chart_svg;
use ara1331::json::parse_plan;
use ara1331::nucleo::{demo_trail, plan, trail_json, Trail};
use ara1331::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(t: &Trail, lang: &str) {
    let (title, stop_w, days_w, total_w) = match lang {
        "pt" => (
            "ARA 1331 — Guia de Literatura (demo, 2026-12-17)",
            "Parada",
            "dias",
            "stops",
        ),
        "es" => (
            "ARA 1331 — Guía de Literatura (demo, 2026-12-17)",
            "Parada",
            "días",
            "stops",
        ),
        _ => (
            "ARA 1331 — Literature Guide (demo, 2026-12-17)",
            "Stop",
            "days",
            "stops",
        ),
    };
    let _ = total_w;
    println!("{}", title);
    for s in &t.stops {
        let era = if s.year < 0 {
            format!("{} BC", -s.year)
        } else {
            s.year.to_string()
        };
        println!(
            "{} {}: {} — {} ({}) · {} · {} pages · {} min · {} {}-{}",
            stop_w, s.position, s.title, s.author, era, s.theme, s.pages, s.minutes,
            days_w, s.start_day, s.end_day
        );
        println!("    {}", s.narrative);
    }
    println!(
        "{} stops · {} pages · {:.1} hours · {} {} ({:.1} weeks) at {} min/day · order {} · longest {} · span {} years",
        t.stops.len(),
        t.total_pages,
        t.total_minutes as f64 / 60.0,
        t.total_days,
        days_w,
        t.total_weeks,
        t.minutes_per_day,
        t.order,
        t.longest_title,
        t.span_years
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13310").expect("bind 127.0.0.1:13310");
    println!("ARA 1331 Literature Guide at http://127.0.0.1:13310");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1331\",\"porta\":13310}",
            );
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &trail_json(&demo_trail()));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_plan(body).and_then(|(b, m, o)| plan(&b, m, &o)) {
                Ok(t) => respond(&mut stream, "200 OK", "application/json", &trail_json(&t)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1331::json::escape(&e)),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1331 1.0.0"),
        "demo" => show(&demo_trail(), lang),
        "plan" | "trilha" | "ruta" => {
            let path = args.get(1).expect("usage: ara1331 plan exemplo/livros.json");
            let input = std::fs::read_to_string(path).expect("read plan JSON file");
            match parse_plan(&input).and_then(|(b, m, o)| plan(&b, m, &o)) {
                Ok(t) => show(&t, lang),
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "grafico" | "chart" => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(path, chart_svg(&demo_trail())).expect("write chart svg");
            println!("wrote {}", path);
        }
        "serve" => serve(),
        "help" | "--help" | "-h" => {
            println!("ara1331 — Literature Guide (local, private, 127.0.0.1:13310)");
            println!("usage: ara1331 [demo|plan <file.json>|grafico [path]|serve|--version] [--lang en|pt|es]");
        }
        other => {
            eprintln!("unknown command '{}' (try: demo, plan, grafico, serve)", other);
            std::process::exit(2);
        }
    }
}
