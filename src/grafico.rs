//! Deterministic SVG chart of the demo trail: estimated minutes per stop,
//! drawn as library-green bars with brass day markers. Byte-for-byte stable.

use crate::nucleo::Trail;

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn chart_svg(t: &Trail) -> String {
    let width = 960;
    let row_h = 64;
    let top = 96;
    let height = top + row_h * t.stops.len() as i32 + 56;
    let max_minutes = t.stops.iter().map(|s| s.minutes).max().unwrap_or(1) as f64;
    let bar_x = 330.0f64;
    let bar_max_w = 470.0f64;

    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",
        width, height, width, height
    ));
    out.push_str("<defs><linearGradient id=\"g\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\">\
<stop offset=\"0\" stop-color=\"#14532d\"/><stop offset=\"1\" stop-color=\"#34d399\"/>\
</linearGradient></defs>\n");
    out.push_str(&format!(
        "<rect width=\"{}\" height=\"{}\" rx=\"18\" fill=\"#07130e\"/>\n",
        width, height
    ));
    out.push_str(
        "<text x=\"36\" y=\"46\" font-family=\"Georgia,serif\" font-size=\"27\" fill=\"#f2ead8\">ARA 1331 · Literature Guide — reading trail</text>\n",
    );
    out.push_str(&format!(
        "<text x=\"36\" y=\"74\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#9db8a6\">Estimated minutes per stop · {} min/day · {} days · {} pages</text>\n",
        t.minutes_per_day, t.total_days, t.total_pages
    ));

    for (i, s) in t.stops.iter().enumerate() {
        let y = top + i as i32 * row_h;
        let w = bar_max_w * (s.minutes as f64 / max_minutes);
        // Winding-trail node.
        out.push_str(&format!(
            "<circle cx=\"52\" cy=\"{}\" r=\"15\" fill=\"none\" stroke=\"#e3b959\" stroke-width=\"2\"/>\
<text x=\"52\" y=\"{}\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#e3b959\">{}</text>\n",
            y + 22,
            y + 27,
            s.position
        ));
        if i + 1 < t.stops.len() {
            out.push_str(&format!(
                "<line x1=\"52\" y1=\"{}\" x2=\"52\" y2=\"{}\" stroke=\"#2f6b4a\" stroke-width=\"2\" stroke-dasharray=\"4 5\"/>\n",
                y + 37,
                y + row_h + 7
            ));
        }
        out.push_str(&format!(
            "<text x=\"84\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"17\" fill=\"#f2ead8\">{}</text>\n",
            y + 20,
            xml_escape(&s.title)
        ));
        out.push_str(&format!(
            "<text x=\"84\" y=\"{}\" font-family=\"sans-serif\" font-size=\"13\" fill=\"#9db8a6\">{} · {} · {} pages</text>\n",
            y + 40,
            xml_escape(&s.author),
            if s.year < 0 { format!("{} BC", -s.year) } else { s.year.to_string() },
            s.pages
        ));
        out.push_str(&format!(
            "<rect x=\"{:.0}\" y=\"{}\" width=\"{:.0}\" height=\"20\" rx=\"10\" fill=\"url(#g)\"/>\n",
            bar_x,
            y + 8,
            w.max(8.0)
        ));
        out.push_str(&format!(
            "<text x=\"{:.0}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#f2ead8\">{} min · days {}–{}</text>\n",
            bar_x + w.max(8.0) + 12.0,
            y + 23,
            s.minutes,
            s.start_day,
            s.end_day
        ));
    }
    out.push_str(&format!(
        "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"13\" fill=\"#6f8a79\">Deterministic demo · reference date 2026-12-17 · local and private, no network</text>\n",
        height - 22
    ));
    out.push_str("</svg>\n");
    out
}
