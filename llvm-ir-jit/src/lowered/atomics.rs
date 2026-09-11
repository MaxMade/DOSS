//! Atomic instructions

use core::fmt::Display;

use crate::debug::location::Location;
use crate::lowered::instruction::InstructionIndex;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::Operand;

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

    debug_loc: Option<Location>,
}

impl Display for Exchange {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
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
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set target [`Operand`].
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get target [`Operand`].
    pub fn get_target(&self) -> &Operand {
        &self.target
    }

    /// Set [`Ordering`].
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get [`Ordering`].
    pub fn get_ordering(&self) -> &Ordering {
        &self.ordering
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

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
        f(&self.target);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
        f(&mut self.target);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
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

    debug_loc: Option<Location>,
}

impl Display for ExchangeAdd {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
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
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set target [`Operand`].
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get target [`Operand`].
    pub fn get_target(&self) -> &Operand {
        &self.target
    }

    /// Set [`Ordering`].
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get [`Ordering`].
    pub fn get_ordering(&self) -> &Ordering {
        &self.ordering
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

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
        f(&self.target);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
        f(&mut self.target);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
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

    debug_loc: Option<Location>,
}

impl Display for ExchangeSub {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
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
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set target [`Operand`].
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get target [`Operand`].
    pub fn get_target(&self) -> &Operand {
        &self.target
    }

    /// Set [`Ordering`].
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get [`Ordering`].
    pub fn get_ordering(&self) -> &Ordering {
        &self.ordering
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

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
        f(&self.target);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
        f(&mut self.target);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}

/// `Exchange And` instructions
#[derive(Debug, Clone)]
pub struct ExchangeAnd {
    idx: InstructionIndex,

    /// Target operand.
    target: Operand,

    /// Source operand.
    src: Operand,

    /// Destination operand.
    dst: Operand,

    /// Ordering
    ordering: Ordering,

    debug_loc: Option<Location>,
}

impl Display for ExchangeAnd {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(
            f,
            "{} = exchange and {}, {}",
            self.dst, self.target, self.src
        )
    }
}

impl ExchangeAnd {
    /// Create a new lowered `ExchangeAnd` instruction.
    pub const fn new(src: Operand, target: Operand, dst: Operand, ordering: Ordering) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            target,
            ordering,
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set target [`Operand`].
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get target [`Operand`].
    pub fn get_target(&self) -> &Operand {
        &self.target
    }

    /// Set [`Ordering`].
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get [`Ordering`].
    pub fn get_ordering(&self) -> &Ordering {
        &self.ordering
    }
}

impl LoweredInstruction for ExchangeAnd {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
        f(&self.target);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
        f(&mut self.target);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}

/// `Exchange Or` instructions
#[derive(Debug, Clone)]
pub struct ExchangeOr {
    idx: InstructionIndex,

    /// Target operand.
    target: Operand,

    /// Source operand.
    src: Operand,

    /// Destination operand.
    dst: Operand,

    /// Ordering
    ordering: Ordering,

    debug_loc: Option<Location>,
}

impl Display for ExchangeOr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(
            f,
            "{} = exchange or {}, {}",
            self.dst, self.target, self.src
        )
    }
}

impl ExchangeOr {
    /// Create a new lowered `ExchangeOr` instruction.
    pub const fn new(src: Operand, target: Operand, dst: Operand, ordering: Ordering) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            target,
            ordering,
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set target [`Operand`].
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get target [`Operand`].
    pub fn get_target(&self) -> &Operand {
        &self.target
    }

    /// Set [`Ordering`].
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get [`Ordering`].
    pub fn get_ordering(&self) -> &Ordering {
        &self.ordering
    }
}

impl LoweredInstruction for ExchangeOr {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
        f(&self.target);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
        f(&mut self.target);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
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

    debug_loc: Option<Location>,
}

impl Display for Store {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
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
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set [`Ordering`].
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get [`Ordering`].
    pub fn get_ordering(&self) -> &Ordering {
        &self.ordering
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

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
        f(&self.dst);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
        f(&mut self.dst);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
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

    debug_loc: Option<Location>,
}

impl Display for Load {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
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
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set [`Ordering`].
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get [`Ordering`].
    pub fn get_ordering(&self) -> &Ordering {
        &self.ordering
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

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}

/// `CompareExchange` instructions
#[derive(Debug, Clone)]
pub struct CompareExchange {
    idx: InstructionIndex,

    /// New desired [`Operand`].
    desired: Operand,

    /// Expected value [`Operand`].
    expected: Operand,

    /// Source [`Operand`].
    src: Operand,

    /// Destination [`Operand`].
    dst: Operand,

    /// Ordering
    ordering: Ordering,

    /// Success
    success: Operand,

    debug_loc: Option<Location>,
}

impl Display for CompareExchange {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(
            f,
            "{} = exchange {}, {}, {}, {} (with success: {})",
            self.dst, self.src, self.expected, self.desired, self.ordering, self.success
        )
    }
}

impl CompareExchange {
    /// Create a new lowered `CompareExchange` instruction.
    pub const fn new(
        dst: Operand,
        src: Operand,
        expected: Operand,
        desired: Operand,
        success: Operand,
        ordering: Ordering,
    ) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            desired,
            expected,
            src,
            dst,
            ordering,
            debug_loc: None,
            success,
        }
    }

    /// Set expected [`Operand`].
    pub fn set_expected(&mut self, compare: Operand) {
        self.expected = compare;
    }

    /// Get expected [`Operand`].
    pub fn get_expected(&self) -> &Operand {
        &self.expected
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, new: Operand) {
        self.src = new;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set desired value [`Operand`].
    pub fn set_desired(&mut self, desired: Operand) {
        self.desired = desired;
    }

    /// Get desired value [`Operand`].
    pub fn get_desired(&self) -> &Operand {
        &self.desired
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, old: Operand) {
        self.dst = old;
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set success [`Operand`].
    pub fn set_success(&mut self, old: Operand) {
        self.success = old;
    }

    /// Get destination [`Operand`].
    pub fn get_success(&self) -> &Operand {
        &self.success
    }

    /// Set [`Ordering`].
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get [`Ordering`].
    pub fn get_ordering(&self) -> &Ordering {
        &self.ordering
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

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.src);
        f(&self.expected);
        f(&self.desired);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
        f(&self.success);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
        f(&mut self.expected);
        f(&mut self.desired);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
        f(&mut self.success);
    }
}

/// `ATOMIC FENCE` instructions
#[derive(Debug, Clone)]
pub struct Fence {
    idx: InstructionIndex,

    /// Ordering
    ordering: Ordering,

    debug_loc: Option<Location>,
}

impl Display for Fence {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(f, "atomic fence {}", self.ordering)
    }
}

impl Fence {
    /// Create a new lowered `fence` instruction.
    pub const fn new(ordering: Ordering) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            ordering,
            debug_loc: None,
        }
    }

    /// Set [`Ordering`].
    pub fn set_ordering(&mut self, ordering: Ordering) {
        self.ordering = ordering;
    }

    /// Get [`Ordering`].
    pub fn get_ordering(&self) -> &Ordering {
        &self.ordering
    }
}

impl LoweredInstruction for Fence {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
    }
}
