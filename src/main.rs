#![forbid(unsafe_code)]

//! waybar-themes — waybar theme engine CLI.
//!
//! Commands:
//!   list                  list builtin themes
//!   modules               list styled modules
//!   render <theme>        print style.css + config.jsonc
//!   css <theme>           print style.css only
//!   config <theme>        print config.jsonc only
//!   vars <theme>          print css variable map
//!   demo                  render all themes

use sigmaos_waybar_themes_lib::themes;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("usage: waybar-themes list | modules | render|css|config|vars <theme> | demo");
        return ExitCode::from(2);
    };
    match cmd {
        "list" => {
            for t in themes::builtin_themes() {
                println!("{:<16} {}", t.name, t.description);
            }
            ExitCode::SUCCESS
        }
        "modules" => {
            for m in themes::styled_modules() {
                println!("{m}");
            }
            ExitCode::SUCCESS
        }
        "render" | "css" | "config" | "vars" => {
            let Some(name) = args.get(1) else {
                eprintln!("usage: waybar-themes {cmd} <theme>");
                return ExitCode::from(2);
            };
            let theme = match themes::get_theme(name) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            match cmd {
                "render" => {
                    match themes::render_css(&theme) {
                        Ok(css) => println!("{css}"),
                        Err(e) => {
                            eprintln!("error: {e}");
                            return ExitCode::FAILURE;
                        }
                    }
                    println!("// --- config.jsonc ---\n{}", themes::render_config(&theme));
                }
                "css" => match themes::render_css(&theme) {
                    Ok(css) => println!("{css}"),
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                "config" => println!("{}", themes::render_config(&theme)),
                "vars" => {
                    for (k, v) in themes::css_variables(&theme.palette) {
                        println!("{k}: {v}");
                    }
                }
                _ => unreachable!(),
            }
            ExitCode::SUCCESS
        }
        "demo" => {
            let mut ok = true;
            for t in themes::builtin_themes() {
                match themes::render_css(&t) {
                    Ok(css) => println!(
                        "{}: css={}B config={}B modules={}",
                        t.name,
                        css.len(),
                        themes::render_config(&t).len(),
                        themes::styled_modules().len()
                    ),
                    Err(e) => {
                        println!("{}: ERROR {e}", t.name);
                        ok = false;
                    }
                }
            }
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    }
}
