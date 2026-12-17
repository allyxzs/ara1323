
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use ara1323::{chart_svg, demo, explore, json};
use ara1323::server::serve_on;
use ara1323::web::PAGINA_HTML;

#[test]
fn demo_path_is_shortest_and_deterministic() {
    assert_eq!(demo(), demo());
    let d = demo();
    let path: Vec<&str> = d.get("path").unwrap().as_arr().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(path, ["Daguerre", "Paris", "Kodak", "Eastman", "Polaroid"]);
    assert_eq!(d.get("hops").unwrap().as_num(), Some(4.0));
    assert_eq!(d.get("components").unwrap().as_num(), Some(1.0));
}
#[test]
fn hub_ranking_puts_kodak_first() {
    let d = demo();
    let hubs = d.get("hubs").unwrap().as_arr().unwrap();
    assert_eq!(hubs[0].get("node").unwrap().as_str(), Some("Kodak"));
    assert_eq!(hubs[0].get("degree").unwrap().as_num(), Some(3.0));
}
#[test]
fn disconnected_graph_has_empty_path_and_two_components() {
    let v = json::parse(r#"{"from":"A","to":"D","nodes":["A","B","C","D"],"edges":[["A","B"],["C","D"]]}"#).unwrap();
    let r = explore(&v).unwrap();
    assert!(r.get("path").unwrap().as_arr().unwrap().is_empty());
    assert_eq!(r.get("components").unwrap().as_num(), Some(2.0));
}
#[test]
fn curiosity_is_seeded() {
    let a = explore(&json::parse(r#"{"from":"A","to":"A","seed":3,"nodes":["A"],"edges":[]}"#).unwrap()).unwrap();
    let b = explore(&json::parse(r#"{"from":"A","to":"A","seed":3,"nodes":["A"],"edges":[]}"#).unwrap()).unwrap();
    assert_eq!(a.get("curiosity"), b.get("curiosity"));
}
#[test]
fn invalid_inputs_are_rejected() {
    for bad in [r#"{"from":"X","to":"A","nodes":["A"],"edges":[]}"#,
                r#"{"from":"A","to":"A","nodes":["A"],"edges":[["A","Z"]]}"#,
                r#"{"from":"A","to":"A","nodes":[],"edges":[]}"#, r#"{}"#] {
        assert!(explore(&json::parse(bad).unwrap()).is_err(), "{bad}");
    }
    assert!(json::parse("{nope").is_err());
}
#[test]
fn json_roundtrip_with_escapes_and_unicode() {
    let v = json::parse(r#"{"a":"fotografía \"antiga\"","b":[1,2.5,true,null]}"#).unwrap();
    assert_eq!(json::parse(&v.stringify()).unwrap(), v);
}
#[test]
fn chart_is_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("Kodak"));
}
#[test]
fn i18n_dictionaries_share_keys() {
    let start = PAGINA_HTML.find(r#"<script id="i18n-data" type="application/json">"#).unwrap();
    let rest = &PAGINA_HTML[start..];
    let json_text = &rest[rest.find('>').unwrap() + 1..rest.find("</script>").unwrap()];
    let data = json::parse(json_text).unwrap();
    let keys = |lang: &str| { let mut k: Vec<String> = match data.get(lang).unwrap() {
        json::Value::Obj(p) => p.iter().map(|(k, _)| k.clone()).collect(), _ => vec![] }; k.sort(); k };
    assert_eq!(keys("pt"), keys("en"));
    assert_eq!(keys("es"), keys("en"));
    for lang in ["en", "pt", "es"] {
        if let json::Value::Obj(p) = data.get(lang).unwrap() {
            for (_, v) in p { assert!(!v.as_str().unwrap().trim().is_empty()); }
        }
    }
}
#[test]
fn page_selector_default_localstorage_no_external() {
    for l in ["en", "pt", "es"] { assert!(PAGINA_HTML.contains(&format!("data-lang=\"{l}\""))); }
    assert!(PAGINA_HTML.contains("localStorage.getItem(\"ara1323-lang\") || \"en\""));
    assert!(PAGINA_HTML.contains("localStorage.setItem(\"ara1323-lang\""));
    assert!(PAGINA_HTML.contains("<html lang=\"en\">"));
    assert!(!PAGINA_HTML.contains("http://") && !PAGINA_HTML.contains("https://"));
}
#[test]
fn readmes_link_each_other() {
    let files = ["README.md", "README.pt-BR.md", "README.es.md"];
    for f in files {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("{f} missing"));
        for other in files { if other != f { assert!(text[..600.min(text.len())].contains(other), "{f} -> {other}"); } }
        assert!(text.contains("assets/demo.gif"));
    }
}
fn http(port: u16, request: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.write_all(request.as_bytes()).unwrap();
    let mut out = String::new(); s.read_to_string(&mut out).unwrap(); out
}
#[test]
fn http_api_health_demo_explore_and_400() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || serve_on(listener));
    let health = http(port, "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(health.contains("200") && health.contains("\"agente\":\"ara1323\"") && health.contains("\"porta\":13230"), "{health}");
    let demo_resp = http(port, "GET /api/demo HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(demo_resp.contains("\"hops\":4"), "{demo_resp}");
    let body = r#"{"from":"A","to":"B","nodes":["A","B"],"edges":[["A","B"]]}"#;
    let ok = http(port, &format!("POST /api/explore HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\n\r\n{body}", body.len()));
    assert!(ok.contains("200") && ok.contains("\"hops\":1"), "{ok}");
    let bad = http(port, "POST /api/explore HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 5\r\n\r\n{nope");
    assert!(bad.contains("400"), "{bad}");
    let home = http(port, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(home.contains("ARA 1323"));
}
