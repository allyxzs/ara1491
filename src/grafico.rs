use crate::nucleo::{demo_request, plan};

/// Events per month in the demo plan, deterministic byte-for-byte.
pub fn chart_svg() -> String {
    let p = plan(&demo_request()).expect("demo plan is valid");
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let max = *p.by_month.iter().max().unwrap_or(&1) as f64;
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Sky events per month\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#04121f\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#e0f2fe\">ARA 1491 — Sky events per month (2027 demo)</text>\n");
    for (i, n) in p.by_month.iter().enumerate() {
        let x = 56 + i * 68;
        let h = (*n as f64 / max) * 300.0;
        let y = 390.0 - h;
        out.push_str(&format!(
            "<rect x=\"{}\" y=\"{:.1}\" width=\"44\" height=\"{:.1}\" rx=\"10\" fill=\"#7dd3fc\"/>",
            x, y, h
        ));
        out.push_str(&format!(
            "<text x=\"{}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"18\" font-weight=\"700\" fill=\"#ffffff\">{}</text>",
            x + 14, y - 10.0, n
        ));
        out.push_str(&format!(
            "<text x=\"{}\" y=\"420\" font-family=\"monospace\" font-size=\"15\" fill=\"#bae6fd\">{}</text>\n",
            x + 6, months[i]
        ));
    }
    out.push_str("</svg>\n");
    out
}
