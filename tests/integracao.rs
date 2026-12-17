use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use ara1119::grafico::gerar_grafico;
use ara1119::nucleo::{build_plan, demo_plan, parse_plan_json, plan_json, PlanInput};
use ara1119::servidor::serve_on;
use ara1119::web::{DICTS_JSON, PAGE};

fn input(focus: &str, weeks: u32, minutes: u32, days: u32, level: u32) -> PlanInput {
    PlanInput { focus: focus.into(), weeks, minutes_per_day: minutes,
                days_per_week: days, start_level: level }
}

#[test]
fn demo_plan_is_gradual_and_known() {
    let p = demo_plan();
    assert_eq!(p, demo_plan());
    let minutes: Vec<u32> = p.weeks.iter().map(|w| w.minutes_per_day).collect();
    assert_eq!(minutes, vec![6, 7, 8, 9, 10, 11]);
    assert_eq!(p.total_minutes, 204);
    assert_eq!(p.total_sessions, 24);
    assert_eq!(p.weeks[2].milestone, "halfway");
    assert_eq!(p.weeks[5].milestone, "final");
    assert!(p.weeks.iter().all(|w| w.rest_days == 3));
}

#[test]
fn growth_is_capped_and_never_jumps() {
    let p = build_plan(input("movement", 12, 30, 7, 5)).unwrap();
    assert!(p.weeks.iter().all(|w| w.minutes_per_day <= 60));
    for pair in p.weeks.windows(2) {
        assert!(pair[1].minutes_per_day >= pair[0].minutes_per_day);
        assert!(pair[1].minutes_per_day <= pair[0].minutes_per_day + 6);
    }
    assert!(p.weeks.iter().all(|w| w.intensity <= 5));
}

#[test]
fn validation_rejects_out_of_range() {
    assert!(build_plan(input("x", 6, 10, 4, 2)).is_err());
    assert!(build_plan(input("calm", 1, 10, 4, 2)).is_err());
    assert!(build_plan(input("calm", 6, 3, 4, 2)).is_err());
    assert!(build_plan(input("calm", 6, 10, 8, 2)).is_err());
    assert!(build_plan(input("calm", 6, 10, 4, 6)).is_err());
    assert!(parse_plan_json("{}").is_err());
    assert!(parse_plan_json("{\"focus\":\"calm\"}").is_err());
}

#[test]
fn json_roundtrip_shape() {
    let parsed = parse_plan_json(
        "{\"focus\":\"sleep\",\"weeks\":4,\"minutesPerDay\":15,\"daysPerWeek\":5,\"startLevel\":3}").unwrap();
    let p = build_plan(parsed).unwrap();
    let json = plan_json(&p);
    assert!(json.contains("\"focus\":\"sleep\""));
    assert!(json.contains("\"totalMinutes\""));
    assert_eq!(p.weeks[0].minutes_per_day, 15); // level 3 starts at target
}

#[test]
fn chart_is_deterministic() {
    let svg = gerar_grafico();
    assert_eq!(svg, gerar_grafico());
    assert!(svg.contains("ARA 1119"));
    assert_eq!(svg.matches("min</text>").count(), 6);
}

fn http(port: u16, request: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.write_all(request.as_bytes()).unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out
}

#[test]
fn http_contract() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || serve_on(listener));
    let health = http(port, "GET /api/health HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(health.contains("200"), "{}", health);
    assert!(health.contains("{\"ok\":true,\"agente\":\"ara1119\",\"porta\":11190}"));
    let demo = http(port, "GET /api/demo HTTP/1.1\r\nhost: x\r\n\r\n");
    assert!(demo.contains("\"totalMinutes\":204"));
    let body = "{\"focus\":\"calm\",\"weeks\":2,\"minutesPerDay\":5,\"daysPerWeek\":3,\"startLevel\":1}";
    let req = format!("POST /api/plan HTTP/1.1\r\nhost: x\r\ncontent-length: {}\r\n\r\n{}", body.len(), body);
    assert!(http(port, &req).contains("200"));
    let bad = "POST /api/plan HTTP/1.1\r\nhost: x\r\ncontent-length: 2\r\n\r\n{}";
    assert!(http(port, bad).contains("400"));
    assert!(http(port, "GET /nope HTTP/1.1\r\nhost: x\r\n\r\n").contains("404"));
}

fn keys_of(segment: &str) -> Vec<String> {
    segment.split("\":\"").skip(1)
        .filter_map(|part| part.rsplit('"').nth(1).map(|s| s.to_string()))
        .collect()
}

#[test]
fn i18n_dicts_share_key_set() {
    let en_end = DICTS_JSON.find(",\"pt\":{").unwrap();
    let pt_end = DICTS_JSON.find(",\"es\":{").unwrap();
    let en = keys_of(&DICTS_JSON[..en_end]);
    let pt = keys_of(&DICTS_JSON[en_end..pt_end]);
    let es = keys_of(&DICTS_JSON[pt_end..]);
    assert!(en.len() > 30, "en keys: {}", en.len());
    assert_eq!(en.len(), pt.len());
    assert_eq!(en.len(), es.len());
    // crisis notice in all 3 languages
    assert!(DICTS_JSON.contains("emergency services right now"));
    assert!(DICTS_JSON.contains("emergência local agora mesmo"));
    assert!(DICTS_JSON.contains("emergencia locales ahora mismo"));
}

#[test]
fn page_has_selector_default_and_no_cdn() {
    for lang in ["en", "pt", "es"] {
        assert!(PAGE.contains(&format!("data-lang=\"{}\"", lang)));
    }
    assert!(PAGE.contains("localStorage.getItem(\"ara1119-lang\") || \"en\""));
    assert!(PAGE.contains("localStorage.setItem(\"ara1119-lang\""));
    assert!(PAGE.contains("<html lang=\"en\">"));
    assert!(!PAGE.contains("https://"), "no external resources/CDN");
    assert!(!PAGE.contains("http://"), "no external resources/CDN");
}

#[test]
fn readmes_link_each_other() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        let head = &text[..text.len().min(1200)];
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != f {
                assert!(head.contains(other), "{} must link {}", f, other);
            }
        }
        assert!(text.contains("assets/demo.gif"));
        assert!(text.contains("127.0.0.1:11190"));
    }
}
