fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args();
    let program = args.next().unwrap_or_else(|| "payments_engine".to_string());
    let input_path = match (args.next(), args.next()) {
        (Some(path), None) => path,
        _ => {
            return Err(format!(
                "usage: {program} -- transactions.csv > accounts.csv"
            ));
        }
    };

    let input = std::fs::File::open(&input_path)
        .map_err(|error| format!("failed to open input file '{input_path}': {error}"))?;
    let stdout = std::io::stdout();

    payments_engine::application::run(input, stdout.lock()).map_err(|error| format!("{error:?}"))
}
