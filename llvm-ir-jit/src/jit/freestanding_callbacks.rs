//! [`Callbacks`] in freestanding enviroments.

use core::ffi::{c_int, c_uint, c_ulong, c_ulonglong, c_void};
use core::ops::RangeInclusive;
use core::ptr;

use crate::jit::callbacks::Callbacks;
use crate::jit::callbacks::TID;
use crate::utils::addr::Address;

/// [`Callbacks`] in Userspace
#[derive(Debug)]
pub struct FreestandingCallbacks();

extern "C" {
    fn doss_get_tid() -> c_uint;

    fn doss_tid_range(min: *mut c_uint, max: *mut c_uint);

    fn doss_create_thread(ptr: extern "C" fn());

    fn doss_putchar(c: c_int) -> c_int;

    fn doss_mask_preemption(block: c_int) -> c_int;

    fn doss_malloc(size: c_ulong) -> *mut c_void;

    fn doss_free(ptr: *mut c_void);

    fn doss_mmemcpy(dst: *mut c_void, src: *const c_void, len: c_ulong);

    fn doss_stop_the_world();

    fn doss_resume_the_world();

    fn doss_try_update_epoch();

    fn doss_oldest_epoch() -> c_ulonglong;

    fn doss_initial_pool(mem: *mut *mut c_void, size: *mut c_ulong);

    fn doss_initial_pool_read_only(mem: *mut *mut c_void, size: *mut c_ulong);

    fn doss_initial_pool_read_write(mem: *mut *mut c_void, size: *mut c_ulong);

    fn doss_initial_pool_read_execute(mem: *mut *mut c_void, size: *mut c_ulong);
}

impl Callbacks for FreestandingCallbacks {
    fn get_tid() -> TID {
        unsafe { TID::new(doss_get_tid() as _) }
    }

    fn tid_range() -> RangeInclusive<TID> {
        let mut min = 0;
        let mut max = 0;

        unsafe { doss_tid_range(&mut min, &mut max) };

        TID::new(min)..=TID::new(max)
    }

    fn create_thread(f: extern "C" fn()) {
        unsafe { doss_create_thread(f) };
    }

    fn putchar(c: char) {
        unsafe { doss_putchar(c as i32) };
    }

    fn mask_preemption(block: bool) -> bool {
        unsafe {
            match doss_mask_preemption(block as _) {
                0 => false,
                _ => true,
            }
        }
    }

    fn malloc(size: usize) -> Option<Address<c_void>> {
        let ptr = unsafe { doss_malloc(c_ulong::try_from(size).unwrap()) };
        if ptr.is_null() {
            return None;
        }

        Some(Address::new(ptr))
    }

    unsafe fn free(ptr: Address<c_void>) {
        doss_free(ptr.as_ptr());
    }

    unsafe fn mmemcpy(dst: &mut [u8], src: &[u8]) {
        if dst.len() != src.len() {
            panic!(
                "source slice length ({}) does not match destination slice length ({})",
                src.len(),
                dst.len()
            );
        }

        doss_mmemcpy(
            dst.as_mut_ptr() as _,
            src.as_ptr() as _,
            c_ulong::try_from(dst.len()).unwrap(),
        );
    }

    fn stop_the_world() {
        unsafe { doss_stop_the_world() };
    }

    fn resume_the_world() {
        unsafe { doss_resume_the_world() };
    }

    unsafe fn initial_pool() -> (Address<c_void>, usize) {
        let mut ptr = ptr::null_mut();
        let mut len = 0;

        doss_initial_pool(&mut ptr, &mut len);

        (Address::new(ptr), len.try_into().unwrap())
    }

    unsafe fn initial_pool_read_only() -> (Address<c_void>, usize) {
        let mut ptr = ptr::null_mut();
        let mut len = 0;

        doss_initial_pool_read_only(&mut ptr, &mut len);

        (Address::new(ptr), len.try_into().unwrap())
    }

    unsafe fn initial_pool_read_write() -> (Address<c_void>, usize) {
        let mut ptr = ptr::null_mut();
        let mut len = 0;

        doss_initial_pool_read_write(&mut ptr, &mut len);

        (Address::new(ptr), len.try_into().unwrap())
    }

    unsafe fn initial_pool_read_execute() -> (Address<c_void>, usize) {
        let mut ptr = ptr::null_mut();
        let mut len = 0;

        doss_initial_pool_read_execute(&mut ptr, &mut len);

        (Address::new(ptr), len.try_into().unwrap())
    }

    fn try_update_epoch() {
        unsafe {
            doss_try_update_epoch();
        }
    }

    fn oldest_epoch() -> super::callbacks::Epoch {
        unsafe {
            let raw = doss_oldest_epoch();
            super::callbacks::Epoch::from_raw(raw as _)
        }
    }
}
