use ebbstreet_research::summarize;

#[test]
fn summarizes_independent_batches_in_time_per_operation() {
    let batches_ns = [
        210, 100, 60, 80, 70, 90, 50, 10, 20, 30, 40, 110, 120, 130, 140, 150, 160, 170, 180, 190,
        200,
    ];
    let stats = summarize(&batches_ns, 10).unwrap();
    assert_eq!(stats.median_ns, 11.);
    assert_eq!(stats.mean_ns, 11.);
    assert_eq!(stats.variance_ns2, 38.5);
    assert_eq!(stats.p95_ns, 20.);
    assert_eq!(stats.p99_ns, 21.);
    assert_eq!(stats.p999_ns, 21.);
    assert_eq!(stats.median_interval_ns, [6., 16.]);
}

#[test]
fn refuses_zero_operations_and_zero_duration_measurements() {
    assert!(summarize(&[1; 21], 0).is_none());
    let mut batches = [500; 21];
    batches[3] = 0;
    assert!(summarize(&batches, 1).is_none());
}
