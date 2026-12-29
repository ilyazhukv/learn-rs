use std::time::Duration;

#[derive(Debug, PartialEq)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate() {
        let cases: &[(&str, &Duration, Vec<Duration>, usize, Option<ResultData>)] = &[
            ("clean slice", &Duration::ZERO, vec![], 0, None),
            (
                "sort data",
                &Duration::from_secs(1),
                vec![
                    Duration::from_millis(1),
                    Duration::from_millis(2),
                    Duration::from_millis(3),
                    Duration::from_millis(4),
                ],
                4,
                None,
            ),
            (
                "unsort data",
                &Duration::from_secs(1),
                vec![
                    Duration::from_millis(1),
                    Duration::from_millis(2),
                    Duration::from_millis(3),
                    Duration::from_millis(4),
                ],
                4,
                None,
            ),
            (
                "test failed",
                &Duration::from_secs(1),
                vec![
                    Duration::from_millis(1),
                    Duration::from_millis(2),
                    Duration::from_millis(3),
                    Duration::from_millis(4),
                ],
                10,
                Some(ResultData {
                    ok: 4,
                    failed: 6,
                    good_put: 4f64,
                    rps: 10f64,
                    p50: Duration::from_millis(3),
                    p95: Duration::from_millis(4),
                    p99: Duration::from_millis(4),
                }),
            ),
            (
                "correct req",
                &Duration::from_secs(1),
                vec![
                    Duration::from_millis(1),
                    Duration::from_millis(2),
                    Duration::from_millis(3),
                    Duration::from_millis(4),
                ],
                4,
                Some(ResultData {
                    ok: 4,
                    failed: 0,
                    rps: 4f64,
                    good_put: 4f64,
                    p50: Duration::from_millis(3),
                    p95: Duration::from_millis(4),
                    p99: Duration::from_millis(4),
                }),
            ),
        ];

        for (name, g_time, v_time, req, want) in cases {
            let v_clone = v_time.clone();
            let d = calculate_result(&g_time, v_time.clone(), *req);

            assert!(d.p50 <= d.p95, "p50 > p95 in {name}");
            assert!(d.p95 <= d.p99, "p95 > p99 in {name}");
            assert_eq!(d.ok + d.failed, *req, "ok + failed != req in {name}");
            assert_eq!(*v_time, *v_clone, "mutable times in {name}");
            match want {
                Some(w) => assert_eq!(d, *w, "test: {name}"),
                None => continue,
            }
        }
    }
}
