//! [`Callbacks`] in Userspace

use core::ops::RangeInclusive;

use crate::jit::callbacks::Callbacks;
use crate::jit::callbacks::TID;
use crate::utils::addr::Address;

use libc;

use core::ffi::c_void;

/// [`Callbacks`] in Userspace
#[derive(Debug)]
pub struct UserspaceCallbacks();

impl Callbacks for UserspaceCallbacks {
    fn get_tid() -> TID {
        unsafe { TID::new(libc::gettid() as _) }
    }

    fn tid_range() -> RangeInclusive<TID> {
        let tid = Self::get_tid();

        tid..=tid
    }

    fn create_thread(_: extern "C" fn()) {
        todo!("Currently unused callback in userspace!");
    }

    fn putchar(_: char) {
        todo!("Currently unused callback in userspace!");
    }

    fn mask_preemption(_: bool) -> bool {
        false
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
}
