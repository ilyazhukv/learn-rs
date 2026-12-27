pub fn usage() -> String {
    let d = Config::default();
    format!(
        "Usage of ./loadgen:
    -u | -url | --url String
        url for load (default \"{}\")
    -r | -requests | --requests UInt 64 bit
        number of requests (default {})
    -c | -concurrency | --concurrency UInt 64 bit
        number of concurrency (default {})
    -t | -timeout | --timeout UInt 64 bit
    	timeout milliseconds (default {}ms)",
        d.url, d.requests, d.concurrency, d.timeout
    )
}

pub struct Config {
    pub url: String,
    pub requests: u64,
    pub concurrency: u64,
    pub timeout: u64,
}

pub enum Parsed {
    Config(Config),
    Help,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            url: String::from("http://127.0.0.1:8080"),
            requests: 5,
            concurrency: 1,
            timeout: 5000,
        }
    }
}

pub fn parse(args: Vec<String>) -> Result<Parsed, String> {
    let mut conf = Config::default();

    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-u" | "-url" | "--url" => conf.url = take_value(&mut iter, "--url")?,
            "-r" | "-requests" | "--requests" => {
                let value = take_value(&mut iter, "--requests")?;
                conf.requests = value
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --requests value: {value}"))?;
            }
            "-c" | "-concurrency" | "--concurrency" => {
                let value = take_value(&mut iter, "--concurrency")?;
                conf.concurrency = value
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --concurrency value: {value}"))?;
            }
            "-t" | "-timeout" | "--timeout" => {
                let value = take_value(&mut iter, "--")?;
                conf.timeout = value
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --timeout value: {value}"))?;
            }
            "-h" | "-help" | "--help" => return Ok(Parsed::Help),
            _ => return Err(format!("unknown flag: {arg}")),
        }
    }

    Ok(Parsed::Config(conf))
}

fn take_value(iter: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    match iter.next() {
        Some(val) => Ok(val),
        None => Err(format!("{flag} requires a value")),
    }
}
