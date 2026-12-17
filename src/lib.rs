
//! ARA 1323 Old Photography Explorer — connections & curiosities in a small
//! graph of people/processes/places. Std-only Rust, hand-written JSON.
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

pub mod json {
    #[derive(Debug, Clone, PartialEq)]
    pub enum Value { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Value>), Obj(Vec<(String, Value)>) }
    impl Value {
        pub fn get(&self, key: &str) -> Option<&Value> {
            if let Value::Obj(pairs) = self { pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v) } else { None }
        }
        pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
        pub fn as_arr(&self) -> Option<&Vec<Value>> { if let Value::Arr(a) = self { Some(a) } else { None } }
        pub fn as_num(&self) -> Option<f64> { if let Value::Num(n) = self { Some(*n) } else { None } }
        pub fn stringify(&self) -> String {
            match self {
                Value::Null => "null".into(),
                Value::Bool(b) => b.to_string(),
                Value::Num(n) => if n.fract() == 0.0 { format!("{}", *n as i64) } else { format!("{n}") },
                Value::Str(s) => format!("\"{}\"", escape(s)),
                Value::Arr(a) => format!("[{}]", a.iter().map(|v| v.stringify()).collect::<Vec<_>>().join(",")),
                Value::Obj(p) => format!("{{{}}}", p.iter().map(|(k, v)| format!("\"{}\":{}", escape(k), v.stringify())).collect::<Vec<_>>().join(",")),
            }
        }
    }
    pub fn escape(s: &str) -> String {
        s.chars().flat_map(|c| match c {
            '"' => vec!['\\', '"'], '\\' => vec!['\\', '\\'],
            '\n' => vec!['\\', 'n'], '\r' => vec!['\\', 'r'], '\t' => vec!['\\', 't'],
            c if (c as u32) < 0x20 => format!("\\u{:04x}", c as u32).chars().collect(),
            c => vec![c],
        }).collect()
    }
    pub fn parse(input: &str) -> Result<Value, String> {
        let chars: Vec<char> = input.chars().collect();
        let mut i = 0usize;
        let v = value(&chars, &mut i)?;
        ws(&chars, &mut i);
        if i != chars.len() { return Err("trailing characters after JSON value".into()); }
        Ok(v)
    }
    fn ws(c: &[char], i: &mut usize) { while *i < c.len() && c[*i].is_whitespace() { *i += 1; } }
    fn value(c: &[char], i: &mut usize) -> Result<Value, String> {
        ws(c, i);
        match c.get(*i) {
            Some('{') => { *i += 1; let mut pairs = Vec::new(); ws(c, i);
                if c.get(*i) == Some(&'}') { *i += 1; return Ok(Value::Obj(pairs)); }
                loop { let k = match value(c, i)? { Value::Str(s) => s, _ => return Err("object key must be a string".into()) };
                    ws(c, i); if c.get(*i) != Some(&':') { return Err("expected ':' in object".into()); } *i += 1;
                    pairs.push((k, value(c, i)?)); ws(c, i);
                    match c.get(*i) { Some(',') => *i += 1, Some('}') => { *i += 1; break; } _ => return Err("expected ',' or '}'".into()) } }
                Ok(Value::Obj(pairs)) }
            Some('[') => { *i += 1; let mut items = Vec::new(); ws(c, i);
                if c.get(*i) == Some(&']') { *i += 1; return Ok(Value::Arr(items)); }
                loop { items.push(value(c, i)?); ws(c, i);
                    match c.get(*i) { Some(',') => *i += 1, Some(']') => { *i += 1; break; } _ => return Err("expected ',' or ']'".into()) } }
                Ok(Value::Arr(items)) }
            Some('"') => Ok(Value::Str(string(c, i)?)),
            Some('t') => lit(c, i, "true", Value::Bool(true)),
            Some('f') => lit(c, i, "false", Value::Bool(false)),
            Some('n') => lit(c, i, "null", Value::Null),
            Some(ch) if *ch == '-' || ch.is_ascii_digit() => number(c, i),
            _ => Err("unexpected character in JSON".into()),
        }
    }
    fn lit(c: &[char], i: &mut usize, word: &str, v: Value) -> Result<Value, String> {
        for ch in word.chars() { if c.get(*i) != Some(&ch) { return Err(format!("invalid literal, expected {word}")); } *i += 1; }
        Ok(v)
    }
    fn number(c: &[char], i: &mut usize) -> Result<Value, String> {
        let start = *i;
        while *i < c.len() && "-+0123456789.eE".contains(c[*i]) { *i += 1; }
        let s: String = c[start..*i].iter().collect();
        s.parse::<f64>().map(Value::Num).map_err(|_| format!("invalid number '{s}'"))
    }
    fn string(c: &[char], i: &mut usize) -> Result<String, String> {
        *i += 1; let mut out = String::new();
        loop {
            match c.get(*i) {
                None => return Err("unterminated string".into()),
                Some('"') => { *i += 1; return Ok(out); }
                Some('\\') => { *i += 1;
                    match c.get(*i) {
                        Some('n') => out.push('\n'), Some('t') => out.push('\t'),
                        Some('r') => out.push('\r'), Some('"') => out.push('"'),
                        Some('\\') => out.push('\\'), Some('/') => out.push('/'),
                        Some('u') => { let hex: String = c.get(*i + 1..*i + 5).ok_or("bad \\u escape")?.iter().collect();
                            let code = u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u escape")?;
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}')); *i += 4; }
                        _ => return Err("bad escape in string".into()),
                    } *i += 1; }
                Some(ch) => { out.push(*ch); *i += 1; }
            }
        }
    }
    pub fn s(v: &str) -> Value { Value::Str(v.to_string()) }
    pub fn n(v: f64) -> Value { Value::Num(v) }
    pub fn arr(items: Vec<Value>) -> Value { Value::Arr(items) }
    pub fn obj(pairs: Vec<(&str, Value)>) -> Value { Value::Obj(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()) }
}

pub const CURIOSITIES: &[&str] = &[
    "The first permanent photograph (1826/27) needed an exposure of about eight hours.",
    "Daguerreotypes are mirror images: text in them reads backwards.",
    "Kodak's 1888 slogan was 'You press the button, we do the rest'.",
    "Autochrome colour plates used dyed potato-starch grains as a colour filter.",
    "The Leica took its name from Leitz Camera and used 35mm cinema film.",
    "Edwin Land's daughter asked why she could not see the photo right away — Polaroid followed.",
    "Victorian studios used head braces to keep sitters still for long exposures.",
    "Albumen prints are coated with egg white; a big studio used thousands of eggs a day.",
];

pub fn explore(input: &json::Value) -> Result<json::Value, String> {
    let nodes_v = input.get("nodes").and_then(|v| v.as_arr()).ok_or("input needs \"nodes\":[...]")?;
    let edges_v = input.get("edges").and_then(|v| v.as_arr()).ok_or("input needs \"edges\":[[a,b],...]")?;
    let from = input.get("from").and_then(|v| v.as_str()).ok_or("input needs \"from\"")?.to_string();
    let to = input.get("to").and_then(|v| v.as_str()).ok_or("input needs \"to\"")?.to_string();
    let seed = input.get("seed").and_then(|v| v.as_num()).unwrap_or(0.0) as i64;
    let mut nodes: Vec<String> = Vec::new();
    for n in nodes_v { let name = n.as_str().ok_or("node names must be strings")?.to_string();
        if !nodes.contains(&name) { nodes.push(name); } }
    if nodes.is_empty() || nodes.len() > 200 { return Err("nodes must have 1..=200 entries".into()); }
    let mut adj: BTreeMap<String, Vec<String>> = nodes.iter().map(|n| (n.clone(), Vec::new())).collect();
    let mut edge_count = 0usize;
    for e in edges_v {
        let pair = e.as_arr().ok_or("each edge must be [a,b]")?;
        if pair.len() != 2 { return Err("each edge must be [a,b]".into()); }
        let (a, b) = (pair[0].as_str().ok_or("edge endpoints must be strings")?,
                      pair[1].as_str().ok_or("edge endpoints must be strings")?);
        if !adj.contains_key(a) || !adj.contains_key(b) { return Err(format!("edge references unknown node: {a} - {b}")); }
        if a != b && !adj[a].contains(&b.to_string()) {
            adj.get_mut(a).unwrap().push(b.to_string());
            adj.get_mut(b).unwrap().push(a.to_string());
            edge_count += 1;
        }
    }
    for list in adj.values_mut() { list.sort(); }
    if !adj.contains_key(&from) { return Err(format!("unknown \"from\" node: {from}")); }
    if !adj.contains_key(&to) { return Err(format!("unknown \"to\" node: {to}")); }
    // BFS shortest path
    let mut prev: HashMap<String, String> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::from([from.clone()]);
    let mut queue: VecDeque<String> = VecDeque::from([from.clone()]);
    while let Some(cur) = queue.pop_front() {
        if cur == to { break; }
        for next in &adj[&cur] { if seen.insert(next.clone()) { prev.insert(next.clone(), cur.clone()); queue.push_back(next.clone()); } }
    }
    let path: Vec<String> = if seen.contains(&to) {
        let mut p = vec![to.clone()]; let mut cur = to.clone();
        while cur != from { cur = prev[&cur].clone(); p.push(cur.clone()); }
        p.reverse(); p
    } else { Vec::new() };
    // components
    let mut visited: HashSet<String> = HashSet::new(); let mut components = 0usize;
    for n in &nodes { if visited.insert(n.clone()) { components += 1;
        let mut q: VecDeque<String> = VecDeque::from([n.clone()]);
        while let Some(cur) = q.pop_front() { for next in &adj[&cur] { if visited.insert(next.clone()) { q.push_back(next.clone()); } } } } }
    let mut hubs: Vec<(String, usize)> = adj.iter().map(|(n, l)| (n.clone(), l.len())).collect();
    hubs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let curiosity = CURIOSITIES[(seed.unsigned_abs() as usize) % CURIOSITIES.len()];
    let hops = if path.is_empty() { 0 } else { path.len() - 1 };
    let mut summary = vec![
        if path.is_empty() { format!("No connection path from {from} to {to} in this graph.") }
        else { format!("Path {from} -> {to}: {} ({hops} hops)", path.join(" -> ")) },
        format!("Best-connected hub: {} (degree {}).", hubs[0].0, hubs[0].1),
        format!("Curiosity (seed {seed}): {curiosity}"),
    ];
    summary.push(format!("Graph: {} nodes, {} edges, {} component(s).", nodes.len(), edge_count, components));
    Ok(json::obj(vec![
        ("agente", json::s("ara1323")), ("from", json::s(&from)), ("to", json::s(&to)),
        ("path", json::arr(path.iter().map(|p| json::s(p)).collect())),
        ("hops", json::n(hops as f64)), ("components", json::n(components as f64)),
        ("hubs", json::arr(hubs.iter().map(|(n, d)| json::obj(vec![("node", json::s(n)), ("degree", json::n(*d as f64))])).collect())),
        ("curiosity", json::s(curiosity)),
        ("stats", json::obj(vec![("nodes", json::n(nodes.len() as f64)), ("edges", json::n(edge_count as f64)),
            ("hops", json::n(hops as f64)), ("components", json::n(components as f64))])),
        ("summary", json::arr(summary.iter().map(|s| json::s(s)).collect())),
    ]))
}

pub fn demo_input() -> json::Value {
    json::parse(r#"{"from":"Daguerre","to":"Polaroid","seed":7,
      "nodes":["Daguerre","Talbot","Paris","Kodak","Leica","Polaroid","Eastman","Land"],
      "edges":[["Daguerre","Paris"],["Talbot","Paris"],["Paris","Kodak"],["Kodak","Eastman"],
               ["Kodak","Leica"],["Leica","Polaroid"],["Polaroid","Land"],["Eastman","Polaroid"]]}"#).unwrap()
}
pub fn demo() -> json::Value { explore(&demo_input()).unwrap() }
pub fn demo_text() -> String {
    let d = demo();
    let mut lines = vec!["ARA 1323 · Old Photography Explorer — offline demo (fictional fixed graph)".to_string()];
    if let Some(s) = d.get("summary").and_then(|v| v.as_arr()) {
        lines.extend(s.iter().filter_map(|v| v.as_str().map(str::to_string)));
    }
    lines.join("\n") + "\n"
}
pub fn chart_svg() -> String {
    let d = demo();
    let hubs = d.get("hubs").and_then(|v| v.as_arr()).cloned().unwrap_or_default();
    let mut rows = String::new();
    for (i, h) in hubs.iter().enumerate() {
        let name = h.get("node").and_then(|v| v.as_str()).unwrap_or("?");
        let degree = h.get("degree").and_then(|v| v.as_num()).unwrap_or(0.0);
        let (y, w) = (56 + i * 44, (degree * 110.0) as i64);
        rows += &format!("<text x=\"16\" y=\"{}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#fff1f1\">{name}</text><rect x=\"240\" y=\"{y}\" width=\"{w}\" height=\"24\" rx=\"6\" fill=\"#f87171\"/><text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"14\" fill=\"#f87171\">{degree:.0}</text>\n", y + 18, 252 + w, y + 18);
    }
    let h = 80 + hubs.len() * 44;
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {h}\" width=\"760\" height=\"{h}\">\n<rect width=\"760\" height=\"{h}\" fill=\"#180404\"/><text x=\"16\" y=\"34\" font-family=\"sans-serif\" font-size=\"20\" font-weight=\"bold\" fill=\"#fff1f1\">ARA 1323 · hub degrees</text>\n{rows}</svg>\n")
}

pub mod web;
pub mod server;
