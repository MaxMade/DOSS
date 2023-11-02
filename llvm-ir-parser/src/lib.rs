//! Safe Parser APIs for interacting with LLVM 15 bitcode.

#![no_std]
#![warn(missing_docs)]
#![feature(lang_items)]
#![feature(error_in_core)]

extern crate alloc;

pub mod bitcode;
pub mod builder;
pub mod error;
pub mod internal_bitcode;
pub mod parser;
pub mod resolve;

mod tests;

#[cfg(not(feature = "std"))]
mod runtime {

    use core::panic::PanicInfo;

    use linked_list_allocator::LockedHeap;

    #[global_allocator]
    pub static ALLOCATOR: LockedHeap = LockedHeap::empty();

    #[panic_handler]
    fn panic(_info: &PanicInfo) -> ! {
        loop {}
    }

    #[lang = "eh_personality"]
    extern "C" fn rust_eh_personality() {}
}
