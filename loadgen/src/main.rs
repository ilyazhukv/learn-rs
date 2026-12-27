use std::{env::args, process::ExitCode};

use crate::args::{Config, Parsed, parse, usage};

mod args;

fn main() -> ExitCode {
    let conf = match parse(args().skip(1).collect::<Vec<_>>()) {
        Ok(Parsed::Config(conf)) => conf,
        Ok(Parsed::Help) => {
            println!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Err(err) => {
            eprintln!("{err}\nRun with -h for usage");
            return ExitCode::FAILURE;
        }
    };

    run(conf)
}

fn run(conf: Config) -> ExitCode {
    println!(
        "{}|{}|{}|{}",
        conf.url, conf.requests, conf.concurrency, conf.timeout
    );
    ExitCode::SUCCESS
}
