//! Analysis pass to identify lifetime of virtual registers.
//!
//! Based on `Positionar Scan Register Allocation on SSA Form` of Wimmer et al.

use core::borrow::Borrow;
use core::fmt::Display;
use core::mem;

use alloc::collections::btree_set::Iter;
use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::instructions::basic_block::BasicBlock;
use crate::instructions::basic_block::BasicBlockID;
use crate::instructions::function::Function;
use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;
use crate::instructions::operand::PhysicalRegister;
use crate::instructions::operand::PhysicalRegisterIndirect;
use crate::instructions::operand::VirtualRegister;
use crate::instructions::operand::VirtualRegisterIndirect;
use crate::instructions::position::Position;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

/// Abstraction of lifetime range
#[derive(Debug, Clone, Copy)]
pub struct Range {
    /// Start of range (inclusive)
    from: Position,
    /// End of range (inclusive)
    to: Position,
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
    pub fn new(from: Position, to: Position) -> Self {
        Self { from, to }
    }

    /// Get (inclusive) `from`.
    pub fn get_from(&self) -> Position {
        self.from.clone()
    }

    /// Set (inclusive) `from`.
    pub fn set_from(&mut self, from: Position) {
        self.from = from;
    }

    /// Get (inclusive) `to`.
    pub fn get_to(&self) -> Position {
        self.to.clone()
    }

    /// Set (inclusive) `to`.
    pub fn set_to(&mut self, to: Position) {
        self.to = to;
    }

    /// Check if `self` covers `line`.
    pub fn contains(&self, line: Position) -> bool {
        self.from <= line && line <= self.to
    }

    /// Check if `self` overlaps with `other`.
    pub fn overlaps(&self, other: &Self) -> bool {
        Position::max(self.from, other.from) <= Position::min(self.to, other.to)
    }

    /// Check if `self` overlaps with `other` or are at least adjecent.
    pub fn overlaps_or_adjecent(&self, other: &Self) -> bool {
        let max_from = Position::max(self.from, other.from);
        let min_to = Position::min(self.to, other.to);

        assert!(max_from.function() == min_to.function());
        assert!(max_from.function() == min_to.function());

        // max_from - min_to <= 1
        max_from.instruction() <= min_to.instruction() + 1usize
    }
}

/// Abstraction of Lifetime information for virtual registers within a single function.
#[derive(Debug)]
pub struct Lifetimes {
    life_times: BTreeSet<Lifetime>,
}

impl Lifetimes {
    /// Create a empty Lifetime set.
    pub fn new() -> Self {
        Self {
            life_times: BTreeSet::new(),
        }
    }

    /// Add a new [`Lifetime`] information.
    pub fn add_lifetime(&mut self, lifetime: Lifetime) {
        self.life_times.insert(lifetime);
    }

    /// Get a slice of all known lifetimes for a [`VirtualRegister`].
    pub fn try_get_lifetime_for_virt_reg(&self, virt_reg: &VirtualRegister) -> Option<&Lifetime> {
        self.life_times
            .get(&Operand::VirtualRegister(virt_reg.clone()))
    }

    /// Get a slice of all known lifetimes for a [`PhysicalRegister`].
    pub fn try_get_lifetime_for_phys_reg(&self, phys_reg: &PhysicalRegister) -> Option<&Lifetime> {
        self.life_times
            .get(&Operand::PhysicalRegister(phys_reg.clone()))
    }

    /// Get a slice of all known lifetimes for a [`Operand`].
    pub fn get_lifetime(&self, operand: &Operand) -> Option<&Lifetime> {
        self.life_times.get(operand)
    }

    /// Remove [`Lifetime`] information.
    pub fn remove_lifetime(&mut self) -> Option<Lifetime> {
        self.life_times.pop_first()
    }

    /// Get an iterator over all [`Lifetime`]s.
    pub fn lifetimes(&self) -> Iter<Lifetime> {
        self.life_times.iter()
    }

    /// Check if [`Operand`] is alive at [`Position`].
    pub fn is_alive(&self, operand: &Operand, position: &Position) -> bool {
        match operand {
            Operand::LocalSymbol(_) => panic!(),
            Operand::GlobalSymbol(_) => panic!(),
            Operand::FunctionSymbol(_) => panic!(),
            Operand::Label(_) => panic!(),
            Operand::Immediate(_) => panic!(),
            Operand::VirtualRegisterIndirect(_) => panic!(),
            Operand::PhysicalRegisterIndirect(_) => panic!(),
            Operand::Blob(_) => panic!(),
            _ => { /* Let's see */ }
        }

        for lifetime in self.life_times.iter() {
            if !lifetime.ranges().iter().any(|range| range.contains(*position)) {
                continue;
            }

            match operand {
                Operand::VirtualRegister(virt_reg_a) | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect { virt_reg: virt_reg_a, ..}) => {
                    if let Operand::VirtualRegister(virt_reg_b) = &lifetime.operand {
                        if virt_reg_a == virt_reg_b {
                            return true;
                        }
                    }
                }
                Operand::PhysicalRegister(phys_reg_a) | Operand::PhysicalRegisterIndirect(PhysicalRegisterIndirect { phys_reg: phys_reg_a, ..}) => {
                    if let Operand::PhysicalRegister(phys_reg_b) = &lifetime.operand {
                        if PhysicalRegister::in_group(*phys_reg_a, *phys_reg_b) {
                            return true;
                        }
                    }
                }
                _ => panic!(),
            }
        }

        return false;
    }
}

/// Lifetime information for [`Operand`] ([`VirtualRegister`]/[`PhysicalRegister`]).
///
/// # TODOs
/// To prevent bad design decision, the [`Clone`] trait should not be derived.
#[derive(Debug, Clone)]
pub struct Lifetime {
    operand: Operand,
    accesses: Vec<Position>,
    ranges: Vec<Range>,
}

impl Display for Lifetime {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}: [", self.operand)?;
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
        self.operand.eq(&other.operand)
    }
}

impl Eq for Lifetime {}

impl PartialOrd for Lifetime {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.operand.partial_cmp(&other.operand)
    }
}

impl Ord for Lifetime {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.operand.cmp(&other.operand)
    }
}

impl Borrow<Operand> for Lifetime {
    fn borrow(&self) -> &Operand {
        &self.operand
    }
}

impl Lifetime {
    /// Create a new `[Lifetime]` instance.
    pub fn new(operand: Operand) -> Self {
        Self {
            operand,
            accesses: Vec::new(),
            ranges: Vec::new(),
        }
    }

    /// Get associated [`Operand`].
    pub fn get_operand(&self) -> &Operand {
        &self.operand
    }

    /// Set associated [`Operand`].
    pub fn set_operand(&mut self, operand: Operand) {
        self.operand = operand;
    }

    /// Try to get associated [`VirtualRegister`].
    pub fn try_get_virt_reg(&self) -> Option<&VirtualRegister> {
        if let Operand::VirtualRegister(virt_reg) = &self.operand {
            return Some(virt_reg);
        }

        None
    }

    /// Try to get associated [`PhysicalRegister`].
    pub fn try_get_phys_reg(&self) -> Option<&PhysicalRegister> {
        if let Operand::PhysicalRegister(phys_reg) = &self.operand {
            return Some(phys_reg);
        }

        None
    }

    /// Get iterator over all accesses
    pub fn accesses(&self) -> &[Position] {
        &self.accesses[..]
    }

    /// Get (immutable) iterator over all ranges
    pub fn ranges(&self) -> &[Range] {
        &self.ranges[..]
    }

    /// Get (mutable) iterator over all ranges
    pub fn ranges_mut(&mut self) -> &mut [Range] {
        &mut self.ranges[..]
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
                        let from = Position::min(prev.get_from(), next.get_from());
                        let to = Position::max(prev.get_to(), next.get_to());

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

    /// Add `position` as read access.
    pub fn add_access(&mut self, position: Position) {
        self.accesses.push(position);
        self.accesses.sort();
    }

    /// Try to short either first or last range by `position`
    pub fn try_shorten(&mut self, position: Position) -> bool {
        for range in self.ranges.iter_mut() {
            if range.contains(position) {
                range.set_from(position);
                return true;
            }
        }

        false
    }

    /// Check if [`Lifetime`] ends before (non-inclusive) `position`.
    pub fn ends_before(&self, position: Position) -> bool {
        if let Some(last) = self.ranges.last() {
            if last.get_to() < position {
                return true;
            }

            return false;
        }

        true
    }

    /// Get next use of [`Lifetime`] after `position`.
    pub fn next_use_after(&self, position: Position) -> Option<Position> {
        if let Some(first) = self.ranges.first() {
            if position <= first.get_from() {
                return Some(first.get_from());
            }
        }

        match self.accesses.binary_search(&position) {
            Ok(idx) => Some(self.accesses[idx]),
            Err(idx) => self.accesses.get(idx).cloned(),
        }
    }

    /// Check if [`Lifetime`] covers `position`.
    ///
    /// # TODOs
    /// Optimize search algorithm:
    /// |           | worst case | avg. case | best case |
    /// |:---------:|:----------:|:---------:|:---------:|
    /// | current   | O(n)       | O(n)      | O(n)      |
    /// | optimized | O(log(n))  | O(log(n)  | O(log(n)) |
    pub fn covers(&self, position: Position) -> bool {
        for range in self.ranges.iter() {
            if range.contains(position) {
                return true;
            }
        }
        false
    }

    /// Get next intersection of two [`Lifetime`] spans (if any).
    pub fn next_intersection(&self, other: &Lifetime) -> Option<Position> {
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
                    let from_max = Position::max(a.get_from(), b.get_from());
                    let to_min = Position::min(a.get_to(), b.get_to());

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

    /// Split [`Lifetime`] before `position`.
    ///
    /// # TODOs
    /// Optimize search algorithm:
    /// |           | worst case | avg. case | best case |
    /// |:---------:|:----------:|:---------:|:---------:|
    /// | current   | O(n)       | O(n)      | O(n)      |
    /// | optimized | O(log(n))  | O(log(n)  | O(log(n)) |
    pub fn split_before(&mut self, position: Position) -> Self {
        // Handle edge case: position is before lifetime => Move lifetime
        if let Some(first) = self.ranges.first() {
            if position <= first.get_from() {
                let mut other = Self {
                    operand: self.get_operand().clone(),
                    accesses: Vec::new(),
                    ranges: Vec::new(),
                };
                mem::swap(&mut self.ranges, &mut other.ranges);
                mem::swap(&mut self.accesses, &mut other.accesses);
                return other;
            }
        }

        // Handle edge case: position is after lifetime => Nothing to do
        if let Some(last) = self.ranges.last() {
            if position > last.get_to() {
                let other = Self {
                    operand: self.get_operand().clone(),
                    accesses: Vec::new(),
                    ranges: Vec::new(),
                };
                return other;
            }
        }

        // Get index for splitting read accesses
        let i_read = match self.accesses.binary_search(&position) {
            Ok(idx) => idx,
            Err(idx) => idx,
        };

        // Case 1: position lies between two continous ranges
        let mut iter = self.ranges.iter().enumerate().peekable();
        while let (Some((_, curr)), Some((i_next, next))) = (iter.next(), iter.next()) {
            if curr.get_to() < position && position < next.get_from() {
                // Split off other
                let mut other = Self {
                    operand: self.get_operand().clone(),
                    accesses: self.accesses.split_off(i_read),
                    ranges: self.ranges.split_off(i_next),
                };

                // Shorten ranges
                self.ranges
                    .last_mut()
                    .unwrap()
                    .set_to(*self.accesses.last().unwrap());
                assert!(
                    self.ranges.last_mut().unwrap().get_from()
                        <= self.ranges.last_mut().unwrap().get_to()
                );

                other
                    .ranges
                    .first_mut()
                    .unwrap()
                    .set_from(*other.accesses.first().unwrap());
                assert!(
                    other.ranges.last_mut().unwrap().get_from()
                        <= other.ranges.last_mut().unwrap().get_to()
                );

                return other;
            }
        }

        // Case 2: position lies within range
        for (i_curr, curr) in self.ranges.iter().enumerate() {
            if curr.contains(position) {
                // Split off other
                let mut other = Self {
                    operand: self.get_operand().clone(),
                    accesses: self.accesses.split_off(i_read),
                    ranges: self.ranges.clone(),
                };
                self.ranges.drain(i_curr + 1..);
                if let Some(i_curr) = i_curr.checked_sub(1) {
                    other.ranges.drain(0..=i_curr);
                }

                // Shorten ranges
                let range = self.ranges.last_mut().unwrap();
                let to = Position::new(
                    position.function(),
                    position.basic_block(),
                    position.instruction() - 1usize,
                );
                range.set_to(to);
                let access = *self.accesses.last().unwrap_or(&Position::MAX);
                if range.contains(access) {
                    range.set_to(access);
                }

                let range = other.ranges.first_mut().unwrap();
                range.set_from(position);
                let access = *other.accesses.first().unwrap_or(&Position::MIN);
                if range.contains(access) {
                    range.set_from(access);
                }

                assert!(
                    self.ranges.last_mut().unwrap().get_from()
                        <= self.ranges.last_mut().unwrap().get_to()
                );
                assert!(
                    other.ranges.last_mut().unwrap().get_from()
                        <= other.ranges.last_mut().unwrap().get_to()
                );

                return other;
            }
        }

        panic!("Did not expect to reach this point!");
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

    fn define_register(
        live: &mut BTreeSet<VirtualRegister>,
        intervals: &mut BTreeSet<Lifetime>,
        function: &Function,
        basic_block: &BasicBlock,
        instruction: &Instruction,
        reg: VirtualRegister,
    ) {
        let mut interval = intervals
            .take(&Operand::VirtualRegister(reg.clone()))
            .unwrap();
        let position = Position::new(
            function.get_idx(),
            basic_block.get_id(),
            instruction.get_idx(),
        );
        if interval.try_shorten(position) {
            log::trace!(
                "Shorten interval for {} to {} ({})",
                reg,
                position,
                instruction
            );
        } else {
            let range = Range {
                from: position,
                to: position,
            };
            interval.add_range(range);
            log::trace!("Add interval for {} to {} ({})", reg, range, instruction);
        }
        interval.add_access(position);
        intervals.insert(interval);

        live.remove(&reg);
        log::trace!(
            "Remove {} from set of live variables ({})",
            reg,
            instruction
        );
    }

    fn use_register(
        live: &mut BTreeSet<VirtualRegister>,
        intervals: &mut BTreeSet<Lifetime>,
        function: &Function,
        basic_block: &BasicBlock,
        instruction: &Instruction,
        reg: VirtualRegister,
    ) {
        let from = basic_block.first_position();
        let to = Position::new(
            function.get_idx(),
            basic_block.get_id(),
            instruction.get_idx(),
        );
        let range = Range { from, to };

        let mut interval = intervals
            .take(&Operand::VirtualRegister(reg.clone()))
            .unwrap();
        let position = Position::new(
            function.get_idx(),
            basic_block.get_id(),
            instruction.get_idx(),
        );
        interval.add_access(position);
        interval.add_range(range);
        intervals.insert(interval);

        live.insert(reg.clone());
        log::trace!("Add {} to set of live variables ({})", reg, instruction);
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

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        for func in &jit.lowered_functions {
            log::debug!("Running Lifetime pass on function '{}'", func.identifier());

            let cfg = jit.cfgs.get(func.identifier()).unwrap();
            let loops = jit.loops.get(func.identifier()).unwrap();

            // Prepare sets
            let mut intervals = BTreeSet::new();
            for virt_register in func.virtual_registers() {
                let mut lifetime = Lifetime::new(Operand::VirtualRegister(virt_register.clone()));
                if func
                    .get_pos_of_virt_parameter(virt_register.clone())
                    .is_some()
                {
                    let position = Position::new(
                        func.get_idx(),
                        BasicBlock::ENTRY.get_id(),
                        InstructionIndex::new(1),
                    );
                    lifetime.add_access(position);
                }
                intervals.insert(lifetime);
            }

            let mut live_in: BTreeMap<BasicBlockID, BTreeSet<VirtualRegister>> = BTreeMap::new();
            for basic_block in func.basic_blocks() {
                live_in.insert(basic_block.get_id(), BTreeSet::new());
            }

            // Calculate lifetimes

            // Iterate over all basic block in reverse order
            for basic_block in func.regular_basic_blocks().rev() {
                // Step 1:
                //
                // The initial set of virtual registers that are live at the end of block b is the
                // union of all registers live at the beginning of the successors of b.
                let mut live = BTreeSet::new();
                if let Some(successors) = cfg.successors.get(&basic_block.get_id()) {
                    for successor in successors.iter() {
                        let live_in = live_in.get(successor).unwrap();
                        live.extend(live_in.iter().cloned());
                    }
                }
                if log::log_enabled!(log::Level::Trace) {
                    log::trace!(
                        "Step 1 for {}: Initial live set: [{}]",
                        basic_block.get_id(),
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
                //
                // XXX: If a branch is not taken, an additional basic block with an JMP instruction to
                // the subsequent basic block is inserted. This breaks the original others
                // assumption of phi functions. Thus, a work-around is used...
                let label = basic_block.label();
                for basic_block in func.regular_basic_blocks() {
                    for phi in basic_block.phi() {
                        for (src_label, src_operand) in phi.get_srcs() {
                            if src_label == label {
                                match src_operand {
                                    Operand::VirtualRegister(src_virt_reg)
                                    | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                        virt_reg: src_virt_reg,
                                        size: _,
                                    }) => {
                                        let mut interval = intervals
                                            .take(&Operand::VirtualRegister(src_virt_reg.clone()))
                                            .unwrap();
                                        let position = Position::new(
                                            func.get_idx(),
                                            basic_block.get_id(),
                                            phi.get_idx(),
                                        );
                                        interval.add_access(position);
                                        intervals.insert(interval);

                                        live.insert(src_virt_reg.clone());
                                        log::trace!(
                                            "Step 2 for {}: Added {} to live in set",
                                            basic_block.get_id(),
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
                    let from = basic_block.first_position();
                    let to = basic_block.last_position();
                    let range = Range { from, to };

                    // Merge ranges
                    let mut interval = intervals
                        .take(&Operand::VirtualRegister(virt_reg.clone()))
                        .unwrap();
                    interval.add_range(range);
                    intervals.insert(interval);
                    log::trace!(
                        "Step 3 for {}: Set interval of {} to {}",
                        basic_block.get_id(),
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
                    log::trace!(
                        "Step 4.1 for {}: Process definition of virtual registers for {}",
                        basic_block.get_id(),
                        instruction
                    );
                    match instruction {
                        Instruction::Add(add) => {
                            if let Some(Operand::VirtualRegister(dst)) = add.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::And(and) => {
                            if let Some(Operand::VirtualRegister(dst)) = and.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Call(call) => {
                            if let Some(Operand::VirtualRegister(dst)) = call.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }

                            if let Operand::VirtualRegister(dst) = call.get_target() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Cmp(cmp) => {
                            if let Some(Operand::VirtualRegister(dst)) = cmp.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Jmp(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Lea(lea) => {
                            if let Some(Operand::VirtualRegister(dst)) = lea.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Mov(mov) => {
                            if let Some(Operand::VirtualRegister(dst)) = mov.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::MovSx(mov) => {
                            if let Some(Operand::VirtualRegister(dst)) = mov.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::MovZx(mov) => {
                            if let Some(Operand::VirtualRegister(dst)) = mov.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Mul(mul) => {
                            if let Some(Operand::VirtualRegister(dst)) = mul.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::CMov(cmov) => {
                            if let Some(Operand::VirtualRegister(dst)) = cmov.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Ret(_) => {
                            // Nothing to here!
                        }
                        Instruction::Sub(sub) => {
                            if let Some(Operand::VirtualRegister(dst)) = sub.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Unreachable(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Push(_) => {
                            // Nothing to do here!
                        }
                        Instruction::Pop(pop) => {
                            if let Some(Operand::VirtualRegister(dst)) = pop.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Shift(shift) => {
                            if let Some(Operand::VirtualRegister(dst)) = shift.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Or(or) => {
                            if let Some(Operand::VirtualRegister(dst)) = or.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Xor(xor) => {
                            if let Some(Operand::VirtualRegister(dst)) = xor.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::UDiv(div) => {
                            if let Operand::VirtualRegister(quotient) = div.get_quotient() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    quotient.clone(),
                                );
                            }
                            if let Operand::VirtualRegister(remainder) = div.get_remainder() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    remainder.clone(),
                                );
                            }
                        }
                        Instruction::SDiv(div) => {
                            if let Operand::VirtualRegister(quotient) = div.get_quotient() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    quotient.clone(),
                                );
                            }
                            if let Operand::VirtualRegister(remainder) = div.get_remainder() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    remainder.clone(),
                                );
                            }
                        }
                        Instruction::AtomicExchange(exchange) => {
                            match exchange.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::define_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        dst,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::AtomicExchangeAdd(exchange) => {
                            match exchange.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::define_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        dst,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::AtomicExchangeSub(exchange) => {
                            match exchange.get_dst() {
                                Some(Operand::VirtualRegister(dst))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: dst,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::define_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        dst,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::AtomicLoad(load) => {
                            if let Some(Operand::VirtualRegister(dst)) = load.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::AtomicStore(store) => {
                            if let Some(Operand::VirtualRegister(dst)) = store.get_dst() {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                    }

                    // Step 4.2
                    //
                    // All use of a virtual register (as an input operand), adds a new range to the
                    // lifetime interval.
                    log::trace!(
                        "Step 4.2 for {}: Process use of virtual registers for {}",
                        basic_block.get_id(),
                        instruction
                    );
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = add.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = and.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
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
                                        LifetimePass::use_register(
                                            &mut live,
                                            &mut intervals,
                                            func,
                                            basic_block,
                                            instruction,
                                            src.clone(),
                                        );
                                    }
                                    _ => { /* Nothing to do here! */ }
                                }
                            }

                            match call.get_target() {
                                Operand::VirtualRegister(src)
                                | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                    virt_reg: src,
                                    size: _,
                                }) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src.clone(),
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = call.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Cmp(cmp) => {
                            match cmp.get_left_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            };

                            match cmp.get_right_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = cmp.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        condition,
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        target,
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = lea.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = mov.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = mov.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = mov.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Mul(mul) => {
                            match mul.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = mul.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::CMov(cmov) => {
                            match cmov.get_condition() {
                                Operand::VirtualRegister(condition)
                                | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                    virt_reg: condition,
                                    size: _,
                                }) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        condition,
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = cmov.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Ret(ret) => {
                            match ret.get_src() {
                                None => { /* Nothing to do! */ }
                                Some(Operand::Immediate(_)) => { /* Nothing to do! */ }
                                Some(Operand::PhysicalRegister(_)) => { /* Nothing to do! */ }
                                Some(Operand::PhysicalRegisterPair(_, _)) => { /* Nothing to do! */
                                }
                                Some(Operand::VirtualRegister(src)) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                Some(Operand::VirtualRegisterPair(src_a, src_b)) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src_a,
                                    );

                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src_b,
                                    );
                                }
                                _ => panic!("{:?}", ret),
                            };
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = sub.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::Unreachable(_) => {
                            // Nothing to do here!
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }
                        }
                        Instruction::Pop(pop) => {
                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = pop.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = shift.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = or.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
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
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = xor.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::UDiv(div) => {
                            if let Operand::VirtualRegister(lower_dividend) =
                                div.get_lower_dividend()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    lower_dividend.clone(),
                                );
                            }
                            if let Operand::VirtualRegister(upper_dividend) =
                                div.get_upper_dividend()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    upper_dividend.clone(),
                                );
                            }
                            match div.get_divisor() {
                                Operand::VirtualRegister(divisor)
                                | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                    virt_reg: divisor,
                                    size: _,
                                }) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        divisor.clone(),
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                virt_reg: quotient,
                                ..
                            }) = div.get_quotient()
                            {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    quotient.clone(),
                                );
                            }
                            if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                virt_reg: remainder,
                                ..
                            }) = div.get_remainder()
                            {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    remainder.clone(),
                                );
                            }
                        }
                        Instruction::SDiv(div) => {
                            if let Operand::VirtualRegister(lower_dividend) =
                                div.get_lower_dividend()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    lower_dividend.clone(),
                                );
                            }
                            if let Operand::VirtualRegister(upper_dividend) =
                                div.get_upper_dividend()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    upper_dividend.clone(),
                                );
                            }
                            match div.get_divisor() {
                                Operand::VirtualRegister(divisor)
                                | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                    virt_reg: divisor,
                                    size: _,
                                }) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        divisor.clone(),
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                virt_reg: quotient,
                                ..
                            }) = div.get_quotient()
                            {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    quotient.clone(),
                                );
                            }
                            if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                virt_reg: remainder,
                                ..
                            }) = div.get_remainder()
                            {
                                LifetimePass::define_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    remainder.clone(),
                                );
                            }
                        }
                        Instruction::AtomicExchange(exchange) => {
                            match exchange.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            match exchange.get_target() {
                                Operand::VirtualRegister(target)
                                | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                    virt_reg: target,
                                    size: _,
                                }) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        target,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = exchange.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::AtomicExchangeAdd(exchange) => {
                            match exchange.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            match exchange.get_target() {
                                Operand::VirtualRegister(target)
                                | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                    virt_reg: target,
                                    size: _,
                                }) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        target,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = exchange.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::AtomicExchangeSub(exchange) => {
                            match exchange.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            match exchange.get_target() {
                                Operand::VirtualRegister(target)
                                | Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                    virt_reg: target,
                                    size: _,
                                }) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        target,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = exchange.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::AtomicLoad(load) => {
                            match load.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = load.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
                            }
                        }
                        Instruction::AtomicStore(store) => {
                            match store.get_src() {
                                Some(Operand::VirtualRegister(src))
                                | Some(Operand::VirtualRegisterIndirect(
                                    VirtualRegisterIndirect {
                                        virt_reg: src,
                                        size: _,
                                    },
                                )) => {
                                    LifetimePass::use_register(
                                        &mut live,
                                        &mut intervals,
                                        func,
                                        basic_block,
                                        instruction,
                                        src,
                                    );
                                }
                                _ => { /* Nothing to do here! */ }
                            }

                            if let Some(Operand::VirtualRegisterIndirect(
                                VirtualRegisterIndirect { virt_reg: dst, .. },
                            )) = store.get_dst()
                            {
                                LifetimePass::use_register(
                                    &mut live,
                                    &mut intervals,
                                    func,
                                    basic_block,
                                    instruction,
                                    dst,
                                );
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
                            let mut interval = intervals
                                .take(&Operand::VirtualRegister(dst.clone()))
                                .unwrap();
                            interval.add_access(Position::new(
                                func.get_idx(),
                                basic_block.get_id(),
                                phi.get_idx(),
                            ));
                            intervals.insert(interval);

                            live.remove(&dst);
                            log::trace!(
                                "Step 5 of {}: Remove {} from live set",
                                basic_block.get_id(),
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
                    if natural_loop.back_edge().to != basic_block.get_id() {
                        continue;
                    }

                    for virt_reg in live.iter() {
                        let from = basic_block.first_position();
                        let to = func
                            .basic_block_by_id(natural_loop.back_edge().from())
                            .last_position();
                        let range = Range { from, to };

                        // Merge ranges
                        let mut interval = intervals
                            .take(&Operand::VirtualRegister(virt_reg.clone()))
                            .unwrap();
                        interval.add_range(range);
                        intervals.insert(interval);

                        log::trace!(
                            "Step 6 of {}: Extend interval of {} to {}",
                            basic_block.get_id(),
                            virt_reg,
                            range
                        );
                    }
                }

                // Step 7:
                //
                // Finally, the current set of `live` registers is saved in the `live_in` field of
                // the block.
                *live_in.get_mut(&basic_block.get_id()).unwrap() = live;
            }

            if log::log_enabled!(log::Level::Trace) {
                for interval in intervals.iter() {
                    for range in interval.ranges() {
                        log::trace!("{}", range);
                    }
                }
            }

            let lifetime = Lifetimes {
                life_times: intervals,
            };

            jit.lifetimes
                .insert(func.identifier().to_string(), lifetime);
        }
        Ok(())
    }
}
