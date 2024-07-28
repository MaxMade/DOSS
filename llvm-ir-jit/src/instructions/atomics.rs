//! Atomic instructions

use core::fmt::Display;

use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// Memory Ordering
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ordering {
    /// Relaxed operation: there are no synchronization or ordering constraints imposed on other
    /// reads or writes, only this operation's atomicity is guaranteed.
    Relaxed,
    /// A load operation with this memory order performs the acquire operation on the affected
    /// memory location: no reads or writes in the current thread can be reordered before this
    /// load. All writes in other threads that release the same atomic variable are visible in the
    /// current thread.
    Acquire,
    /// A store operation with this memory order performs the release operation: no reads or writes
    /// in the current thread can be reordered after this store. All writes in the current thread
    /// are visible in other threads that acquire the same atomic variable (see Release-Acquire
    /// ordering below) and writes that carry a dependency into the atomic variable become visible
    /// in other threads that consume the same atomic.
    Release,
    /// A read-modify-write operation with this memory order is both an acquire operation and a
    /// release operation. No memory reads or writes in the current thread can be reordered before
    /// the load, nor after the store. All writes in other threads that release the same atomic
    /// variable are visible before the modification and the modification is visible in other
    /// threads that acquire the same atomic variable.
    AcquireRelease,
    /// A load operation with this memory order performs an acquire operation, a store performs a
    /// release operation, and read-modify-write performs both an acquire operation and a release
    /// operation, plus a single total order exists in which all threads observe all modifications
    /// in the same order.
    SeqentialConsistency,
}

impl Display for Ordering {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Ordering::Relaxed => write!(f, "relaxed"),
            Ordering::Acquire => write!(f, "acquire"),
            Ordering::Release => write!(f, "release"),
            Ordering::AcquireRelease => write!(f, "acq_rel"),
            Ordering::SeqentialConsistency => write!(f, "seq_cst"),
        }
    }
}

/// `Exchange` instructions
#[derive(Debug, Clone)]
pub struct Exchange {
    idx: InstructionIndex,

    /// Target operand.
    target: Operand,

    /// Source operand.
    src: Operand,

    /// Destination operand.
    dst: Operand,

    /// Ordering
    ordering: Ordering,
}

impl Display for Exchange {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = exchange {}, {}", self.dst, self.target, self.src)
    }
}

impl Exchange {
    /// Create a new lowered `Exchange` instruction.
    pub const fn new(src: Operand, target: Operand, dst: Operand, ordering: Ordering) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            target,
            ordering,
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set target operand
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get target operand
    pub fn get_target(&self) -> Operand {
        self.target.clone()
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set ordering
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get ordering
    pub fn get_ordering(&self) -> Ordering {
        self.ordering
    }
}

impl LoweredInstruction for Exchange {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}

/// `Exchange Add` instructions
#[derive(Debug, Clone)]
pub struct ExchangeAdd {
    idx: InstructionIndex,

    /// Target operand.
    target: Operand,

    /// Source operand.
    src: Operand,

    /// Destination operand.
    dst: Operand,

    /// Ordering
    ordering: Ordering,
}

impl Display for ExchangeAdd {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = exchange add {}, {}",
            self.dst, self.target, self.src
        )
    }
}

impl ExchangeAdd {
    /// Create a new lowered `ExchangeAdd` instruction.
    pub const fn new(src: Operand, target: Operand, dst: Operand, ordering: Ordering) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            target,
            ordering,
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set target operand
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get target operand
    pub fn get_target(&self) -> Operand {
        self.target.clone()
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set ordering
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get ordering
    pub fn get_ordering(&self) -> Ordering {
        self.ordering
    }
}

impl LoweredInstruction for ExchangeAdd {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}

/// `Exchange Sub` instructions
#[derive(Debug, Clone)]
pub struct ExchangeSub {
    idx: InstructionIndex,

    /// Target operand.
    target: Operand,

    /// Source operand.
    src: Operand,

    /// Destination operand.
    dst: Operand,

    /// Ordering
    ordering: Ordering,
}

impl Display for ExchangeSub {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = exchange sub {}, {}",
            self.dst, self.target, self.src
        )
    }
}

impl ExchangeSub {
    /// Create a new lowered `ExchangeSub` instruction.
    pub const fn new(src: Operand, target: Operand, dst: Operand, ordering: Ordering) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            target,
            ordering,
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set target operand
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get target operand
    pub fn get_target(&self) -> Operand {
        self.target.clone()
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set ordering
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get ordering
    pub fn get_ordering(&self) -> Ordering {
        self.ordering
    }
}

impl LoweredInstruction for ExchangeSub {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}

/// `ATOMIC STORE` instructions
#[derive(Debug, Clone)]
pub struct Store {
    idx: InstructionIndex,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,

    /// Ordering
    ordering: Ordering,
}

impl Display for Store {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "atomic store {}, {}, {}",
            self.src, self.dst, self.ordering
        )
    }
}

impl Store {
    /// Create a new lowered `Store` instruction.
    pub const fn new(src: Operand, dst: Operand, ordering: Ordering) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            ordering,
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set ordering
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get ordering
    pub fn get_ordering(&self) -> Ordering {
        self.ordering
    }
}

impl LoweredInstruction for Store {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}

/// `ATOMIC LOAD` instructions
#[derive(Debug, Clone)]
pub struct Load {
    idx: InstructionIndex,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,

    /// Ordering
    ordering: Ordering,
}

impl Display for Load {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = atomic load {}, {}",
            self.dst, self.src, self.ordering
        )
    }
}

impl Load {
    /// Create a new lowered `Load` instruction.
    pub const fn new(src: Operand, dst: Operand, ordering: Ordering) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            ordering,
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set ordering
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get ordering
    pub fn get_ordering(&self) -> Ordering {
        self.ordering
    }
}

impl LoweredInstruction for Load {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}

/// `CompareExchange` instructions
#[derive(Debug, Clone)]
pub struct CompareExchange {
    idx: InstructionIndex,

    /// New value.
    new: Operand,

    /// compare value.
    compare: Operand,

    /// Source operand.
    src: Operand,

    /// Destination operand.
    success: Operand,

    /// Destination operand.
    old: Operand,

    /// Ordering
    ordering: Ordering,
}

impl Display for CompareExchange {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}:{} = exchange {}, {}, {}, {}",
            self.success, self.old, self.src, self.compare, self.new, self.ordering
        )
    }
}

impl CompareExchange {
    /// Create a new lowered `CompareExchange` instruction.
    pub const fn new(
        old: Operand,
        success: Operand,
        src: Operand,
        compare: Operand,
        new: Operand,
        ordering: Ordering,
    ) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            ordering,
            new,
            compare,
            src,
            success,
            old,
        }
    }

    /// Set compare
    pub fn set_compare(&mut self, compare: Operand) {
        self.compare = compare;
    }

    /// Get compare
    pub fn get_compare(&self) -> &Operand {
        &self.compare
    }

    /// Set source value
    pub fn set_src(&mut self, new: Operand) {
        self.src = new;
    }

    /// Set new value
    pub fn set_new(&mut self, new: Operand) {
        self.new = new;
    }

    /// Get new value
    pub fn get_new(&self) -> &Operand {
        &self.new
    }

    /// Set old value
    pub fn set_old(&mut self, old: Operand) {
        self.old = old;
    }

    /// Get old value
    pub fn get_old(&self) -> &Operand {
        &self.old
    }

    /// Set success
    pub fn set_success(&mut self, success: Operand) {
        self.success = success;
    }

    /// Get success
    pub fn get_success(&self) -> &Operand {
        &self.success
    }

    /// Set ordering
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get ordering
    pub fn get_ordering(&self) -> Ordering {
        self.ordering
    }
}

impl LoweredInstruction for CompareExchange {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        None
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}
