use ara1491::grafico::chart_svg;
use ara1491::json::parse_request;
use ara1491::nucleo::{demo_request, plan, plan_ics, summary_json, Plan};
use ara1491::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(p: &Plan, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1491 — Calendário do Céu (demo, referência 2026-12-18)",
        "es" => "ARA 1491 — Calendario del Cielo (demo, referencia 2026-12-18)",
        _ => "ARA 1491 — Sky Calendar (demo, reference 2026-12-18)",
    };
    println!("{} · year {} · {} · lead {}d", title, p.year, p.hemisphere, p.lead_days);
    for e in &p.events {
        println!(
            "- {} {:<18} {:<7} score {:>5.2} reminder {} moonlight {:.0}%",
            e.date, e.name, e.category, e.score, e.reminder, e.moon_illum * 100.0
        );
    }
    println!(
        "{} events · best {} on {} ({:.2}) · by month {:?}",
        p.count, p.best_name, p.best_date, p.best_score, p.by_month
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:14910").expect("bind 127.0.0.1:14910");
    println!("ARA 1491 Sky Calendar at http://127.0.0.1:14910");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1491\",\"porta\":14910}");
        } else if first.starts_with("GET /api/demo") {
            let p = plan(&demo_request()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&p));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_request(body).and_then(|r| plan(&r)) {
                Ok(p) => respond(&mut stream, "200 OK", "application/json", &summary_json(&p)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET /api/ics") {
            let p = plan(&demo_request()).unwrap();
            respond(&mut stream, "200 OK", "text/calendar; charset=utf-8", &plan_ics(&p));
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1491 1.0.0"),
        "demo" => show(&plan(&demo_request()).unwrap(), lang),
        "plan" | "planejar" => {
            let path = args.get(1).expect("usage: ara1491 plan exemplo/ano.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let req = parse_request(&raw).expect("parse request");
            show(&plan(&req).expect("plan"), lang);
        }
        "ics" => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("exemplo/ano.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let req = parse_request(&raw).expect("parse request");
            print!("{}", plan_ics(&plan(&req).expect("plan")));
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | ics [file.json] | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
