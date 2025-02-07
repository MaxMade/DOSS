//! No-operation (NOP) Allocator

use core::alloc::Layout;
use core::marker::PhantomData;

use crate::jit::allocator::Allocator;
use crate::jit::allocator::ExecutableBuffer;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::WritableBuffer;
use crate::jit::assembler::AssemblerError;

/// No-operation (NOP) Allocator
pub struct NOPAllocator(PhantomData<()>);

impl Allocator for NOPAllocator {
    fn allocate_executable_buffer(&self, _: Layout) -> Result<WritableBuffer, AssemblerError> {
        panic!("NOPAllocator must never be used!");
    }

    fn deallocate_executable_buffer(&self, _: ExecutableBuffer) {
        panic!("NOPAllocator must never be used!");
    }

    fn allocate_read_only_buffer(&self, _: Layout) -> Result<WritableBuffer, AssemblerError> {
        panic!("NOPAllocator must never be used!");
    }

    fn deallocate_read_only_buffer(&self, _: ReadOnlyBuffer) {
        panic!("NOPAllocator must never be used!");
    }

    fn allocate_read_write_buffer(&self, _: Layout) -> Result<WritableBuffer, AssemblerError> {
        panic!("NOPAllocator must never be used!");
    }

    fn deallocate_writable_buffer(&self, _: WritableBuffer) {
        panic!("NOPAllocator must never be used!");
    }

    fn promote_executable(&self, _: WritableBuffer) -> ExecutableBuffer {
        panic!("NOPAllocator must never be used!");
    }

    fn promote_read_only(&self, _: WritableBuffer) -> ReadOnlyBuffer {
        panic!("NOPAllocator must never be used!");
    }

    fn demote_from_executable(&self, _: ExecutableBuffer) -> WritableBuffer {
        panic!("NOPAllocator must never be used!");
    }

    fn demote_from_read_only(&self, _: ReadOnlyBuffer) -> WritableBuffer {
        panic!("NOPAllocator must never be used!");
    }
}
