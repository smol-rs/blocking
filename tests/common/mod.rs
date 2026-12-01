//! Helpers shared by the Linux-only integration tests that observe the
//! pool through `/proc/self/task`.

#![cfg(target_os = "linux")]

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

/// Counts threads of this process whose name starts with `blocking-`.
pub fn blocking_thread_count() -> usize {
    let mut count = 0;
    if let Ok(tasks) = fs::read_dir("/proc/self/task") {
        for task in tasks.flatten() {
            if let Ok(comm) = fs::read_to_string(task.path().join("comm")) {
                if comm.trim_start().starts_with("blocking-") {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Polls `blocking_thread_count()` until `predicate` accepts the count,
/// or the timeout elapses. Returns the last observed count.
pub fn wait_for_count(predicate: impl Fn(usize) -> bool, timeout: Duration) -> usize {
    let start = Instant::now();
    loop {
        let count = blocking_thread_count();
        if predicate(count) || start.elapsed() >= timeout {
            return count;
        }
        thread::sleep(Duration::from_millis(50));
    }
}
