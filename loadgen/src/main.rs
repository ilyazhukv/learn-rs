use std::{
    env::args,
    io::{Write, copy, sink},
    net::{TcpStream, ToSocketAddrs},
    process::ExitCode,
    thread,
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

    let socket_addr = match host_port.to_socket_addrs() {
        Ok(mut addrs) => match addrs.next() {
            Some(addr) => addr,
            None => {
                eprintln!("addr not found");
                return ExitCode::FAILURE;
            }
        },
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    };

    let http_requests =
        format!("GET /{path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n");

    let timeout = conf.timeout;
    let requests = conf.requests;
    let concurrency = conf.concurrency;
    let http_req_bytes = http_requests.as_bytes();

    let base = requests / concurrency;
    let rem = requests % concurrency;

    let total_time = Instant::now();

    let times = thread::scope(|s| {
        let mut handles = Vec::new();

        for i in 0..concurrency {
            let count = base + if i < rem { 1 } else { 0 };

            let h = s.spawn(move || {
                let mut times = Vec::new();

                for _ in 0..count {
                    let local_time = Instant::now();

                    let mut stream = match TcpStream::connect_timeout(
                        &socket_addr,
                        Duration::from_millis(timeout),
                    ) {
                        Ok(stream) => stream,
                        Err(_) => continue,
                    };

                    if stream
                        .set_read_timeout(Some(Duration::from_millis(timeout)))
                        .is_err()
                    {
                        continue;
                    }

                    if stream
                        .set_write_timeout(Some(Duration::from_millis(timeout)))
                        .is_err()
                    {
                        continue;
                    }

                    if stream.write_all(http_req_bytes).is_err() {
                        continue;
                    }

                    if copy(&mut stream, &mut sink()).is_err() {
                        continue;
                    }

                    times.push(local_time.elapsed());
                }

                times
            });

            handles.push(h);
        }

        let mut collect = Vec::new();
        for h in handles {
            collect.extend(h.join().unwrap());
        }

        collect
    });

    let total_time = total_time.elapsed();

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
