//! A worker pool for tests that run many independent inputs.
//!
//! [`map`] runs a function over every item on worker threads and returns
//! the results in item order, so a test reports exactly what a sequential
//! loop would. Each worker keeps a state of its own, such as an analysis
//! session whose standard libraries stay analysed between items.
//!
//! All pools of one process share [`workers`] tokens: a worker holds one
//! while it runs an item, so tests that run at the same time do not
//! oversubscribe the machine. A [`map`] called from inside an item runs its
//! items on the calling thread, under the token the item holds.
use std::cell::Cell;
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

/// The number of workers: the available parallelism, at most the value of
/// `RUST_TEST_THREADS` when that is set.
pub fn workers() -> usize {
    let available = std::thread::available_parallelism().map_or(1, |n| n.get());
    let cap = std::env::var("RUST_TEST_THREADS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(available);
    available.min(cap).max(1)
}

thread_local! {
    /// Whether this thread runs an item of a pool.
    static IN_ITEM: Cell<bool> = const { Cell::new(false) };
}

struct Tokens {
    free: Mutex<usize>,
    released: Condvar,
}

fn tokens() -> &'static Tokens {
    static TOKENS: OnceLock<Tokens> = OnceLock::new();
    TOKENS.get_or_init(|| Tokens {
        free: Mutex::new(workers()),
        released: Condvar::new(),
    })
}

struct Token;

impl Token {
    fn acquire() -> Self {
        let t = tokens();
        let mut free = t.free.lock().unwrap_or_else(|e| e.into_inner());
        while *free == 0 {
            free = t.released.wait(free).unwrap_or_else(|e| e.into_inner());
        }
        *free -= 1;
        Token
    }
}

impl Drop for Token {
    fn drop(&mut self) {
        let t = tokens();
        *t.free.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        t.released.notify_one();
    }
}

fn message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "a panic without a message".to_owned()
    }
}

/// Run `run` on every item, on up to [`workers`] threads, and return the
/// results in item order. A worker makes its state with `init` before its
/// first item, and again after an item panicked. When items panic, every
/// item still runs, and then this panics with the `name` and message of
/// each failed item, in item order.
pub fn map<T, S, R>(
    items: &[T],
    name: impl Fn(&T) -> String + Sync,
    init: impl Fn() -> S + Sync,
    run: impl Fn(&mut S, &T) -> R + Sync,
) -> Vec<R>
where
    T: Sync,
    R: Send,
{
    let next = AtomicUsize::new(0);
    // Claim items in order until none is left; `tokens` says whether each
    // item takes a token.
    let work = |tokens: bool| {
        let mut out = Vec::new();
        let mut state: Option<S> = None;
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(i) else {
                break;
            };
            let _token = tokens.then(Token::acquire);
            let result = catch_unwind(AssertUnwindSafe(|| {
                run(state.get_or_insert_with(&init), item)
            }));
            match result {
                Ok(r) => out.push((i, Ok(r))),
                Err(payload) => {
                    state = None;
                    out.push((i, Err(message(&*payload))));
                }
            }
        }
        out
    };
    let mut done: Vec<(usize, Result<R, String>)> = if IN_ITEM.with(Cell::get) {
        work(false)
    } else {
        let threads = workers().min(items.len());
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..threads)
                .map(|_| {
                    scope.spawn(|| {
                        IN_ITEM.with(|c| c.set(true));
                        work(true)
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap_or_default())
                .collect()
        })
    };
    done.sort_by_key(|(i, _)| *i);
    assert_eq!(done.len(), items.len(), "a worker of the pool was lost");
    let failures: Vec<String> = done
        .iter()
        .filter_map(|(i, r)| {
            r.as_ref()
                .err()
                .map(|e| format!("{}: {e}", name(&items[*i])))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} items failed:\n{}",
        failures.len(),
        items.len(),
        failures.join("\n")
    );
    done.into_iter()
        .map(|(_, r)| r.unwrap_or_else(|_| unreachable!()))
        .collect()
}

/// `0..len` in `parts` contiguous ranges whose lengths differ by at most
/// one; fewer when `len` is smaller than `parts`.
pub fn chunks(len: usize, parts: usize) -> Vec<Range<usize>> {
    let parts = parts.clamp(1, len.max(1));
    (0..parts)
        .map(|k| len * k / parts..len * (k + 1) / parts)
        .filter(|r| !r.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_the_item_order() {
        let items: Vec<usize> = (0..500).collect();
        let got = map(
            &items,
            |i| i.to_string(),
            || 0usize,
            |seen, i| {
                *seen += 1;
                i * 2
            },
        );
        assert_eq!(got, items.iter().map(|i| i * 2).collect::<Vec<_>>());
    }

    #[test]
    fn every_item_runs_and_failures_are_named_in_order() {
        let items: Vec<usize> = (0..50).collect();
        let ran = AtomicUsize::new(0);
        let err = catch_unwind(AssertUnwindSafe(|| {
            map(
                &items,
                |i| format!("item {i}"),
                || (),
                |_, &i| {
                    ran.fetch_add(1, Ordering::Relaxed);
                    assert!(i % 20 != 7, "boom {i}");
                },
            )
        }))
        .expect_err("three items fail");
        assert_eq!(ran.load(Ordering::Relaxed), 50);
        let text = message(&*err);
        assert_eq!(
            text,
            "3 of 50 items failed:\nitem 7: boom 7\nitem 27: boom 27\nitem 47: boom 47"
        );
    }

    #[test]
    fn a_failed_item_gets_a_fresh_state() {
        // An item that finds the state of the failed one fails as well.
        let items: Vec<usize> = (0..40).collect();
        let err = catch_unwind(AssertUnwindSafe(|| {
            map(
                &items,
                |i| i.to_string(),
                || false,
                |poisoned, &i| {
                    assert!(!*poisoned, "state of a failed item reused");
                    if i == 3 {
                        *poisoned = true;
                        panic!("fails");
                    }
                },
            )
        }))
        .expect_err("item 3 fails");
        let text = message(&*err);
        assert!(
            text.starts_with("1 of 40 items failed:\n3: fails"),
            "{text}"
        );
    }

    #[test]
    fn a_pool_inside_an_item_runs_on_the_calling_thread() {
        let outer: Vec<usize> = (0..8).collect();
        let got = map(
            &outer,
            |i| i.to_string(),
            || (),
            |_, &i| {
                let caller = std::thread::current().id();
                let inner: Vec<usize> = (0..4).collect();
                let threads = map(
                    &inner,
                    |j| j.to_string(),
                    || (),
                    |_, _| std::thread::current().id(),
                );
                assert!(threads.iter().all(|t| *t == caller));
                i
            },
        );
        assert_eq!(got, outer);
    }

    #[test]
    fn chunks_cover_the_range_in_order() {
        for (len, parts) in [(0, 4), (3, 4), (10, 4), (20_000, 16), (7, 1)] {
            let c = chunks(len, parts);
            assert_eq!(c.iter().map(|r| r.len()).sum::<usize>(), len);
            assert!(c.windows(2).all(|w| w[0].end == w[1].start));
            assert!(c.len() <= parts.max(1));
            if let (Some(min), Some(max)) = (
                c.iter().map(|r| r.len()).min(),
                c.iter().map(|r| r.len()).max(),
            ) {
                assert!(max - min <= 1, "{c:?}");
            }
        }
    }
}
