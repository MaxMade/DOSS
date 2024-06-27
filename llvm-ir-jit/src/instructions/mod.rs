//! Abstraction related to lowered instructions.

pub mod add;
pub mod and;
pub mod atomics;
pub mod basic_block;
pub mod call;
pub mod cmp;
pub mod div;
pub mod function;
pub mod instruction;
pub mod jmp;
pub mod label;
pub mod lea;
pub mod mov;
pub mod mul;
pub mod operand;
pub mod or;
pub mod phi;
pub mod pop;
pub mod position;
pub mod predicate;
pub mod push;
pub mod ret;
pub mod shift;
pub mod sub;
pub mod unreachable;
pub mod xor;
