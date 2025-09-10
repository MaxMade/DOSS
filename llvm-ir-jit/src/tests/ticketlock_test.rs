#![cfg(test)]

extern crate std;

use std::eprintln;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::vec::Vec;

use crate::utils::ticketlock::RWTicketLock;

#[test]
fn rw_stress() {
    const ARRAY_LEN: usize = 64;
    const NUM_READERS: usize = 8;
    const NUM_WRITERS: usize = 8;
    const TIMEOUT: Duration = Duration::new(5 /* seconds */, 0 /* nanoseconds */);

    // Create array
    let mut array: [usize; ARRAY_LEN] = [0; ARRAY_LEN];
    for i in 0..ARRAY_LEN {
        array[i] = i;
    }
    let array = Arc::new(RWTicketLock::new(array));

    // Create poison pill
    let poison_pill = Arc::new(AtomicBool::new(false));

    // Create concurrency check
    let concurrent_readers = Arc::new(AtomicBool::new(false));

    // Start writers
    let mut writers = Vec::new();
    for _ in 0..NUM_WRITERS {
        let array = array.clone();
        let poison_pill = poison_pill.clone();

        let writer = thread::spawn(move || {
            while !poison_pill.load(AtomicOrdering::Relaxed) {
                let mut guard = array.lock_exclusive();
                let base = guard[0];
                for i in 0..ARRAY_LEN {
                    assert_eq!(guard[i], base + i);

                    guard[i] += 1;
                }
            }
        });

        writers.push(writer);
    }

    // Start readers
    let mut readers = Vec::new();
    for _ in 0..NUM_READERS {
        let array = array.clone();
        let poison_pill = poison_pill.clone();
        let concurrent_readers = concurrent_readers.clone();

        let reader = thread::spawn(move || {
            while !poison_pill.load(AtomicOrdering::Relaxed) {
                let guard = array.lock_shared();
                let base = guard[0];
                for i in 0..ARRAY_LEN {
                    assert_eq!(guard[i], base + i);
                }
                concurrent_readers.fetch_or(array.readers() > 1, AtomicOrdering::Relaxed);
            }
        });

        readers.push(reader);
    }

    // Wait for timeout
    thread::sleep(TIMEOUT);
    poison_pill.store(true, AtomicOrdering::Relaxed);

    // Wait for readers
    for reader in readers {
        reader.join().unwrap();
    }

    // Wait for writers
    for writer in writers {
        writer.join().unwrap();
    }

    if !concurrent_readers.load(AtomicOrdering::Relaxed) {
        eprintln!("Warning: no concurrent readers detected!");
    }
}
