use std::{
    env::args,
    io::{Read, Write},
    net::TcpStream,
    process::ExitCode,
    time::{Duration, Instant},
};

use crate::{
    args::{Config, Parsed, parse, usage},
    calc::calculate_result,
};

mod args;
mod calc;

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

    if conf.requests == 0 || conf.concurrency == 0 || conf.timeout == 0 {
        eprintln!("requests, concurrency and timeout must be greater 0");
        return ExitCode::FAILURE;
    }

    run(conf)
}

fn run(conf: Config) -> ExitCode {
    let addr = match conf.url.strip_prefix("http://") {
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

    let mut times: Vec<Duration> = Vec::new();
    let mut resps: Vec<u8> = Vec::new();
    let http_requests =
        format!("GET /{path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n");

    let total_start = Instant::now();
    for _ in 0..conf.requests {
        let start = Instant::now();

        let mut stream = match TcpStream::connect(host_port) {
            Ok(stream) => stream,
            Err(_) => continue,
        };

        if stream
            .set_read_timeout(Some(Duration::from_millis(conf.timeout)))
            .is_err()
        {
            continue;
        }

        if stream.write_all(http_requests.as_bytes()).is_err() {
            continue;
        }

        match stream.read_to_end(&mut resps) {
            Ok(resp) => resp,
            Err(_) => continue,
        };

        times.push(start.elapsed());
    }
    let total_time = total_start.elapsed();

    let data = calculate_result(&total_time, times, conf.requests);

    println!(
        "Requests: {} OK: {} Failed: {}\nElapsed: {:.2?}",
        conf.requests, data.ok, data.failed, total_time
    );
    println!(
        "RPS: {:.1} Goodput: {:.1}\nP50: {:?}\nP95: {:?}\nP99: {:?}",
        data.rps, data.good_put, data.p50, data.p95, data.p99
    );

    ExitCode::SUCCESS
}
