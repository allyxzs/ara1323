
//! main.rs — CLI of ARA 1323 Old Photography Explorer (Explorador de Fotografia Antiga).
use std::process::ExitCode;
use ara1323::{chart_svg, demo, demo_text, explore, json};
use ara1323::server::{serve, PORTA_PADRAO, VERSAO};
const HELP: &str = "ARA 1323 · Old Photography Explorer\nDiscovers connections and curiosities in old photography — local and private.\nUsage:\n  ./bin/ara1323 demo [--json] [--lang en|pt|es]\n  ./bin/ara1323 explore exemplo/rede.json [--json]\n  ./bin/ara1323 grafico [out.svg]\n  ./bin/ara1323 serve [--porta 13230]\n  ./bin/ara1323 --version\nInput JSON: {\"from\":\"Daguerre\",\"to\":\"Polaroid\",\"seed\":7,\"nodes\":[...],\"edges\":[[a,b],...]}\n";
fn run() -> Result<(), String> {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new(); let mut skip = false;
    for x in raw { if skip { skip = false; } else if x == "--lang" { skip = true; } else { args.push(x); } }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let rest = &args[1.min(args.len())..];
    match cmd {
        "--version" | "-v" => println!("ara1323 {VERSAO}"),
        "help" | "--help" => print!("{HELP}"),
        "demo" => if rest.iter().any(|x| x == "--json") { println!("{}", demo().stringify()); } else { print!("{}", demo_text()); },
        "explore" => {
            let file = rest.first().ok_or("explore needs a JSON file")?;
            let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
            let result = explore(&json::parse(&text)?)?;
            if rest.iter().any(|x| x == "--json") { println!("{}", result.stringify()); }
            else if let Some(s) = result.get("summary").and_then(|v| v.as_arr()) {
                for line in s { println!("{}", line.as_str().unwrap_or("")); }
            }
        }
        "grafico" => {
            let svg = chart_svg();
            if let Some(file) = rest.first() { std::fs::write(file, svg).map_err(|e| e.to_string())?; }
            else { print!("{svg}"); }
        }
        "serve" => {
            let port = rest.iter().position(|x| x == "--porta")
                .and_then(|i| rest.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(PORTA_PADRAO);
            serve(port).map_err(|e| e.to_string())?;
        }
        other => return Err(format!("unknown command: {other}\n{HELP}")),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE } }
}
