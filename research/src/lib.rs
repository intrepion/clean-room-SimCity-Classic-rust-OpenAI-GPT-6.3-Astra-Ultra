//! Statistics for Bellwether Cut's fixed benchmark protocol.

pub const RUNS: usize = 21;

#[derive(Debug, serde::Serialize)]
pub struct Summary {
    pub median_ns: f64,
    pub mean_ns: f64,
    pub variance_ns2: f64,
    pub p95_ns: f64,
    pub p99_ns: f64,
    pub p999_ns: f64,
    pub median_interval_ns: [f64; 2],
}

/// Each observation is a batch from a fresh process. Rank indices are fixed for
/// 21 observations, including the exact 97.34% median interval (see docs).
pub fn summarize(batch_ns: &[u64; RUNS], operations: u32) -> Option<Summary> {
    if operations == 0 || batch_ns.contains(&0) {
        return None;
    }
    let mut values = batch_ns.map(|ns| ns as f64 / f64::from(operations));
    values.sort_unstable_by(f64::total_cmp);
    let mean_ns = values.iter().sum::<f64>() / RUNS as f64;
    Some(Summary {
        median_ns: values[10],
        mean_ns,
        variance_ns2: values.iter().map(|ns| (ns - mean_ns).powi(2)).sum::<f64>()
            / (RUNS - 1) as f64,
        p95_ns: values[19],
        p99_ns: values[20],
        p999_ns: values[20],
        median_interval_ns: [values[5], values[15]],
    })
}
