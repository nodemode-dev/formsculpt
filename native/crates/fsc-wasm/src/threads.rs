//! The threaded build's rayon pool. Its threads are page workers on the same module and shared memory, each with its
//! own stack and thread-local block. The page starts them first, and each calls `fsc_thread_wait`, which blocks until
//! the pool hands it a rayon thread to run; only then does the page call `fsc_threads`. In that order because
//! `build_global` waits until every pool thread runs, and a browser does not start a worker made by a worker until
//! the maker yields.

use std::sync::{Condvar, Mutex};

static WAITING: Mutex<Vec<rayon::ThreadBuilder>> = Mutex::new(Vec::new());
static HANDED: Condvar = Condvar::new();

/// Builds the global pool with `n` threads (0 on success, -1 when it cannot be built), once `n` workers wait in
/// `fsc_thread_wait`.
#[no_mangle]
pub extern "C" fn fsc_threads(n: u32) -> i32 {
    rayon::ThreadPoolBuilder::new()
        .num_threads(n.max(1) as usize)
        .spawn_handler(|thread| {
            WAITING.lock().map_err(|_| std::io::Error::other("pool lock poisoned"))?.push(thread);
            HANDED.notify_one();
            Ok(())
        })
        .build_global()
        .map_or(-1, |_| 0)
}

/// Waits for a rayon thread from the pool and runs it; never returns.
#[no_mangle]
pub extern "C" fn fsc_thread_wait() {
    let thread = {
        let Ok(mut waiting) = WAITING.lock() else { return };
        loop {
            if let Some(thread) = waiting.pop() {
                break thread;
            }
            let Ok(next) = HANDED.wait(waiting) else { return };
            waiting = next;
        }
    };
    thread.run();
}
