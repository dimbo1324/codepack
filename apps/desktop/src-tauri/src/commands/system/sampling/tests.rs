use std::sync::Arc;
use std::thread;

use super::*;

const CPUS: u32 = 4;
const SECOND: Duration = Duration::from_secs(1);

fn process(pid: u32, started: u64, cpu_time_ms: u64, read: u64) -> ProcessInfo {
    ProcessInfo {
        pid,
        parent_pid: None,
        name: "p".to_string(),
        exe_path: None,
        memory_bytes: None,
        threads: None,
        started_at_ms: Some(started),
        cpu_time_ms: Some(cpu_time_ms),
        disk_read_bytes: Some(read),
        disk_written_bytes: Some(0),
        protection: None,
    }
}

fn rates(sample: &ProcessSample) -> (Option<f32>, Option<u64>, Option<u64>) {
    (
        sample.cpu_percent,
        sample.disk_read_per_sec,
        sample.disk_write_per_sec,
    )
}

#[test]
fn a_second_reading_after_the_interval_has_rates() {
    let sampler = SystemSampler::default();
    let start = Instant::now();
    let first = sampler.rate(vec![process(1, 5, 0, 0)], start, CPUS);
    assert_eq!(rates(&first[0]), (None, None, None));

    // 1000 ms of processor time over one second on four processors.
    let second = sampler.rate(vec![process(1, 5, 1_000, 4_096)], start + SECOND, CPUS);
    assert_eq!(rates(&second[0]), (Some(25.0), Some(4_096), Some(0)));
}

#[test]
fn a_reading_taken_almost_at_once_repeats_the_rates_instead_of_inventing_them() {
    let sampler = SystemSampler::default();
    let start = Instant::now();
    sampler.rate(vec![process(1, 5, 0, 0)], start, CPUS);
    sampler.rate(vec![process(1, 5, 1_000, 4_096)], start + SECOND, CPUS);

    // Fed to the sampler, 16 ms of processor time over 1 ms would read as a saturated
    // machine.
    let soon = start + SECOND + Duration::from_millis(1);
    let repeated = sampler.rate(
        vec![process(1, 5, 1_016, 5_000), process(2, 9, 50, 50)],
        soon,
        CPUS,
    );
    assert_eq!(rates(&repeated[0]), (Some(25.0), Some(4_096), Some(0)));
    assert_eq!(rates(&repeated[1]), (None, None, None), "not seen before");
    assert_eq!(
        repeated[0].info.cpu_time_ms,
        Some(1_016),
        "the figures themselves are the current ones"
    );

    // The close reading left no trace: the next one is measured from the accepted one.
    let third = sampler.rate(vec![process(1, 5, 3_000, 12_288)], start + SECOND * 2, CPUS);
    assert_eq!(rates(&third[0]), (Some(50.0), Some(8_192), Some(0)));
}

#[test]
fn a_reading_that_arrives_late_does_not_rewind_the_sampler() {
    let sampler = SystemSampler::default();
    let start = Instant::now();
    sampler.rate(vec![process(1, 5, 0, 0)], start, CPUS);
    sampler.rate(vec![process(1, 5, 2_000, 100)], start + SECOND * 2, CPUS);

    // Started before the accepted reading, finished after it.
    let late = sampler.rate(vec![process(1, 5, 900, 40)], start + SECOND, CPUS);
    assert_eq!(rates(&late[0]), (Some(25.0), Some(50), Some(0)));

    let next = sampler.rate(vec![process(1, 5, 4_000, 300)], start + SECOND * 3, CPUS);
    assert_eq!(rates(&next[0]), (Some(50.0), Some(200), Some(0)));
}

#[test]
fn repeated_rates_are_not_handed_to_a_reused_pid() {
    let sampler = SystemSampler::default();
    let start = Instant::now();
    sampler.rate(vec![process(1, 5, 0, 0)], start, CPUS);
    sampler.rate(vec![process(1, 5, 1_000, 10)], start + SECOND, CPUS);

    let reused = sampler.rate(vec![process(1, 6, 1_000, 10)], start + SECOND, CPUS);
    assert_eq!(rates(&reused[0]), (None, None, None));
}

#[test]
fn concurrent_readings_never_report_more_than_was_used() {
    let sampler = Arc::new(SystemSampler::default());
    let start = Instant::now();
    sampler.rate(vec![process(1, 5, 0, 0)], start, 1);

    // Every reading describes one process using exactly half of one processor and reading
    // 10 000 bytes a second, offered from many threads in whatever order they run.
    let workers: Vec<_> = (1..=64u64)
        .map(|step| {
            let sampler = Arc::clone(&sampler);
            thread::spawn(move || {
                let at_ms = step * 100;
                sampler.rate(
                    vec![process(1, 5, at_ms / 2, at_ms * 10)],
                    start + Duration::from_millis(at_ms),
                    1,
                )
            })
        })
        .collect();
    for worker in workers {
        let samples = worker.join().unwrap();
        if let Some(cpu) = samples[0].cpu_percent {
            assert!((cpu - 50.0).abs() < 0.01, "nonsense rate: {cpu}");
        }
        if let Some(read) = samples[0].disk_read_per_sec {
            assert_eq!(read, 10_000);
        }
    }
}

#[test]
fn the_snapshot_sees_this_process_and_serializes_for_the_webview() {
    let sampler = SystemSampler::with_min_interval(Duration::ZERO);
    sampler.snapshot().unwrap();
    thread::sleep(Duration::from_millis(50));
    let snapshot = sampler.snapshot().unwrap();
    let own = snapshot
        .processes
        .iter()
        .find(|p| p.info.pid == std::process::id())
        .expect("this process is listed");
    assert!(own.cpu_percent.is_some(), "a second reading has rates");

    let json = serde_json::to_value(&snapshot).unwrap();
    for field in [
        "processes",
        "ports",
        "taken_at_unix",
        "logical_cpus",
        "total_memory_bytes",
        "available_memory_bytes",
    ] {
        assert!(json.get(field).is_some(), "{field} is missing");
    }
    assert!(json["logical_cpus"].as_u64().unwrap() >= 1);
    let first = &json["processes"][0];
    for field in [
        "pid",
        "parent_pid",
        "name",
        "exe_path",
        "memory_bytes",
        "threads",
        "started_at_ms",
        "cpu_time_ms",
        "disk_read_bytes",
        "disk_written_bytes",
        "protection",
        "cpu_percent",
        "disk_read_per_sec",
        "disk_write_per_sec",
    ] {
        assert!(first.get(field).is_some(), "{field} is missing: {first}");
    }
}

#[test]
fn processes_are_listed() {
    let listed = SystemSampler::default().processes().unwrap();
    assert!(listed.iter().any(|p| p.info.pid == std::process::id()));
}
