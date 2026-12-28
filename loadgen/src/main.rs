use std::{
    env::args,
    io::{Read, Write},
    net::TcpStream,
    process::ExitCode,
    time::{Duration, Instant},
};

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
    let addr = match conf.url.as_str().strip_prefix("http://") {
        Some(addr) => addr,
        None => {
            eprintln!("Err url.strip_prefix");
            return ExitCode::FAILURE;
        }
    };

    let (host_port, path) = match addr.split_once('/') {
        Some((hp, p)) => (hp, p),
        None => (addr, ""),
    };

    let http_req =
        format!("GET /{path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n");
    let mut buf = Vec::new();

    let start = Instant::now();

    let mut stream = match TcpStream::connect(host_port) {
        Ok(stream) => stream,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(err) = stream.set_read_timeout(Some(Duration::from_millis(conf.timeout))) {
        eprintln!("{err}");
        return ExitCode::FAILURE;
    }

    if let Err(err) = stream.write_all(http_req.as_bytes()) {
        eprintln!("{err}");
        return ExitCode::FAILURE;
    }

    let size = match stream.read_to_end(&mut buf) {
        Ok(size) => size,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    };

    let finish = start.elapsed();

    println!("Size: {}\nTime: {:?}", size, finish);
    println!("Response: {:?}", buf);

    ExitCode::SUCCESS
}
