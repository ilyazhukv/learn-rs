use std::time::Duration;

pub struct ResultData {
    pub ok: usize,
    pub failed: usize,
    pub rps: f64,
    pub good_put: f64,
    pub p50: Duration,
    pub p95: Duration,
    pub p99: Duration,
}

pub fn calculate_result(
    total_time: &Duration,
    times: Vec<Duration>,
    requests: usize,
) -> ResultData {
    let mut sorted = times;
    sorted.sort();

    let ok = sorted.len();
    let failed = requests - ok;
    let rps = requests as f64 / total_time.as_secs_f64();
    let good_put = ok as f64 / total_time.as_secs_f64();

    if ok == 0 {
        return ResultData {
            ok,
            failed,
            rps,
            good_put,
            p50: Duration::ZERO,
            p95: Duration::ZERO,
            p99: Duration::ZERO,
        };
    }

    let p50 = sorted[ok * 50 / 100];
    let p95 = sorted[ok * 95 / 100];
    let p99 = sorted[ok * 99 / 100];

    ResultData {
        ok,
        failed,
        rps,
        good_put,
        p50,
        p95,
        p99,
    }
}
