//! CLI of ARA 1119 Mental Health Plan (Plano de Saúde Mental).
//!   bin/ara1119 demo [--json] | plan exemplo/plano.json [--json]
//!   bin/ara1119 grafico [file.svg] | serve | --version
//! Not therapy, diagnosis or treatment. In crisis, seek professional
//! help or your local emergency services.
use std::process::ExitCode;

use ara1119::grafico::gerar_grafico;
use ara1119::nucleo::{build_plan, demo_plan, parse_plan_json, plan_json, report};
use ara1119::servidor::serve;
use ara1119::{PORTA, VERSAO};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let json = args.iter().any(|a| a == "--json");
    let file = args.iter().skip(1).find(|a| !a.starts_with("--")).cloned();
    match cmd {
        "--version" | "-v" | "version" => println!("ara1119 {}", VERSAO),
        "help" | "--help" | "-h" => println!(
            "ARA 1119 · Mental Health Plan {}\nA path of stepping stones — local and private. Not therapy, diagnosis or treatment.\n\nUsage:\n  ./bin/ara1119 demo                        offline demo (fictional plan)\n  ./bin/ara1119 demo --json                 the same demo as JSON\n  ./bin/ara1119 plan exemplo/plano.json     build a plan from a JSON file\n  ./bin/ara1119 plan file.json --json       full plan as JSON\n  ./bin/ara1119 grafico                     print assets/grafico.svg\n  ./bin/ara1119 grafico out.svg             write the chart to out.svg\n  ./bin/ara1119 serve                       plan page at http://127.0.0.1:{}/\n  ./bin/ara1119 --version                   version\n\nInput JSON: {{\"focus\":\"calm\",\"weeks\":6,\"minutesPerDay\":10,\"daysPerWeek\":4,\"startLevel\":2}}\nfocus: sleep, movement, calm, social, routine. In crisis, seek professional help or local emergency services.",
            VERSAO, PORTA),
        "demo" => {
            let p = demo_plan();
            if json { println!("{}", plan_json(&p)); }
            else { print!("{}", report(&p, "demo (fictional plan)")); }
        }
        "plan" => {
            let Some(path) = file else {
                eprintln!("usage: ara1119 plan <plano.json> [--json]");
                return ExitCode::from(2);
            };
            let body = match std::fs::read_to_string(&path) {
                Ok(b) => b,
                Err(e) => { eprintln!("error: could not read {}: {}", path, e); return ExitCode::from(1); }
            };
            match parse_plan_json(&body).and_then(build_plan) {
                Ok(p) => {
                    if json { println!("{}", plan_json(&p)); }
                    else { print!("{}", report(&p, &path)); }
                }
                Err(e) => { eprintln!("error: {}", e); return ExitCode::from(1); }
            }
        }
        "grafico" => {
            let svg = gerar_grafico();
            match file {
                Some(path) => {
                    if let Err(e) = std::fs::write(&path, svg) {
                        eprintln!("error: {}", e);
                        return ExitCode::from(1);
                    }
                    println!("wrote {}", path);
                }
                None => print!("{}", svg),
            }
        }
        "serve" => {
            if let Err(e) = serve(PORTA) {
                eprintln!("error: {}", e);
                return ExitCode::from(1);
            }
        }
        other => {
            eprintln!("unknown command: {}", other);
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
