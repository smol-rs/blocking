//! Helpers shared by the Linux-only integration tests that observe the
//! pool through `/proc/self/task`.

use std::fs;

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
