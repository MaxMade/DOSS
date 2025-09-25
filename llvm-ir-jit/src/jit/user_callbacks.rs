//! [`Callbacks`] in Userspace

extern crate std;

use core::cell::RefCell;
use core::mem::MaybeUninit;
use core::ops::RangeInclusive;
use core::ptr;
use core::time::Duration;

use alloc::collections::btree_map::BTreeMap;

use crate::jit::callbacks::Callbacks;
use crate::jit::callbacks::Epoch;
use crate::jit::callbacks::TID;
use crate::jit::ticketlock::TicketLock;
use crate::utils::addr::Address;

use libc;

use core::ffi::c_void;

static EPOCHS: TicketLock<BTreeMap<TID, Epoch>, UserspaceCallbacks> =
    TicketLock::new(BTreeMap::new());

/// [`Callbacks`] in Userspace
#[derive(Debug)]
pub struct UserspaceCallbacks();

impl UserspaceCallbacks {
    fn compare_signal_set(set: &libc::sigset_t, other: &libc::sigset_t) -> bool {
        const SIGNALS: [libc::c_int; 26] = [
            libc::SIGABRT,
            libc::SIGALRM,
            libc::SIGBUS,
            libc::SIGCHLD,
            libc::SIGCONT,
            libc::SIGFPE,
            libc::SIGHUP,
            libc::SIGILL,
            libc::SIGINT,
            /* libc::SIGKILL,, */ // Cannot be ignored
            libc::SIGPIPE,
            libc::SIGQUIT,
            libc::SIGSEGV,
            /* libc::SIGSTOP, */ // Cannot be ignored
            libc::SIGTERM,
            libc::SIGTSTP,
            libc::SIGTTIN,
            libc::SIGTTOU,
            libc::SIGUSR1,
            libc::SIGUSR2,
            libc::SIGPOLL,
            libc::SIGPROF,
            libc::SIGSYS,
            libc::SIGTRAP,
            libc::SIGURG,
            libc::SIGVTALRM,
            libc::SIGXCPU,
            libc::SIGXFSZ,
        ];

        for signal in SIGNALS.iter() {
            let equal =
                unsafe { libc::sigismember(set, *signal) == libc::sigismember(other, *signal) };

            if !equal {
                return false;
            }
        }

        true
    }
}

impl Callbacks for UserspaceCallbacks {
    fn get_tid() -> TID {
        unsafe { TID::new(libc::gettid() as _) }
    }

    fn tid_range() -> RangeInclusive<TID> {
        let tid = Self::get_tid();

        tid..=tid
    }

    fn putchar(_: char) {
        todo!("Currently unused callback in userspace!");
    }

    fn mask_preemption(mask: bool) -> bool {
        std::thread_local! {
            static MASK: RefCell<Option<libc::sigset_t>> = RefCell::new(None);
        }

        match mask {
            true => {
                let mut old_mask = MaybeUninit::uninit();
                let mut new_mask = MaybeUninit::uninit();

                unsafe {
                    // Create signal mask
                    libc::sigfillset(new_mask.as_mut_ptr());
                    let new_mask = new_mask.assume_init();

                    // Set signal mask
                    libc::pthread_sigmask(libc::SIG_BLOCK, &new_mask, old_mask.as_mut_ptr());
                    let old_mask = old_mask.assume_init();

                    // Update global MASK
                    MASK.with_borrow_mut(|mask| {
                        if mask.is_none() {
                            *mask = Some(old_mask);
                        }
                    });
                    Self::compare_signal_set(&new_mask, &old_mask)
                }
            }
            false => match MASK.take() {
                Some(mask) => {
                    unsafe {
                        libc::pthread_sigmask(libc::SIG_SETMASK, &mask, ptr::null_mut());
                    }
                    true
                }
                None => false,
            },
        }
    }

    fn preemptable() -> bool {
        let mut mask = MaybeUninit::uninit();
        let mut old_mask = MaybeUninit::uninit();
        unsafe {
            libc::pthread_sigmask(libc::SIG_SETMASK, ptr::null_mut(), old_mask.as_mut_ptr());
            let old_mask = old_mask.assume_init();

            // Create expected signal mask
            libc::sigemptyset(mask.as_mut_ptr());
            let mask = mask.assume_init();

            Self::compare_signal_set(&mask, &old_mask)
        }
    }

    fn create_thread(func: extern "C" fn()) {
        // Create a detached thread
        let _ = std::thread::spawn(move || loop {
            func();
            std::thread::sleep(Duration::from_secs(1));
        });
    }

    fn malloc(_: usize) -> Option<Address<c_void>> {
        todo!("Currently unused callback in userspace!");
    }

    unsafe fn free(_: Address<c_void>) {
        todo!("Currently unused callback in userspace!");
    }

    unsafe fn mmemcpy(_: &mut [u8], _: &[u8]) {
        todo!("Currently unused callback in userspace!");
    }

    fn stop_the_world() {
        todo!("Currently unused callback in userspace!");
    }

    fn resume_the_world() {
        todo!("Currently unused callback in userspace!");
    }

    unsafe fn initial_pool() -> (Address<c_void>, usize) {
        todo!("Currently unused callback in userspace!");
    }

    unsafe fn initial_pool_read_only() -> (Address<c_void>, usize) {
        todo!("Currently unused callback in userspace!");
    }

    unsafe fn initial_pool_read_write() -> (Address<c_void>, usize) {
        todo!("Currently unused callback in userspace!");
    }

    unsafe fn initial_pool_read_execute() -> (Address<c_void>, usize) {
        todo!("Currently unused callback in userspace!");
    }

    fn try_update_epoch() {
        let tid = Self::get_tid();
        let epoch = Epoch::current();

        EPOCHS.cs(|epochs| epochs.insert(tid, epoch));
    }

    fn oldest_epoch() -> Epoch {
        let mut oldest = Epoch::current();

        // BUG: The current implementation suffers from a race condition as a newly spawned thread
        // already refernces its entry function but may not have executed [`update_epch`]...
        EPOCHS.cs(|epochs| {
            for epoch in epochs.values() {
                if *epoch < oldest {
                    oldest = *epoch;
                }
            }
        });

        oldest
    }
}

#[cfg(test)]
mod test {
    use crate::tests;

    use super::*;

    #[test]
    fn preemptable() {
        tests::common::init();

        assert_eq!(UserspaceCallbacks::preemptable(), true);
    }

    #[test]
    fn mask_preemption() {
        tests::common::init();

        let blocked = UserspaceCallbacks::mask_preemption(true);
        assert!(blocked == false);

        assert_eq!(UserspaceCallbacks::preemptable(), false);

        let blocked = UserspaceCallbacks::mask_preemption(blocked);
        assert!(blocked == true);

        assert_eq!(UserspaceCallbacks::preemptable(), true);
    }

    #[test]
    fn mask_preemption_twice() {
        tests::common::init();

        // Mask
        let blocked = UserspaceCallbacks::mask_preemption(true);
        assert!(blocked == false);

        assert_eq!(UserspaceCallbacks::preemptable(), false);

        // Mask (part 2)
        let blocked2 = UserspaceCallbacks::mask_preemption(true);
        assert!(blocked2 == true);

        assert_eq!(UserspaceCallbacks::preemptable(), false);

        // Unmask (part 2)
        let blocked2 = UserspaceCallbacks::mask_preemption(blocked2);
        assert!(blocked2 == true);

        assert_eq!(UserspaceCallbacks::preemptable(), false);

        // Unmask
        let blocked = UserspaceCallbacks::mask_preemption(blocked);
        assert!(blocked == true);

        assert_eq!(UserspaceCallbacks::preemptable(), true);
    }

    #[test]
    fn oldest_epoch() {
        tests::common::init();

        let new_epoch = Epoch::current();

        // Phase 0: Epoch 0
        assert_eq!(UserspaceCallbacks::oldest_epoch(), new_epoch);

        // Phase 1: Transition
        let new_epoch = Epoch::current();
        assert_eq!(UserspaceCallbacks::oldest_epoch(), new_epoch);

        // Phase 2: Epoch 1
        UserspaceCallbacks::try_update_epoch();
        assert_eq!(UserspaceCallbacks::oldest_epoch(), new_epoch);

        // Phase 3: Transition
        let old_epoch = Epoch::advance();
        let new_epoch = Epoch::current();
        assert_eq!(UserspaceCallbacks::oldest_epoch(), old_epoch);

        // Phase 4: Epoch 2
        UserspaceCallbacks::try_update_epoch();
        assert_eq!(UserspaceCallbacks::oldest_epoch(), new_epoch);
    }
}
