//! [`Callbacks`] in Userspace

use crate::jit::callbacks::Callbacks;
use crate::jit::callbacks::TID;

use libc;

/// [`Callbacks`] in Userspace
#[derive(Debug)]
pub struct UserspaceCallbacks();

impl Callbacks for UserspaceCallbacks {
    fn get_tid() -> TID {
        let tid = unsafe { libc::gettid() };
        TID::new(u32::try_from(tid).unwrap())
    }
}
