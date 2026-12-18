use ara1491::grafico::chart_svg;
use ara1491::json::parse_request;
use ara1491::nucleo::{
    civil_from_days, days_from_civil, demo_request, meteor_score, moon_illumination, plan,
    plan_ics, summary_json, PlanRequest,
};
use ara1491::web::PAGE;

#[test]
fn date_roundtrip() {
    for (y, m, d) in [(2000, 1, 6), (2027, 2, 28), (2028, 2, 29), (2099, 12, 31)] {
        assert_eq!(civil_from_days(days_from_civil(y, m, d)), (y, m, d));
    }
    assert_eq!(days_from_civil(2027, 1, 4) - days_from_civil(2027, 1, 1), 3);
}

#[test]
fn moon_illumination_bounds() {
    // 2000-01-06 was a new moon: near 0. Half a cycle later: near 1.
    assert!(moon_illumination(days_from_civil(2000, 1, 6)) < 0.05);
    assert!(moon_illumination(days_from_civil(2000, 1, 21)) > 0.9);
}

#[test]
fn demo_plan_shape() {
    let p = plan(&demo_request()).unwrap();
    assert_eq!(p.year, 2027);
    assert!(p.count >= 30, "count {}", p.count);
    assert_eq!(p.by_month.iter().sum::<usize>(), p.count);
    assert!(p.events.iter().all(|e| e.date.starts_with("2027-")));
    assert!(p.events.windows(2).all(|w| w[0].date <= w[1].date));
    assert!(p.events.iter().any(|e| e.name == "geminids"));
    assert!(p.events.iter().any(|e| e.category == "moon"));
    assert!(p.best_score >= 8.5);
}

#[test]
fn reminders_and_filters() {
    let req = PlanRequest {
        year: 2027,
        lead_days: 7,
        min_score: 0.0,
        hemisphere: "north".into(),
        categories: vec!["season".into()],
    };
    let p = plan(&req).unwrap();
    assert_eq!(p.count, 4);
    let eq = p.events.iter().find(|e| e.name == "march_equinox").unwrap();
    assert_eq!(eq.date, "2027-03-20");
    assert_eq!(eq.reminder, "2027-03-13");
}

#[test]
fn hemisphere_and_moonlight_scoring() {
    // Perseids favour the north; moonlight always hurts.
    assert!(meteor_score(110.0, "north", "north", 0.0) > meteor_score(110.0, "north", "south", 0.0));
    assert!(meteor_score(110.0, "both", "south", 0.0) > meteor_score(110.0, "both", "south", 1.0));
    assert!(meteor_score(150.0, "both", "south", 0.0) <= 10.0);
}

#[test]
fn errors() {
    let mut req = demo_request();
    req.year = 1999;
    assert!(plan(&req).is_err());
    req = demo_request();
    req.hemisphere = "equator".into();
    assert!(plan(&req).is_err());
    req = demo_request();
    req.categories = vec!["eclipse".into()];
    assert!(plan(&req).is_err());
    req = demo_request();
    req.min_score = 10.0;
    assert!(plan(&req).is_err());
    assert!(parse_request("{}").is_err());
}

#[test]
fn parse_example_json_and_ics() {
    let raw = std::fs::read_to_string("exemplo/ano.json").unwrap();
    let req = parse_request(&raw).unwrap();
    assert_eq!(req.year, 2027);
    assert_eq!(req.categories.len(), 3);
    let p = plan(&req).unwrap();
    assert!(summary_json(&p).contains("\"agent\":\"ara1491\""));
    let ics = plan_ics(&p);
    assert!(ics.contains("BEGIN:VCALENDAR"));
    assert_eq!(ics.matches("BEGIN:VEVENT").count(), p.count);
    assert!(ics.contains("TRIGGER:-P3D"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("ARA 1491"));
    assert!(chart_svg().contains("#7dd3fc"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1491-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "wheel", "calendar", "build", "limits",
                "new_moon", "geminids", "march_equinox", "months"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "14910"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
