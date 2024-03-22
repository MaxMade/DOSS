//! Abstractions for x86_64 assembly.

pub mod instruction;
pub mod operand;

pub mod add;
pub mod and;
pub mod call;
pub mod cmov;
pub mod cmp;
pub mod condition;
pub mod imul;
pub mod jmp;
pub mod lea;
pub mod mov;
pub mod or;
pub mod pop;
pub mod push;
pub mod ret;
pub mod shift;
pub mod sub;
pub mod xor;
