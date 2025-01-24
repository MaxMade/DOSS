//! Analysis pass to identify lifetime of virtual registers.
//!
//! Based on `Positionar Scan Register Allocation on SSA Form` of Wimmer et al.

use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt::Display;
use core::marker::PhantomData;

use alloc::collections::vec_deque::VecDeque;
use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::compiler::compiler::Compiler;
use crate::lowered::basic_block::BasicBlockID;
use crate::lowered::instruction::InstructionIndex;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::Operand;
use crate::lowered::operand::VirtualRegister;
use crate::lowered::operand::VirtualRegisterIndirect;
use crate::lowered::position::Position;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

/// Abstraction of lifetime range.
///
/// Every [`Range`] must target a single specific
/// [`BasicBlock`](crate::lowered::basic_block::BasicBlock).
#[derive(Debug, Clone, Copy)]
pub struct Range {
    /// Start of range (inclusive)
    from: Position,
    /// End of range (inclusive)
    to: Position,
}

impl Display for Range {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "[{},{}]", self.from, self.to)
    }
}

impl PartialEq for Range {
    fn eq(&self, other: &Self) -> bool {
        if self.from == other.from && self.to == other.to {
            return true;
        }

        return false;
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
    fn sanity_check(&self) -> bool {
        if self.from.function() != self.to.function() {
            return false;
        }
        if self.from.basic_block() != self.to.basic_block() {
            return false;
        }
        if self.from.instruction() > self.to.instruction() {
            return false;
        }

        return true;
    }

    /// Create a new range
    pub fn new(from: Position, to: Position) -> Self {
        let range = Self { from, to };
        assert!(range.sanity_check(), "Failed sanity check for {}", range);
        range
    }

    /// Get (inclusive) `from`.
    pub fn get_from(&self) -> Position {
        self.from.clone()
    }

    /// Set (inclusive) `from`.
    pub fn set_from(&mut self, from: Position) {
        self.from = from;
        assert!(self.sanity_check(), "Failed sanity check for {}", self);
    }

    /// Get (inclusive) `to`.
    pub fn get_to(&self) -> Position {
        self.to.clone()
    }

    /// Set (inclusive) `to`.
    pub fn set_to(&mut self, to: Position) {
        self.to = to;
        assert!(self.sanity_check(), "Failed sanity check for {}", self);
    }

    /// Check if `self` covers `line`.
    pub fn contains(&self, line: &Position) -> bool {
        self.from <= *line && *line <= self.to
    }

    /// Check if `self` overlaps with `other`.
    pub fn overlaps(&self, other: &Self) -> bool {
        if self.from.function() != other.from.function()
            || self.to.function() != other.to.function()
        {
            return false;
        }

        if self.from.basic_block() != other.from.basic_block()
            || self.to.basic_block() != other.to.basic_block()
        {
            return false;
        }

        Position::max(self.from, other.from) <= Position::min(self.to, other.to)
    }

    /// Try to merge `self` and `other`.
    /// On sucess, `self` is extented and `Ok(())` is returned.
    /// On failure, `self` remains unchanged and `Err(other)` is returned.
    pub fn try_to_merge(&mut self, other: Self) -> Result<(), Self> {
        if !self.overlaps(&other) {
            return Err(other);
        }

        let from = Position::min(self.from, other.from);
        let to = Position::max(self.to, other.to);

        self.set_from(from);
        self.set_to(to);

        Ok(())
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

    /// Take [`Lifetime`] from [`VirtualRegister`].
    pub fn take(&mut self, virt_reg: &VirtualRegister) -> Lifetime {
        self.life_times.take(virt_reg).unwrap()
    }

    /// Gets an iterator that visits the [`Lifetime`] of the underlying [`BTreeSet`] in ascending
    /// order.
    pub fn iter(&self) -> alloc::collections::btree_set::Iter<'_, Lifetime> {
        self.life_times.iter()
    }

    /// Gets an iterator for moving out [`Lifetime`] of the underlying [`BTreeSet`] in ascending
    /// order.
    pub fn into_iter(self) -> alloc::collections::btree_set::IntoIter<Lifetime> {
        self.life_times.into_iter()
    }

    fn add_range(&mut self, virt_reg: &VirtualRegister, range: Range, merge: bool) {
        let lifetime = match self.life_times.take(virt_reg) {
            Some(mut lifetime) => {
                lifetime.add_range(range, merge);
                lifetime
            }
            None => {
                let mut lifetime = Lifetime::new(virt_reg.clone());
                lifetime.add_range(range, merge);
                lifetime
            }
        };

        let unique = self.life_times.insert(lifetime);
        assert!(unique);
    }
}

/// Lifetime information for [`VirtualRegister`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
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

impl Lifetime {
    /// Create a new [`Lifetime`] instance.
    pub fn new(virt_reg: VirtualRegister) -> Self {
        Self {
            virt_reg,
            ranges: Vec::new(),
        }
    }

    /// Add new [`Range`].
    pub fn add_range(&mut self, range: Range, merge: bool) {
        let mut range = range;

        // Get index to insert into sorted list
        let mut index = match self.ranges.binary_search(&range) {
            Ok(insert_at) | Err(insert_at) => insert_at,
        };

        // Check next element
        let mut merged = false;
        if let Some(index) = index.checked_add(1) {
            if let Some(other) = self.ranges.get(index) {
                if range.overlaps(other) {
                    if merge {
                        let other = self.ranges.remove(index);
                        range.try_to_merge(other).unwrap();
                        merged |= true;
                    } else {
                        panic!("Found overlapping ranges: {} and {}", range, other);
                    }
                }
            }
        }
        // Check current element
        if let Some(other) = self.ranges.get(index) {
            if range.overlaps(other) {
                if merge {
                    let other = self.ranges.remove(index);
                    range.try_to_merge(other).unwrap();
                    merged |= true;
                } else {
                    panic!("Found overlapping ranges: {} and {}", range, other);
                }
            }
        }
        // Check previous element
        if let Some(index) = index.checked_sub(1) {
            if let Some(other) = self.ranges.get(index) {
                if range.overlaps(other) {
                    if merge {
                        let other = self.ranges.remove(index);
                        range.try_to_merge(other).unwrap();
                        merged |= true;
                    } else {
                        panic!("Found overlapping ranges: {} and {}", range, other);
                    }
                }
            }
        }

        if merged {
            index = match self.ranges.binary_search(&range) {
                Ok(insert_at) | Err(insert_at) => insert_at,
            };
        }

        // Insert into sorted list
        self.ranges.insert(index, range);
    }

    /// Split [`Lifetime`] before [`Position`].
    pub fn split_before(&mut self, position: &Position) -> Self {
        // Sanity check: Unable to split at beginning of basic block
        if position.instruction() == InstructionIndex::MIN {
            panic!("Unable to split at beginning of basic block!");
        }

        let cb = |range: &Range| {
            if range.contains(position) {
                return Ordering::Equal;
            }
            position.cmp(&range.get_from())
        };

        match self.ranges.binary_search_by(cb) {
            Ok(index) => {
                let range = self.ranges.remove(index);

                let mut other = Lifetime::new(self.virt_reg.clone());
                other.ranges = self.ranges.split_off(index);

                let first_range = Range::new(range.get_from(), *position - 1usize);
                assert!(first_range.get_from() <= first_range.get_to());
                let second_range = Range::new(*position, range.get_to());
                assert!(second_range.get_from() <= second_range.get_to());

                self.ranges.insert(self.ranges.len(), first_range);
                other.ranges.insert(0, second_range);

                return other;
            }
            Err(index) => {
                // Check edge cases:
                if index == 0 || index == self.ranges.len() {
                    panic!("Unable to create zero-length range");
                }

                let mut other = Lifetime::new(self.virt_reg.clone());
                other.ranges = self.ranges.split_off(index);

                return other;
            }
        };
    }

    /// Get associated [`VirtualRegister`].
    pub fn get_virtual_register(&self) -> &VirtualRegister {
        &self.virt_reg
    }

    /// Get underlying [`Range`]s.
    pub fn ranges(&self) -> &[Range] {
        &self.ranges[..]
    }

    /// Get `from` [`Position`] of first [`Range`].
    pub fn min_position(&self) -> Position {
        self.ranges.first().unwrap().get_from()
    }

    /// Get `to` [`Position`] of last [`Range`].
    pub fn max_position(&self) -> Position {
        self.ranges.last().unwrap().get_to()
    }

    /// Check if last [`Range`] ends before `position`.
    pub fn ends_before(&self, position: &Position) -> bool {
        self.max_position() < *position
    }

    /// Check if any [`Range`] [`contains`](Range::contains) [`Position`].
    pub fn covers(&self, position: &Position) -> bool {
        let cb = |range: &Range| {
            if range.contains(position) {
                return Ordering::Equal;
            }

            if *position < range.get_from() {
                return Ordering::Greater;
            }

            if *position > range.get_to() {
                return Ordering::Less;
            }

            panic!();
        };

        match self.ranges.binary_search_by(cb) {
            Ok(_) => true,
            Err(_) => false,
        }
    }
}

impl Borrow<VirtualRegister> for Lifetime {
    fn borrow(&self) -> &VirtualRegister {
        &self.virt_reg
    }
}

impl AsRef<VirtualRegister> for Lifetime {
    fn as_ref(&self) -> &VirtualRegister {
        &self.virt_reg
    }
}

impl AsRef<[Range]> for Lifetime {
    fn as_ref(&self) -> &[Range] {
        &self.ranges[..]
    }
}

/// Pass to gather lifetime information for each function known to bitcode module.
#[derive(Debug)]
pub struct LifetimePass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> LifetimePass<Alloc, Asm> {
    /// Create a new Lifetime pass.
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for LifetimePass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Lifetime]
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::PreSimplification,
            PassIdentifier::CFG,
            PassIdentifier::Loops,
        ]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut Compiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        // Find function associated with target
        let function_index = match &target {
            PassTarget::Lowered(function_index) => *function_index,
            _ => panic!(
                "Unexpected target \"{}\" for {} pass",
                target,
                PassIdentifier::Lifetime
            ),
        };
        let function = jit.lowered_functions.get(&function_index).unwrap();

        // Early Out: do not perform any analysis on external functions
        if function.is_external() {
            return Ok(target);
        }

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::Lifetime,
            function.identifier()
        );

        let cfg = jit.cfgs.get(&function.get_idx()).unwrap();
        let loops = jit.loops.get(&function.get_idx()).unwrap();

        // Calculate lifetimes
        let mut working_list = VecDeque::from_iter(
            function
                .basic_blocks()
                .rev()
                .map(|basic_block| basic_block.get_id()),
        );
        let mut live_in: BTreeMap<BasicBlockID, BTreeSet<VirtualRegister>> = BTreeMap::new();
        let mut lifetimes = Lifetimes::new();
        'working_list: while let Some(basic_block_id) = working_list.pop_front() {
            // Skip processed basic blocks
            if live_in.contains_key(&basic_block_id) {
                continue;
            }

            let mut live: BTreeSet<VirtualRegister> = BTreeSet::new();
            let basic_block = function.basic_block_by_id(basic_block_id);
            let label = basic_block.label();

            // Step 0: Check if all successors are already processed (except from loops)
            let successors_ids = cfg.successors.get(&basic_block_id);
            if let Some(successors_ids) = successors_ids {
                for successor_id in successors_ids.iter() {
                    if !live_in.contains_key(successor_id) {
                        if !loops.natural_loops.iter().any(|natural_loop| {
                            natural_loop.back_edge().from() == basic_block_id
                                && natural_loop.back_edge().to() == *successor_id
                        }) {
                            log::trace!(
                                "Step 0 for {} ({}): Re-add to working list due to unprocessed successor",
                                basic_block_id,
                                label
                            );
                            working_list.push_back(basic_block_id);
                            continue 'working_list;
                        }
                    }
                }
            }

            // Step 1:
            //
            // The initial set of virtual registers that are live at the end of block b is the
            // union of all registers live at the beginning of the successors of b.
            if let Some(successors_ids) = successors_ids {
                for successor_id in successors_ids.iter() {
                    if let Some(live_in) = live_in.get(successor_id) {
                        for virt_reg in live_in.iter() {
                            log::trace!(
                                "Step 1 for {} ({}): Add {} to live set",
                                basic_block_id,
                                label,
                                virt_reg
                            );
                            live.insert(virt_reg.clone());
                        }
                    }
                }
            }

            // Step 2:
            //
            // The Phi functions of the successors contribute to the initial live set. For each
            // phi function, the input operand corresponding to `basic block` is added to the
            // live set.
            if let Some(successors_ids) = successors_ids {
                for successor_id in successors_ids.iter() {
                    let successor = function.basic_block_by_id(*successor_id);
                    for phi in successor.phi() {
                        for (predecessor_label, operand) in phi.get_srcs() {
                            if label == predecessor_label {
                                match operand {
                                    Operand::VirtualRegister(virt_reg) => {
                                        log::trace!(
                                            "Step 2 for {} ({}): Add {} to live set ({})",
                                            basic_block_id,
                                            label,
                                            virt_reg,
                                            phi
                                        );
                                        live.insert(virt_reg.clone());
                                    }
                                    Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                                        log::trace!(
                                            "Step 2 for {} ({}): Add {} to live set ({})",
                                            basic_block_id,
                                            label,
                                            virt_reg_a,
                                            phi
                                        );
                                        log::trace!(
                                            "Step 2 for {} ({}): Add {} to live set ({})",
                                            basic_block_id,
                                            label,
                                            virt_reg_b,
                                            phi
                                        );
                                        live.insert(virt_reg_a.clone());
                                        live.insert(virt_reg_b.clone());
                                    }
                                    Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                                        virt_reg,
                                        size: _,
                                    }) => {
                                        log::trace!(
                                            "Step 2 for {} ({}): Add {} to live set ({})",
                                            basic_block_id,
                                            label,
                                            virt_reg,
                                            phi
                                        );
                                        live.insert(virt_reg.clone());
                                    }
                                    _ => { /* Nothing to do here! */ }
                                }
                            }
                        }
                    }
                }
            }

            // Step 3:
            // For each live register, an initial live range covering the entire block is
            // added. This live range might be shortened later if the definition of the
            // register is encountered.
            let mut curr_ranges = BTreeMap::new();
            for virt_reg in live.iter() {
                let from = basic_block.first_position();
                let to = basic_block.last_position();
                let range = Range::new(from, to);

                log::trace!(
                    "Step 3 for {} ({}): Add {} for {}",
                    basic_block_id,
                    label,
                    virt_reg,
                    range
                );

                curr_ranges.insert(virt_reg.clone(), range);
            }

            // Step 4:
            //
            // All operations of `basic_block` are processed in reverse order.
            for instruction in basic_block.instructions().rev() {
                let instruction_idx = instruction.get_idx();
                let position = Position::new(function_index, basic_block_id, instruction_idx);

                // Step 4.1:
                //
                // All operations of `basic_block` are processed in reverse order. A definition
                // of a virtual register (as an output operand), shortens the curent range of
                // the register’s lifetime interval.
                //
                let mut callback_definition_virt_reg = |virt_reg: &VirtualRegister| {
                    match curr_ranges.get_mut(virt_reg) {
                        Some(range) => {
                            // XXX: For the transformation from three-address code to two address
                            // code, a registger may assigned twice. Therefore, the range may be
                            // also shortened twice.
                            range.set_from(position);
                        }
                        None => {
                            let range = Range::new(position, position);
                            curr_ranges.insert(virt_reg.clone(), range);
                        }
                    };
                    live.remove(virt_reg);
                };
                let callback_definition = |operand: &Operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            log::trace!(
                                "Step 4.1 for {} ({}): Shorten current range for {} ({}: {})",
                                basic_block_id,
                                label,
                                virt_reg,
                                position,
                                instruction
                            );
                            callback_definition_virt_reg(virt_reg);
                        }

                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            log::trace!(
                                "Step 4.1 for {} ({}): Shorten current range for {} and {} ({}: {})",
                                basic_block_id,
                                label,
                                virt_reg_a,
                                virt_reg_b,
                                position,
                                instruction
                            );
                            callback_definition_virt_reg(virt_reg_b);
                            callback_definition_virt_reg(virt_reg_a);
                        }
                        _ => { /* Nothing to do here! */ }
                    }
                };
                instruction.for_each_output_operand(callback_definition);

                // Step 4.2
                //
                // All use of a virtual register (as an input operand), adds a new range to the
                // lifetime interval.
                let mut callback_usage_virt_reg = |virt_reg: &VirtualRegister| {
                    match curr_ranges.get(virt_reg) {
                        Some(range) => {
                            assert!(range.contains(&position));
                        }
                        None => {
                            let range = Range::new(basic_block.first_position(), position);
                            curr_ranges.insert(virt_reg.clone(), range);
                        }
                    }
                    live.insert(virt_reg.clone());
                };
                let callback_usage = |operand: &Operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            log::trace!(
                                "Step 4.2 for {} ({}): Add range for {} ({}: {})",
                                basic_block_id,
                                label,
                                virt_reg,
                                position,
                                instruction
                            );

                            callback_usage_virt_reg(virt_reg);
                        }
                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            log::trace!(
                                "Step 4.2 for {} ({}): Add range for {} and {} ({}: {})",
                                basic_block_id,
                                label,
                                virt_reg_a,
                                virt_reg_b,
                                position,
                                instruction
                            );

                            callback_usage_virt_reg(virt_reg_a);
                            callback_usage_virt_reg(virt_reg_b);
                        }
                        Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size: _,
                        }) => {
                            callback_usage_virt_reg(virt_reg);
                        }
                        _ => { /* Nothing to do here! */ }
                    }
                };
                instruction.for_each_input_operand(callback_usage);
                let callback_indirect_usage = |operand: &Operand| {
                    if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                        virt_reg,
                        ..
                    }) = operand
                    {
                        callback_usage_virt_reg(virt_reg);
                    }
                };
                instruction.for_each_output_operand(callback_indirect_usage);
            }

            // Step 5:
            //
            // The output operand of every Phi function is only removed from the set of live
            // registers.
            for phi in basic_block.phi() {
                match phi.get_dst() {
                    Operand::VirtualRegister(virt_reg) => {
                        log::trace!(
                            "Step 5 for {} ({}): Remove {} from live set ({})",
                            basic_block_id,
                            label,
                            virt_reg,
                            phi
                        );
                        live.remove(virt_reg);
                    }
                    Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                        log::trace!(
                            "Step 5 for {} ({}): Remove {} and {} from live set ({})",
                            basic_block_id,
                            label,
                            virt_reg_a,
                            virt_reg_b,
                            phi
                        );
                        live.remove(virt_reg_a);
                        live.remove(virt_reg_b);
                    }
                    _ => { /* Nothing to do here! */ }
                }
            }

            // Step 6:
            //
            // Add premilary results of lifetime analysis.
            for (virt_reg, range) in curr_ranges {
                lifetimes.add_range(&virt_reg, range, false);
            }

            // Step 7:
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
                if natural_loop.back_edge().to != basic_block_id {
                    continue;
                }

                for virt_reg in live.iter() {
                    for basic_block_id in natural_loop.basic_blocks() {
                        let basic_block = function.basic_block_by_id(*basic_block_id);
                        let new_range =
                            Range::new(basic_block.first_position(), basic_block.last_position());
                        log::trace!(
                            "Step 7 for {} ({}): Expand range of {}: {} (due to being part of a loop)",
                            basic_block_id,
                            label,
                            virt_reg,
                            new_range
                        );

                        lifetimes.add_range(virt_reg, new_range, true);
                    }
                }
            }

            // Step 8:
            //
            // Finally, the current set of `live` registers is saved in the `live_in` field of
            // the block.
            for virt_reg in live.iter() {
                log::trace!(
                    "Step 8 for {} ({}): add {} to set of live-in registers",
                    basic_block_id,
                    label,
                    virt_reg
                );
            }
            let previous = live_in.insert(basic_block_id, live);
            assert!(previous.is_none());
        }

        if cfg!(debug_assertions) {
            for lifetime in lifetimes.iter() {
                let virt_reg = lifetime.get_virtual_register();
                for range in lifetime.ranges() {
                    log::trace!("{}: {}", virt_reg, range);
                }
            }
        }

        jit.lifetimes.insert(function.get_idx(), lifetimes);

        Ok(target)
    }
}
