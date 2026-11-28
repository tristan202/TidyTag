//! Work on many files on a few threads, with progress and cancel.
// from: workbatch.pas

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

pub fn cpus() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
}

/// 0 = min(CPU count, 8); never more threads than files.
// from: TWorkBatch.Start
pub fn thread_count(wanted: usize, files: usize) -> usize {
    let t = if wanted == 0 { cpus().clamp(1, 8) } else { wanted };
    t.min(files).max(1)
}

/// Runs `work` on every file on `threads` threads (0 = 1.2's default). `progress(done, total)`
/// is called after each file. None when `cancel` was set; the results are in file order.
pub fn run<T: Send>(
    files: &[String],
    cancel: &AtomicBool,
    threads: usize,
    progress: impl Fn(usize, usize) + Sync,
    work: impl Fn(&str, &AtomicBool) -> T + Sync,
) -> Option<Vec<T>> {
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<T>>> = Mutex::new((0..files.len()).map(|_| None).collect());
    std::thread::scope(|s| {
        for _ in 0..thread_count(threads, files.len()) {
            s.spawn(|| loop {
                if cancel.load(Ordering::SeqCst) {
                    return;
                }
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= files.len() {
                    return;
                }
                let r = work(&files[i], cancel);
                results.lock().unwrap_or_else(|e| e.into_inner())[i] = Some(r);
                progress(done.fetch_add(1, Ordering::SeqCst) + 1, files.len());
            });
        }
    });
    if cancel.load(Ordering::SeqCst) {
        return None;
    }
    results.into_inner().unwrap_or_else(|e| e.into_inner()).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Mutex;

    #[test]
    fn pool_keeps_file_order_and_counts_progress() {
        let files: Vec<String> = (0..20).map(|i| format!("f{i}")).collect();
        let last = Mutex::new((0, 0));
        let r = run(&files, &AtomicBool::new(false), 4, |d, t| *last.lock().unwrap() = (d, t), |f, _| {
            std::thread::sleep(std::time::Duration::from_millis((f[1..].parse::<u64>().unwrap() * 7) % 5));
            f.to_uppercase()
        })
        .unwrap();
        assert_eq!(r, files.iter().map(|f| f.to_uppercase()).collect::<Vec<_>>());
        assert_eq!(*last.lock().unwrap(), (20, 20));
    }

    #[test]
    fn cancel_stops_and_reports_cancelled() {
        let files: Vec<String> = (0..50).map(|i| i.to_string()).collect();
        let cancel = AtomicBool::new(false);
        let called = AtomicUsize::new(0);
        let r = run(&files, &cancel, 2, |d, _| if d >= 3 { cancel.store(true, Ordering::SeqCst) }, |_, _| {
            called.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(2));
        });
        assert!(r.is_none());
        assert!(called.load(Ordering::SeqCst) <= 3 + 2, "{}", called.load(Ordering::SeqCst));
        // a second run starts cleanly
        assert_eq!(run(&files[..3], &AtomicBool::new(false), 2, |_, _| {}, |f, _| f.len()), Some(vec![1, 1, 1]));
    }

    #[test]
    fn threads_are_capped() {
        assert_eq!(thread_count(0, 3), 3.min(cpus()));
        assert_eq!(thread_count(5, 100), 5);
        assert!(thread_count(0, 100) <= 8);
    }
}
