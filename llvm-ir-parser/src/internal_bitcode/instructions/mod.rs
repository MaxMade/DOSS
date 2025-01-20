//! Abstraction of LLVM 15 Instructions.

pub mod alloca;
pub mod atomicload;
pub mod atomicrmw;
pub mod atomicstore;
pub mod bin_op;
pub mod br;
pub mod call;
pub mod cast_op;
pub mod cmpxchg;
pub mod debug_loc;
pub mod declare_blocks;
pub mod extract_val;
pub mod gep;
pub mod icmp;
pub mod instruction;
pub mod load;
pub mod phi;
pub mod ret;
pub mod select;
pub mod store;
pub mod switch;
pub mod unreachable;
pub mod atomicfence;
