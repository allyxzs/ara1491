//! Minimal JSON helpers (no external crates): parse a plan request.
use crate::nucleo::PlanRequest;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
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
    rest[..end].parse().ok()
}

fn field_str_array(obj: &str, key: &str) -> Vec<String> {
    let pat = format!("\"{}\"", key);
    let Some(i) = obj.find(&pat) else { return Vec::new() };
    let rest = &obj[i + pat.len()..];
    let Some(open) = rest.find('[') else { return Vec::new() };
    let Some(close) = rest.find(']') else { return Vec::new() };
    if close < open {
        return Vec::new();
    }
    rest[open..close]
        .split('"')
        .skip(1)
        .step_by(2)
        .map(|s| s.to_string())
        .collect()
}

/// Parse {"year":2027,"lead_days":3,"min_score":5,"hemisphere":"south",
/// "categories":["moon","meteor","season"]} — only "year" is required.
pub fn parse_request(input: &str) -> Result<PlanRequest, String> {
    let year = field_num(input, "year").ok_or("missing year")? as i32;
    Ok(PlanRequest {
        year,
        lead_days: field_num(input, "lead_days").unwrap_or(3.0) as i64,
        min_score: field_num(input, "min_score").unwrap_or(0.0),
        hemisphere: field_str(input, "hemisphere").unwrap_or_else(|| "south".into()),
        categories: field_str_array(input, "categories"),
    })
}
