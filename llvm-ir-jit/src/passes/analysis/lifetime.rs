//! Analysis pass to identify lifetime of virtual registers.
//!
//! Based on `Linear Scan Register Allocation on SSA Form` of Wimmer et al.

use core::borrow::Borrow;
use core::fmt::Display;
use core::slice::Iter;

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::instructions::basic_block::BasicBlockID;
use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;
use crate::instructions::operand::VirtualRegister;
use crate::instructions::operand::VirtualRegisterIndirect;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

/// `i`th (starting at `0`) instruction of the function.
pub type Line = usize;

/// Abstraction of lifetime range
#[derive(Debug, Clone, Copy)]
pub struct Range {
    /// Start of range (inclusive)
    from: Line,
    /// End of range (inclusive)
    to: Line,
}

impl Display for Range {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} - {}", self.from, self.to)
    }
}

impl PartialEq for Range {
    fn eq(&self, other: &Self) -> bool {
        self.from == other.from && self.to == other.to
    }
}

impl Eq for Range {}

impl PartialOrd for Range {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.from.partial_cmp(&other.from)
    }
}

impl Ord for Range {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.from.cmp(&other.from)
    }
}

impl Range {
    /// Create a new range
    pub fn new(from: Line, to: Line) -> Self {
        Self { from, to }
    }

    /// Get (inclusive) `from`.
    pub fn get_from(&self) -> Line {
        self.from.clone()
    }

    /// Set (inclusive) `from`.
    pub fn set_from(&mut self, from: Line) {
        self.from = from;
    }

    /// Get (inclusive) `to`.
    pub fn get_to(&self) -> Line {
        self.to.clone()
    }

    /// Set (inclusive) `to`.
    pub fn set_to(&mut self, to: Line) {
        self.to = to;
    }

    /// Check if `self` covers `line`.
    pub fn contains(&self, line: Line) -> bool {
        self.from <= line && line <= self.to
    }

    /// Check if `self` overlaps with `other`.
    pub fn overlaps(&self, other: &Self) -> bool {
        usize::max(self.from, other.from) <= usize::min(self.to, other.to)
    }

    /// Check if `self` overlaps with `other` or are at least adjecent.
    pub fn overlaps_or_adjecent(&self, other: &Self) -> bool {
        let max_from = isize::try_from(usize::max(self.from, other.from)).unwrap();
        let min_to = isize::try_from(usize::min(self.to, other.to)).unwrap();

        max_from - min_to <= 1
    }
}

/// Abstraction of Lifetime information for virtual registers within a single function.
#[derive(Debug)]
pub struct Lifetimes {
    /// Lookup map for virtual registers to lifetime ranges.
    pub(crate) life_times: BTreeMap<VirtualRegister, Vec<Range>>,
}

impl Lifetimes {
    /// Create a empty Lifetime.
    pub fn new() -> Self {
        Self {
            life_times: BTreeMap::new(),
        }
    }

    /// Get an iterator over all known lifetimes
    pub fn life_times(&self, virt_reg: VirtualRegister) -> Iter<'_, Range> {
        self.life_times.get(&virt_reg).unwrap().iter()
    }
}

/// Lifetime information for [`VirtualRegister`].
#[derive(Debug)]
pub struct Lifetime {
    virt_reg: VirtualRegister,
    ranges: Vec<Range>,
}

impl Display for Lifetime {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}: [", self.virt_reg)?;
        for (i, range) in self.ranges.iter().enumerate() {
            write!(f, "{}", range)?;
            if i + 1 < self.ranges.len() {
                write!(f, ", ")?;
            }
        }
        write!(f, "]")
    }
}

impl PartialEq for Lifetime {
    fn eq(&self, other: &Self) -> bool {
        self.virt_reg.eq(&other.virt_reg)
    }
}

impl Eq for Lifetime {}

impl PartialOrd for Lifetime {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.virt_reg.partial_cmp(&other.virt_reg)
    }
}

impl Ord for Lifetime {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.virt_reg.cmp(&other.virt_reg)
    }
}

impl Borrow<VirtualRegister> for Lifetime {
    fn borrow(&self) -> &VirtualRegister {
        &self.virt_reg
    }
}

impl Lifetime {
    /// Create a new `[Lifetime]` instance.
    pub fn new(virt_reg: VirtualRegister) -> Self {
        Self {
            virt_reg,
            ranges: Vec::new(),
        }
    }

    /// Get associated virtual register
    pub fn virt_reg(&self) -> &VirtualRegister {
        &self.virt_reg
    }

    /// Get iterator over all ranges
    pub fn ranges(&self) -> Iter<'_, Range> {
        self.ranges.iter()
    }

    /// Add [`Range]` to `[Lifetime]` and merge if necessary.
    pub fn add_range(&mut self, range: Range) {
        self.ranges.push(range);
        self.ranges.sort();

        let mut i = 0;
        while i < self.ranges.len() {
            let to_be_removed = match (self.ranges.get(i), self.ranges.get(i + 1)) {
                (None, None) => None,
                (None, Some(_)) => None,
                (Some(_), None) => None,
                (Some(prev), Some(next)) => {
                    if prev.overlaps_or_adjecent(next) {
                        let from = Line::min(prev.get_from(), next.get_from());
                        let to = Line::max(prev.get_to(), next.get_to());

                        self.ranges[i].set_from(from);
                        self.ranges[i].set_to(to);
                        Some(i + 1)
                    } else {
                        None
                    }
                }
            };

            if let Some(idx) = to_be_removed {
                self.ranges.remove(idx);
            } else {
                i += 1;
            }
        }
    }

    /// Try to short either first or last range by `position`
    pub fn try_shorten(&mut self, position: Line) -> bool {
        if let Some(first) = self.ranges.first_mut() {
            if first.contains(position) {
                first.set_from(position);
                return true;
            }
        }

        if let Some(last) = self.ranges.last_mut() {
            if last.contains(position) {
                last.set_to(position);
                return true;
            }
        }

        if cfg!(debug_assertions) {
            // Sanity check for debug build: No other range should cover position
            for range in self.ranges.iter() {
                assert!(!range.contains(position));
            }
        }

        false
    }

    /// Check if [`Lifetime`] ends before (non-inclusive) `position`.
    pub fn ends_before(&self, position: Line) -> bool {
        if let Some(last) = self.ranges.last() {
            if last.get_from() < position {
                return true;
            }

            return false;
        }

        true
    }

    /// Get next use of [`Lifetime`] after `position`.
    pub fn next_use_after(&self, position: Line) -> Option<Line> {
        for range in self.ranges.iter() {
            let from = range.get_from();
            if position < from {
                //   +---+
                // x |   |
                //   +---+
                return Some(from);
            }

            let to = range.get_to();
            if position < to {
                //   +---+
                //   |  x|
                //   +---+
                return Some(position + 1);
            }
        }

        None
    }

    /// Check if [`Lifetime`] covers `position`.
    ///
    /// # TODOs
    /// Optimize search algorithm:
    /// |           | worst case | avg. case | best case |
    /// |:---------:|:----------:|:---------:|:---------:|
    /// | current   | O(n)       | O(n)      | O(n)      |
    /// | optimized | O(1)       | O(n)      | O(n)      |
    pub fn covers(&self, position: Line) -> bool {
        for range in self.ranges.iter() {
            if range.contains(position) {
                return true;
            }
        }
        false
    }

    /// Get next intersection of two [`Lifetime`] spans (if any).
    pub fn next_intersection(&self, other: &Lifetime) -> Option<Line> {
        let mut iter_a = self.ranges.iter().peekable();
        let mut iter_b = other.ranges.iter().peekable();

        loop {
            match (iter_a.peek(), iter_b.peek()) {
                (None, None) => {
                    // Nothing left to do!
                    return None;
                }
                (None, Some(_)) => {
                    // Nothing left to do!
                    return None;
                }
                (Some(_), None) => {
                    // Nothing left to do!
                    return None;
                }
                (Some(a), Some(b)) => {
                    let from_max = Line::max(a.get_from(), b.get_from());
                    let to_min = Line::min(a.get_to(), b.get_to());

                    if from_max < to_min {
                        // Found overlapping ranges
                        return Some(from_max);
                    }

                    // Otherwise, check next bigger range
                    if a.get_from() < b.get_from() {
                        iter_a.next();
                    } else {
                        iter_b.next();
                    }
                }
            }
        }
    }
}

/// Pass to gather lifetime information for each function known to bitcode module.
#[derive(Debug)]
pub struct LifetimePass {}

impl LifetimePass {
    /// Create a new Lifetime pass.
    pub fn new() -> Self {
        Self {}
    }
}

impl Pass for LifetimePass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Lifetime]
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::CFG,
            PassIdentifier::Loops,
        ]
    }

    fn requires_invalidation(&self) -> bool {
        false
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        for func in &jit.lowered_functions {
            log::debug!("Running Lifetime pass on function '{}'", func.identifier);

            let cfg = jit.cfgs.get(&func.identifier).unwrap();
            let loops = jit.loops.get(&func.identifier).unwrap();

            // Prepare sets
            let mut intervals: BTreeMap<VirtualRegister, Vec<Range>> = BTreeMap::new();
            for virt_register in func.virtual_registers() {
                intervals.insert(virt_register.clone(), Vec::new());
            }

            let mut live_in: BTreeMap<BasicBlockID, BTreeSet<VirtualRegister>> = BTreeMap::new();
            for basic_block in func.basic_blocks() {
                live_in.insert(basic_block.id, BTreeSet::new());
            }

            // Calculate lifetimes

            // Iterate over all basic block in reverse order
            for basic_block in func.regular_basic_blocks().rev() {
                // Step 1:
                //
                // The initial set of virtual registers that are live at the end of block b is the
                // union of all registers live at the beginning of the successors of b.
                let mut live = BTreeSet::new();
                if let Some(successors) = cfg.successors.get(&basic_block.id) {
                    for successor in successors.iter() {
                        let live_in = live_in.get(successor).unwrap();
                        live.extend(live_in.iter().cloned());
                    }
                }
                if log::log_enabled!(log::Level::Trace) {
                    log::trace!(
                        "Step 1 for {}: Initial live set: [{}]",
                        basic_block.id,
                        live.iter()
                            .map(|reg| reg.to_string())
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                }

                // Step 2:
                //
                // The Phi functions of the successors contribute to the initial live set. For each
                // phi function, the input operand corresponding to `basic block` is added to the
                // live set.
                let label = basic_block.label();
                for successor in cfg.successors.get(&basic_block.id).unwrap().iter() {
                    let successor = func.basic_block_by_id(*successor);
                    for phi in successor.phi() {
                        for (src_label, src_operand) in phi.get_srcs() {
                            if src_label == label {
                                match src_operand {
                                    Operand::VirtualRegister(src_virt_reg)
                                    | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                        virt_reg: src_virt_reg,
                                        size: _,
                                    }) => {
                                        live.insert(src_virt_reg.clone());
                                        log::trace!(
                                            "Step 2 for {}: Added {} to live in set",
                                            basic_block.id,
                                            src_virt_reg
                                        )
                                    }
                                    _ => { /* Nothing to do here! */ }
                                }
                            }
                        }
                    }
                }

                // Step 3:
                // For each live register, an initial live range covering the entire block is
                // added. This live range might be shortened later if the definition of the
                // register is encountered.
                for virt_reg in live.iter() {
                    let from = basic_block.first_line();
                    let to = basic_block.last_line();
                    let range = Range { from, to };

                    // Merge ranges
                    let intervals = intervals.get_mut(&virt_reg).unwrap();
                    if let Some(other) = intervals
                        .iter_mut()
                        .find(|other| other.overlaps_or_adjecent(&range))
                    {
                        other.set_from(Line::min(other.get_from(), range.get_from()));
                        other.set_to(Line::max(other.get_to(), range.get_to()));
                    } else {
                        intervals.push(range);
                    }
                    log::trace!(
                        "Step 3 for {}: Set interval of {} to {}",
                        basic_block.id,
                        virt_reg,
                        range
                    )
                }

                // Step 4:
                //
                // All operations of `basic_block` are processed in reverse order.
                for instruction in basic_block.instructions().rev() {
                    // Step 4.1:
                    //
                    // All operations of `basic_block` are processed in reverse order. A definition
                    // of a virtual register (as an output operand), shortens the curent range of
                    // the register’s lifetime interval.
                    match instruction {
                        Instruction::Add(add) => {
                            match add.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::And(and) => {
                            match and.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Call(call) => {
                            // TODO: Mark caller-saved registers as alive
                            log::warn!("TODO: Mark caller-saved registers as alive!");

                            match call.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Cmp(cmp) => {
                            match cmp.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Jmp(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Lea(lea) => {
                            match lea.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Mov(mov) => {
                            match mov.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::MovSx(mov) => {
                            match mov.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::MovZx(mov) => {
                            match mov.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::CMov(cmov) => {
                            match cmov.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Ret(_) => {
                            // Nothing to here!
                        }
                        Instruction::Sub(sub) => {
                            match sub.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Push(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Pop(pop) => {
                            match pop.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Shift(shift) => {
                            match shift.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                            "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                            basic_block.id,
                                            dst,
                                            instruction
                                            );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Or(or) => {
                            match or.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                    "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                    basic_block.id,
                                    dst,
                                    instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Xor(xor) => {
                            match xor.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    if let Some(interval) =
                                        intervals.get_mut(&dst).unwrap().last_mut()
                                    {
                                        interval.from = instruction.get_idx();
                                        log::trace!(
                                            "Step 4.1 for {}: Set interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            interval,
                                            instruction
                                        );
                                    } else {
                                        let range = Range {
                                            from: instruction.get_idx(),
                                            to: instruction.get_idx(),
                                        };
                                        intervals.get_mut(&dst).unwrap().push(range);
                                        log::trace!(
                                            "Step 4.1 for {}: Add interval for {} to {} ({})",
                                            basic_block.id,
                                            dst,
                                            range,
                                            instruction
                                        );
                                    }

                                    live.remove(&dst);
                                    log::trace!(
                                        "Step 4.1 for {}: Remove {} from set of live variables ({})",
                                        basic_block.id,
                                        dst,
                                        instruction
                                        );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                    }

                    // Step 4.2
                    //
                    // All use of a virtual register (as an input operand), adds a new range to the
                    // lifetime interval.
                    match instruction {
                        Instruction::Add(add) => {
                            match add.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::And(and) => {
                            match and.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    )
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Call(call) => {
                            for parameter in call.get_parameters() {
                                match parameter {
                                    Operand::VirtualRegister(src)
                                    | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    }) => {
                                        let range = Range {
                                            from: basic_block.first_line(),
                                            to: instruction.get_idx(),
                                        };

                                        let intervals = intervals.get_mut(&src).unwrap();
                                        if let Some(other) = intervals
                                            .iter_mut()
                                            .find(|other| other.overlaps_or_adjecent(&range))
                                        {
                                            other.set_from(Line::min(
                                                other.get_from(),
                                                range.get_from(),
                                            ));
                                            other.set_to(Line::max(other.get_to(), range.get_to()));
                                        } else {
                                            intervals.push(range);
                                        }

                                        live.insert(src.clone());
                                        log::trace!(
                                            "Step 4.2 for {}: Add {} to set of live variables ({})",
                                            basic_block.id,
                                            src,
                                            instruction
                                        );
                                    }
                                    _ => { /* Nothing to do here! */ }
                                }
                            }
                        }
                        Instruction::Cmp(cmp) => {
                            match cmp.get_left_src() {
                                Some(Operand::VirtualRegister(left_src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: left_src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&left_src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(left_src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        left_src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            };

                            match cmp.get_right_src() {
                                Some(Operand::VirtualRegister(right_src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: right_src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&right_src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(right_src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        right_src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Jmp(jmp) => {
                            match jmp.get_condition() {
                                Some(Operand::VirtualRegister(condition))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: condition,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&condition).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(condition.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        condition,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            match jmp.get_target() {
                                Operand::VirtualRegister(target)
                                | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                    virt_reg: target,
                                    size: _,
                                }) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&target).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(target.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        target,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Lea(lea) => {
                            match lea.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            match lea.get_index() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Mov(mov) => {
                            match mov.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::MovSx(mov) => {
                            match mov.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::MovZx(mov) => {
                            match mov.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::CMov(cmov) => {
                            match cmov.get_condition() {
                                Operand::VirtualRegister(condition)
                                | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                    virt_reg: condition,
                                    size: _,
                                }) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&condition).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(condition.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        condition,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            match cmov.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Ret(_) => {
                            // Nothing to here!
                        }
                        Instruction::Sub(sub) => {
                            match sub.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Push(push) => {
                            match push.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Pop(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Shift(shift) => {
                            match shift.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Or(or) => {
                            match or.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Xor(xor) => {
                            match xor.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    let range = Range {
                                        from: basic_block.first_line(),
                                        to: instruction.get_idx(),
                                    };

                                    let intervals = intervals.get_mut(&src).unwrap();
                                    if let Some(other) = intervals
                                        .iter_mut()
                                        .find(|other| other.overlaps_or_adjecent(&range))
                                    {
                                        other.set_from(Line::min(
                                            other.get_from(),
                                            range.get_from(),
                                        ));
                                        other.set_to(Line::max(other.get_to(), range.get_to()));
                                    } else {
                                        intervals.push(range);
                                    }

                                    live.insert(src.clone());
                                    log::trace!(
                                        "Step 4.2 for {}: Add {} to set of live variables ({})",
                                        basic_block.id,
                                        src,
                                        instruction
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                    }
                }

                // Step 5:
                //
                // The output operand of every Phi function is only removed from the set of live
                // registers.
                for phi in basic_block.phi() {
                    match phi.get_dst() {
                        Some(Operand::VirtualRegister(dst))
                        | Some(Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg: dst,
                            size: _,
                        })) => {
                            live.remove(&dst);
                            log::trace!(
                                "Step 5 of {}: Remove {} from live set",
                                basic_block.id,
                                dst
                            );
                        }
                        _ => { /* Nothing to do here! */ }
                    }
                }

                // Step 6:
                //
                // When a loop’s end block is processed, the loop header has not been processed.
                // Therefore, registers that are alive for the entire loop are missing at this
                // time. These registers are known at the time the loop header is processed: All
                // registers live at the beginning of the loop header must be live for the entire
                // loop, because they are defined before the loop and used inside or after it.
                // Using the property that all blocks of a loop are contiguous in the linear block
                // order, it is sufficient to add one live range, spanning the entire loop, for
                // each register that is live at the beginning of the loop header.
                for natural_loop in loops.natural_loops.iter() {
                    // Skip all irrelevant loops
                    if natural_loop.back_edge().to != basic_block.id {
                        continue;
                    }

                    for virt_reg in live.iter() {
                        let from = basic_block.first_line();
                        let to = func
                            .basic_block_by_id(natural_loop.back_edge().from())
                            .last_line();
                        let range = Range { from, to };

                        // Merge ranges
                        let intervals = intervals.get_mut(&virt_reg).unwrap();
                        if let Some(other) = intervals
                            .iter_mut()
                            .find(|other| other.overlaps_or_adjecent(&range))
                        {
                            other.set_from(Line::min(other.get_from(), range.get_from()));
                            other.set_to(Line::max(other.get_to(), range.get_to()));
                        } else {
                            intervals.push(range);
                        }

                        log::trace!(
                            "Step 6 of {}: Extend interval of {} to {}",
                            basic_block.id,
                            virt_reg,
                            range
                        );
                    }
                }

                // Step 7:
                //
                // Finally, the current set of `live` registers is saved in the `live_in` field of
                // the block.
                *live_in.get_mut(&basic_block.id).unwrap() = live;
            }

            if log::log_enabled!(log::Level::Debug) {
                for (virt_reg, ranges) in intervals.iter() {
                    for range in ranges {
                        log::trace!("{}: {}", virt_reg, range);
                    }
                }
            }

            let lifetime = Lifetimes {
                life_times: intervals,
            };

            jit.lifetimes.insert(func.identifier.clone(), lifetime);
        }
        Ok(())
    }
}
