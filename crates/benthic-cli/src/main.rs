//! The `benthic` command: `benthic init [--preset <code>] [--kit-path <dir>]`.

mod init;
mod skill;

use std::path::PathBuf;

const HELP: &str = "benthic: start a Rust app in a Benthic look, or bring Benthic into one.

  benthic init [--preset <code>]   in an empty folder: a new app; in a Rust project: adds the kit
                                   (make a code on https://sagistiki.github.io/benthic/builder/)
  benthic --version
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--version" | "-V") => println!("benthic {}", env!("CARGO_PKG_VERSION")),
        Some("init") => std::process::exit(init_command(&args[1..])),
        Some("--help" | "-h" | "help") | None => print!("{HELP}"),
        Some(other) => {
            eprintln!("benthic does not know \"{other}\".\n\n{HELP}");
            std::process::exit(2);
        }
    }
}

fn init_command(args: &[String]) -> i32 {
    let mut code = benthic_preset::Words::default().code();
    let mut kit_path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match (args[i].as_str(), args.get(i + 1)) {
            ("--preset", Some(value)) => code = value.clone(),
            ("--kit-path", Some(value)) => kit_path = Some(PathBuf::from(value)),
            (flag, _) => {
                eprintln!("benthic init does not know \"{flag}\" (or it needs a value).\n\n{HELP}");
                return 2;
            }
        }
        i += 2;
    }
    let words = match benthic_preset::parse(&code) {
        Ok(words) => words,
        Err(e) => {
            eprintln!("The preset \"{code}\" could not be read: {e}.");
            return 1;
        }
    };
    let dir = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("benthic could not see this folder: {e}");
            return 1;
        }
    };
    let offline = std::env::var("BENTHIC_CLI_OFFLINE").is_ok_and(|v| v == "1");
    match init::run(&init::Init {
        dir: &dir,
        code: words.code(),
        kit_path: kit_path.as_deref(),
        offline,
    }) {
        Ok(said) => {
            print!("{said}");
            0
        }
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}
