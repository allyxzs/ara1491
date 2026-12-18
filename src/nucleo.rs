//! Core of ARA 1491 Sky Calendar: annual sky events + reminder planning.
//! Moon dates are computed from the synodic cycle anchored on the new moon
//! of 2000-01-06; season markers use typical dates (±1 day); meteor peaks
//! use their usual calendar dates. All offline, deterministic, approximate
//! by design — a planner, not an ephemeris.

pub const SYNODIC: f64 = 29.530_588_853;

#[derive(Debug, Clone, PartialEq)]
pub struct PlanRequest {
    pub year: i32,
    pub lead_days: i64,
    pub min_score: f64,
    pub hemisphere: String, // "north" | "south"
    pub categories: Vec<String>, // subset of moon|meteor|season (empty = all)
}

#[derive(Debug, Clone, PartialEq)]
pub struct SkyEvent {
    pub date: String,
    pub month: u32,
    pub day_of_year: u32,
    pub name: &'static str,
    pub category: &'static str, // moon|meteor|season
    pub score: f64,
    pub reminder: String,
    pub moon_illum: f64, // 0..1 at the event (approx.)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub year: i32,
    pub lead_days: i64,
    pub hemisphere: String,
    pub count: usize,
    pub by_month: [usize; 12],
    pub best_name: String,
    pub best_date: String,
    pub best_score: f64,
    pub events: Vec<SkyEvent>,
}

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as i64;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era as i64 * 146_097 + doe - 719_468
}

/// Inverse of days_from_civil.
pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((if m <= 2 { y + 1 } else { y }) as i32, m, d)
}

pub fn fmt_date(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02}", y, m, d)
}

fn epoch_new_moon() -> i64 {
    days_from_civil(2000, 1, 6)
}

/// Approximate illuminated fraction of the Moon on a given day (0=new, 1=full).
pub fn moon_illumination(days: i64) -> f64 {
    let age = (days - epoch_new_moon()) as f64;
    let phase = (age.rem_euclid(SYNODIC)) / SYNODIC;
    round2((1.0 - (2.0 * std::f64::consts::PI * phase).cos()) / 2.0)
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

struct Meteor {
    name: &'static str,
    month: u32,
    day: u32,
    zhr: f64,
    favours: &'static str, // north|south|both
}

const METEORS: &[Meteor] = &[
    Meteor { name: "quadrantids", month: 1, day: 3, zhr: 110.0, favours: "north" },
    Meteor { name: "lyrids", month: 4, day: 22, zhr: 18.0, favours: "north" },
    Meteor { name: "eta_aquariids", month: 5, day: 6, zhr: 50.0, favours: "south" },
    Meteor { name: "delta_aquariids", month: 7, day: 30, zhr: 25.0, favours: "south" },
    Meteor { name: "perseids", month: 8, day: 12, zhr: 110.0, favours: "north" },
    Meteor { name: "orionids", month: 10, day: 21, zhr: 20.0, favours: "both" },
    Meteor { name: "leonids", month: 11, day: 17, zhr: 15.0, favours: "both" },
    Meteor { name: "geminids", month: 12, day: 14, zhr: 150.0, favours: "both" },
    Meteor { name: "ursids", month: 12, day: 22, zhr: 10.0, favours: "north" },
];

const SEASONS: &[(&str, u32, u32)] = &[
    ("march_equinox", 3, 20),
    ("june_solstice", 6, 21),
    ("september_equinox", 9, 22),
    ("december_solstice", 12, 21),
];

/// Meteor score: base from typical ZHR, hemisphere bonus/penalty, and a
/// moonlight penalty from the approximate illumination at the peak.
pub fn meteor_score(zhr: f64, favours: &str, hemisphere: &str, illum: f64) -> f64 {
    let mut s = 4.0 + (zhr / 25.0).min(5.5);
    if favours == hemisphere {
        s += 0.7;
    } else if favours != "both" {
        s -= 0.9;
    }
    s -= illum * 2.2;
    round2(s.clamp(0.0, 10.0))
}

pub fn plan(req: &PlanRequest) -> Result<Plan, String> {
    if !(2000..=2100).contains(&req.year) {
        return Err("year out of 2000..2100".into());
    }
    if !(0..=30).contains(&req.lead_days) {
        return Err("lead_days out of 0..30".into());
    }
    if !(0.0..=10.0).contains(&req.min_score) {
        return Err("min_score out of 0..10".into());
    }
    if req.hemisphere != "north" && req.hemisphere != "south" {
        return Err("hemisphere must be north or south".into());
    }
    for c in &req.categories {
        if !["moon", "meteor", "season"].contains(&c.as_str()) {
            return Err(format!("unknown category {c}"));
        }
    }
    let wanted = |c: &str| req.categories.is_empty() || req.categories.iter().any(|x| x == c);
    let jan1 = days_from_civil(req.year, 1, 1);
    let next_jan1 = days_from_civil(req.year + 1, 1, 1);
    let mut raw: Vec<(i64, &'static str, &'static str, f64)> = Vec::new();

    if wanted("moon") {
        // Lunations whose new/full moon falls inside the year.
        let k0 = ((jan1 - epoch_new_moon()) as f64 / SYNODIC).floor() as i64 - 1;
        for k in k0..k0 + 16 {
            let new_day = epoch_new_moon() + (k as f64 * SYNODIC).round() as i64;
            let full_day = epoch_new_moon() + (k as f64 * SYNODIC + SYNODIC / 2.0).round() as i64;
            if (jan1..next_jan1).contains(&new_day) {
                raw.push((new_day, "new_moon", "moon", 8.5));
            }
            if (jan1..next_jan1).contains(&full_day) {
                raw.push((full_day, "full_moon", "moon", 7.0));
            }
        }
    }
    if wanted("meteor") {
        for m in METEORS {
            let day = days_from_civil(req.year, m.month, m.day);
            let illum = moon_illumination(day);
            let score = meteor_score(m.zhr, m.favours, &req.hemisphere, illum);
            raw.push((day, m.name, "meteor", score));
        }
    }
    if wanted("season") {
        for (name, month, day) in SEASONS {
            raw.push((days_from_civil(req.year, *month, *day), name, "season", 7.5));
        }
    }

    let mut events: Vec<SkyEvent> = raw
        .into_iter()
        .filter(|(_, _, _, score)| *score >= req.min_score)
        .map(|(day, name, category, score)| {
            let (_, month, _) = civil_from_days(day);
            SkyEvent {
                date: fmt_date(day),
                month,
                day_of_year: (day - jan1 + 1) as u32,
                name,
                category,
                score,
                reminder: fmt_date(day - req.lead_days),
                moon_illum: moon_illumination(day),
            }
        })
        .collect();
    events.sort_by(|a, b| a.date.cmp(&b.date).then(b.score.partial_cmp(&a.score).unwrap()));
    if events.is_empty() {
        return Err("no events match the filters".into());
    }
    let mut by_month = [0usize; 12];
    for e in &events {
        by_month[(e.month - 1) as usize] += 1;
    }
    let mut best = events[0].clone();
    for e in &events[1..] {
        if e.score > best.score {
            best = e.clone();
        }
    }
    Ok(Plan {
        year: req.year,
        lead_days: req.lead_days,
        hemisphere: req.hemisphere.clone(),
        count: events.len(),
        by_month,
        best_name: best.name.to_string(),
        best_date: best.date.clone(),
        best_score: best.score,
        events,
    })
}

pub fn demo_request() -> PlanRequest {
    PlanRequest {
        year: 2027,
        lead_days: 3,
        min_score: 5.0,
        hemisphere: "south".into(),
        categories: vec!["moon".into(), "meteor".into(), "season".into()],
    }
}

/// iCalendar export: one all-day event per sky event, alarm at reminder lead.
pub fn plan_ics(p: &Plan) -> String {
    let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//ARA 1491 Sky Calendar//EN\r\n");
    for e in &p.events {
        let d = e.date.replace('-', "");
        out.push_str(&format!(
            "BEGIN:VEVENT\r\nUID:{}-{}@ara1491.local\r\nDTSTART;VALUE=DATE:{}\r\nSUMMARY:{} (score {:.2})\r\nBEGIN:VALARM\r\nTRIGGER:-P{}D\r\nACTION:DISPLAY\r\nDESCRIPTION:Reminder\r\nEND:VALARM\r\nEND:VEVENT\r\n",
            e.name, d, d, e.name, e.score, p.lead_days
        ));
    }
    out.push_str("END:VCALENDAR\r\n");
    out
}

pub fn summary_json(p: &Plan) -> String {
    let items: Vec<String> = p
        .events
        .iter()
        .map(|e| {
            format!(
                "{{\"date\":\"{}\",\"month\":{},\"day_of_year\":{},\"name\":\"{}\",\"category\":\"{}\",\"score\":{},\"reminder\":\"{}\",\"moon_illum\":{}}}",
                e.date, e.month, e.day_of_year, e.name, e.category, e.score, e.reminder, e.moon_illum
            )
        })
        .collect();
    let months: Vec<String> = p.by_month.iter().map(|n| n.to_string()).collect();
    format!(
        "{{\"agent\":\"ara1491\",\"reference_date\":\"2026-12-18\",\"year\":{},\"lead_days\":{},\"hemisphere\":\"{}\",\"count\":{},\"by_month\":[{}],\"best\":{{\"name\":\"{}\",\"date\":\"{}\",\"score\":{}}},\"events\":[{}]}}",
        p.year, p.lead_days, p.hemisphere, p.count, months.join(","),
        p.best_name, p.best_date, p.best_score, items.join(",")
    )
}
