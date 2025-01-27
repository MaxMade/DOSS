//! Perform register allocation and SSA deconstruct using Linear Scan Algorithm.
//!
//! For more information, see:
//! - Wimmer et al. "Optimized Interval Splitting in a Linear Scan Register Allocator"
//! - Wimmer et al. "Linear Scan Register Allocation on SSA Form"
//! - Traub et al. "Quality and Speed in Linear-scan Register Allocation"
//! - [stackoverflow - How to eliminate phi instructions in transformed SSA?](https://stackoverflow.com/questions/75703913/how-to-eliminate-phi-instructions-in-transformed-ssa)

use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt::Display;
use core::marker::PhantomData;

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::collections::vec_deque::VecDeque;
use alloc::vec;
use alloc::vec::Vec;

use crate::arch::arch;
use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::compiler::compiler::Compiler;
use crate::compiler::symbol::SymbolID;
use crate::lowered::basic_block::BasicBlockID;
use crate::lowered::function::Function;
use crate::lowered::instruction::Instruction;
use crate::lowered::instruction::InstructionIndex;
use crate::lowered::instruction::LoweredInstruction as _;
use crate::lowered::lea::Lea;
use crate::lowered::mov::Mov;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegister;
use crate::lowered::operand::PhysicalRegisterIndirect;
use crate::lowered::operand::VirtualRegister;
use crate::lowered::operand::VirtualRegisterIndirect;
use crate::lowered::pop::Pop;
use crate::lowered::position::Position;
use crate::lowered::push::Push;
use crate::passes::analysis::cfg::CFG;
use crate::passes::analysis::def_use::DefinitionUses;
use crate::passes::analysis::lifetime::Lifetime;
use crate::passes::analysis::lifetime::Lifetimes;
use crate::passes::analysis::lifetime::Range;
use crate::passes::analysis::loops::Loops;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::patching::Insertion;
use crate::passes::patching::Patching;
use crate::passes::patching::Update;
use crate::passes::spill_slots::SpillSlots;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum AllocationState {
    /// [`PhysicalRegister`] is preferred and shall be used.
    Preferred,
    /// [`PhysicalRegister`] is unused and may be prefered.
    Unused,
    /// [`PhysicalRegister`] is currently in use and should not be used.
    Used,
}

impl Display for AllocationState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AllocationState::Preferred => write!(f, "Prefered"),
            AllocationState::Unused => write!(f, "Unused"),
            AllocationState::Used => write!(f, "Used"),
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
struct IntervalID(usize);

impl Display for IntervalID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "IntervalID({})", self.0)
    }
}

#[derive(Debug)]
struct Interval {
    id: IntervalID,
    virt_reg: VirtualRegister,
    range: Range,
    invalid: bool,
    move_to_mem: bool,
    move_from_mem: bool,
    phys_reg: Option<PhysicalRegister>,
    hint: Option<PhysicalRegister>,
}

impl Interval {
    /// Create a new [`Interval`].
    pub fn new(virt_reg: VirtualRegister, range: Range) -> Self {
        static COUNTER: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

        Self {
            id: IntervalID(COUNTER.fetch_add(1, core::sync::atomic::Ordering::Relaxed)),
            virt_reg,
            range,
            invalid: false,
            move_to_mem: false,
            move_from_mem: false,
            phys_reg: None,
            hint: None,
        }
    }

    /// Get associated [`VirtualRegister`].
    pub fn get_virtual_register(&self) -> &VirtualRegister {
        &self.virt_reg
    }

    /// Check if [`Interval`] contains [`Position`].
    pub fn contains(&self, position: &Position) -> bool {
        self.range.contains(position)
    }

    /// Check if [`Interval`] overlaps with `other`.
    pub fn overlaps(&self, other: &Interval) -> bool {
        self.range.overlaps(&other.range)
    }

    /// Split [`Interval`] before [`Position`].
    pub fn split_before(&mut self, position: &Position) -> Interval {
        let original_from = self.range.get_from();
        let original_to = self.range.get_to();

        // Sanity check: Unable to split at beginning of basic block
        if original_from == *position {
            panic!("Unable to split at beginning of interval!");
        }

        // Sanity check: Unable to split non-matching range
        if !self.range.contains(position) {
            panic!("Unable to split non-covering interval");
        }

        // Sanity check: Unable to split minimal range
        if original_from == original_to {
            panic!("Unable to split minimal interval");
        }

        let mut other = Interval::new(self.virt_reg.clone(), Range::new(*position, original_to));
        other.hint = self.hint.clone();
        other.move_to_mem = self.move_to_mem;

        // Update self
        self.range.set_to(*position - 1usize);
        self.move_to_mem = false;

        other
    }

    /// Check if two [`Range`]s are adjecent.
    pub fn adjecent(&self, other: &Interval, function: &Function, cfg: &CFG) -> bool {
        let range_a = &self.range;
        let function_a = range_a.get_from().function();
        assert!(function_a == range_a.get_to().function());
        let basic_block_id_a = range_a.get_from().basic_block();
        assert!(basic_block_id_a == range_a.get_to().basic_block());
        let instruction_idx_from_a = range_a.get_from().instruction();
        let instruction_idx_to_a = range_a.get_to().instruction();
        assert!(instruction_idx_from_a <= instruction_idx_to_a);

        let range_b = &other.range;
        let function_b = range_b.get_from().function();
        assert!(function_b == range_b.get_to().function());
        let basic_block_id_b = range_b.get_from().basic_block();
        assert!(basic_block_id_b == range_b.get_to().basic_block());
        let instruction_idx_from_b = range_b.get_from().instruction();
        let instruction_idx_to_b = range_b.get_to().instruction();
        assert!(instruction_idx_from_b <= instruction_idx_to_b);

        // Sanity checks
        assert!(function_a == function_b);

        // Case 1: Same basic block
        if basic_block_id_a == basic_block_id_b {
            //  +---+            +---+
            //  | A |            | A |
            //  +---+---+ or +---+---+
            //      | B |    | B |
            //      +---+    +---+
            let min_to = InstructionIndex::min(instruction_idx_to_a, instruction_idx_to_b);
            let max_from = InstructionIndex::max(instruction_idx_from_a, instruction_idx_from_b);
            if min_to == max_from {
                return true;
            }

            return false;
        }

        // Case 2: Different basic blocks
        let basic_block_a = function.basic_block_by_id(basic_block_id_a);
        let basic_block_b = function.basic_block_by_id(basic_block_id_b);

        // Case 2.1: a is predecessor of b
        if range_a.get_to() == basic_block_a.last_position()
            && range_b.get_from() == basic_block_b.first_position()
        {
            if let Some(predecessors) = cfg.predecessors.get(&basic_block_id_b) {
                return predecessors.contains(&basic_block_id_a);
            }
            return false;
        }

        // Case 2.2: b is predecessor of a
        if range_b.get_to() == basic_block_b.last_position()
            && range_a.get_from() == basic_block_a.first_position()
        {
            if let Some(predecessors) = cfg.predecessors.get(&basic_block_id_a) {
                return predecessors.contains(&basic_block_id_b);
            }
            return false;
        }

        return false;
    }

    fn mark_invalid(&mut self, invalid: bool) {
        self.invalid = invalid;
    }

    fn is_invalid(&self) -> bool {
        self.invalid
    }
}

impl Display for Interval {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}: ", self.virt_reg)?;

        write!(f, "{}", self.range)?;

        match (&self.move_from_mem, &self.move_to_mem) {
            (false, false) => { /* Nothing to do  here! */ }
            (true, false) => write!(f, "[loaded,-]")?,
            (false, true) => write!(f, "[-,stored]")?,
            (true, true) => write!(f, "[loaded,stored]")?,
        }

        match &self.phys_reg {
            Some(location) => write!(f, "@{}", location)?,
            None => write!(f, "@-")?,
        };

        if let Some(hint) = &self.hint {
            write!(f, "(?{})", hint)?;
        };

        Ok(())
    }
}

impl Eq for Interval {}

impl PartialEq for Interval {
    fn eq(&self, other: &Self) -> bool {
        self.id.eq(&other.id)
    }
}

impl Ord for Interval {
    fn cmp(&self, other: &Self) -> Ordering {
        self.id.cmp(&other.id)
    }
}

impl PartialOrd for Interval {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.id.partial_cmp(&other.id)
    }
}

impl Borrow<IntervalID> for Interval {
    fn borrow(&self) -> &IntervalID {
        &self.id
    }
}

#[derive(Debug)]
struct Intervals {
    intervals: BTreeMap<BasicBlockID, Vec<Interval>>,
}

impl Intervals {
    pub const fn new() -> Self {
        Self {
            intervals: BTreeMap::new(),
        }
    }
    /// Convert [`Iterator`] over [`Lifetime`]s to [`Interval`]s.
    pub fn convert<'a, Iter: Iterator<Item = &'a Lifetime>>(&mut self, lifetimes: Iter) {
        for lifetime in lifetimes {
            let virt_reg = lifetime.get_virtual_register();
            for range in lifetime.ranges() {
                let interval = Interval::new(virt_reg.clone(), range.clone());
                self.push(interval);
            }
        }
    }

    /// Push [`Interval`].
    fn push(&mut self, interval: Interval) {
        let basic_block_id = interval.range.get_from().basic_block();

        if cfg!(debug_assertions) {
            let from = interval.range.get_from();
            let to = interval.range.get_to();
            assert!(from.function() == to.function());
            assert!(from.basic_block() == to.basic_block());
        }

        match self.intervals.get_mut(&basic_block_id) {
            Some(intervals) => {
                for other in intervals.iter() {
                    if interval.virt_reg == other.virt_reg {
                        assert!(!interval.range.overlaps(&other.range));
                    }
                }

                let index = match intervals.binary_search_by(|other| other.cmp(&interval)) {
                    Ok(_) => panic!("No two intervals with an identical ID should exist"),
                    Err(index) => index,
                };

                intervals.insert(index, interval);
            }
            None => {
                let tmp = vec![interval];
                self.intervals.insert(basic_block_id, tmp);
            }
        }
    }

    /// Get [`Interval`] with the given [`VirtualRegister`] for the specified [`Position`].
    fn get_by_use(&self, virt_reg: &VirtualRegister, position: &Position) -> Option<&Interval> {
        let intervals = self.intervals.get(&position.basic_block())?;
        intervals
            .iter()
            .find(|interval| interval.virt_reg == *virt_reg && interval.contains(position))
    }

    /// Get [`Interval`] with the given [`VirtualRegister`] for the specified [`Position`].
    fn get_by_use_mut(
        &mut self,
        virt_reg: &VirtualRegister,
        position: &Position,
    ) -> Option<&mut Interval> {
        let intervals = self.intervals.get_mut(&position.basic_block())?;
        intervals
            .iter_mut()
            .find(|interval| interval.virt_reg == *virt_reg && interval.contains(position))
    }

    /// Get [`Interval`] with the given [`IntervalID`] for the specified [`BasicBlockID`].
    fn get_by_id_mut(
        &mut self,
        basic_block_id: &BasicBlockID,
        interval_id: &IntervalID,
    ) -> Option<&mut Interval> {
        let intervals = self.intervals.get_mut(basic_block_id)?;
        let index = match intervals.binary_search_by(|interval| interval.id.cmp(&interval_id)) {
            Ok(index) => index,
            Err(_) => return None,
        };
        Some(&mut intervals[index])
    }

    /// Get an [`Iterator`] over all [`Intervals`]s for the given [`BasicBlockID`] sorted by their
    /// [`IntervalID`].
    fn intervals(&self, basic_block_id: &BasicBlockID) -> core::slice::Iter<'_, Interval> {
        match self.intervals.get(basic_block_id) {
            Some(intervals) => intervals.iter(),
            None => [].iter(),
        }
    }

    /// Get an [`Iterator`] over all [`Intervals`]s for the given [`BasicBlockID`] sorted by their
    /// [`IntervalID`].
    fn intervals_mut(
        &mut self,
        basic_block_id: &BasicBlockID,
    ) -> core::slice::IterMut<'_, Interval> {
        match self.intervals.get_mut(basic_block_id) {
            Some(intervals) => intervals.iter_mut(),
            None => [].iter_mut(),
        }
    }

    fn for_each_interval_mut<F>(&mut self, callback: F)
    where
        F: FnMut(&mut Interval),
    {
        let mut callback = callback;
        for (_, intervals) in self.intervals.iter_mut() {
            for interval in intervals.iter_mut() {
                callback(interval);
            }
        }
    }

    /// Get an [`Iterator`] over all [`Intervals`]s for the given [`BasicBlockID`] sorted by their
    /// [`IntervalID`].
    fn into_iter(&mut self, basic_block_id: &BasicBlockID) -> alloc::vec::IntoIter<Interval> {
        match self.intervals.get_mut(basic_block_id) {
            Some(intervals) => {
                let mut tmp = Vec::new();
                core::mem::swap(intervals, &mut tmp);
                tmp.into_iter()
            }
            None => Vec::new().into_iter(),
        }
    }

    fn extend<Iter: Iterator<Item = Interval>>(&mut self, intervals: Iter) {
        for interval in intervals {
            self.push(interval);
        }
    }
}

struct State {
    spill_slots: SpillSlots,
    active: VecDeque<Interval>,
    handled: VecDeque<Interval>,
    unhandled: VecDeque<Interval>,
    intervals: Intervals,
    patching: Patching,
}

impl State {
    fn new() -> Self {
        Self {
            spill_slots: SpillSlots::new(),
            patching: Patching::new(),
            active: VecDeque::new(),
            handled: VecDeque::new(),
            unhandled: VecDeque::new(),
            intervals: Intervals::new(),
        }
    }
}

/// Perform register allocation and SSA deconstruct using Linear Scan Algorithm.
#[derive(Debug)]
pub struct LinearScanPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> LinearScanPass<Alloc, Asm> {
    /// Create a new instance of the linear scan pass.
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }

    fn linear_scan(
        state: &mut State,
        function: &mut Function,
        cfg: &CFG,
        loops: &Loops,
        def_uses: &DefinitionUses,
        lifetimes: &Lifetimes,
    ) {
        let symbol = function.get_symbol();

        //
        // Step 0: Convert lifetimes to intervals
        //
        log::trace!(
            "Step 0 for \"{}\": Convert lifetimes to intervals",
            function.identifier()
        );
        state.intervals.convert(lifetimes.iter());

        //
        // Step 1: Assign parameter registers
        //
        log::trace!(
            "Step 1 for \"{}\": Assign physical parameter register as hint",
            function.identifier(),
        );
        for (parameter, phys_reg) in function
            .virt_parameter_iter()
            .zip(arch::LIR_PARAM_REGS.iter())
        {
            if let Some(virt_reg) = parameter {
                for interval in state.intervals.intervals_mut(&BasicBlockID::ENTRY) {
                    if interval.virt_reg == *virt_reg {
                        interval.hint = Some(phys_reg.resize(arch::WORD_SIZE));
                        log::trace!(
                            "Step 1 for \"{}\": Assigned physical parameter register as hint to {}",
                            function.identifier(),
                            interval
                        );
                    }
                }
            }
        }

        //
        // Step 2: Process architecture-specific register hints
        //
        log::trace!(
            "Step 2 for \"{}\": Assign architecture-specific register hints",
            function.identifier()
        );
        for basic_block in function.basic_blocks() {
            let basic_block_id = basic_block.get_id();

            for instruction in basic_block.instructions() {
                let instruction_idx = instruction.get_idx();

                let mut cb_process_register_hint =
                    |virt_reg: &VirtualRegister, phys_reg: &PhysicalRegister| {
                        // Get current position
                        let position = Position::new(symbol.id(), basic_block_id, instruction_idx);
                        let phys_reg = phys_reg.resize(arch::WORD_SIZE);

                        let mut splitted_intervals = Vec::new();
                        for interval in state.intervals.intervals_mut(&basic_block_id) {
                            // Ignore all non-relevant intervals
                            if !interval.contains(&position) {
                                continue;
                            }
                            if interval.virt_reg != *virt_reg {
                                continue;
                            }

                            // No register hint was register yet.
                            if interval.hint.is_none() {
                                interval.hint = Some(phys_reg);

                                log::trace!(
                                    "Step 2 for \"{}\": Assigned physical register as hint to {} (due to {})",
                                    function.identifier(),
                                    interval,
                                    instruction
                                );

                            // Split interval and add another hint
                            } else {
                                let mut other = interval.split_before(&position);
                                other.hint = Some(phys_reg);

                                log::trace!(
                                "Step 2 for \"{}\": Splitted interval at {} and assigned physical register as hint to {} (used by {})",
                                function.identifier(),
                                position,
                                other,
                                instruction
                            );

                                splitted_intervals.push(other);
                            }
                        }
                        state.intervals.extend(splitted_intervals.into_iter());
                    };
                arch::register_hints(instruction, &mut cb_process_register_hint);
            }
        }

        //
        // Step 3: Allocate registers
        //
        log::trace!(
            "Step 3 for \"{}\": Allocate registers",
            function.identifier()
        );
        let mut working_queue = VecDeque::from_iter(
            function
                .basic_blocks()
                .map(|basic_block| basic_block.get_id()),
        );
        let mut live_out: BTreeMap<BasicBlockID, BTreeSet<(VirtualRegister, PhysicalRegister)>> =
            BTreeMap::new();
        'working_list: while let Some(basic_block_id) = working_queue.pop_front() {
            // Skip processed basic blocks
            if live_out.contains_key(&basic_block_id) {
                continue;
            }

            let basic_block = function.basic_block_by_id(basic_block_id);
            let label = *basic_block.label();
            let basic_block_range =
                Range::new(basic_block.first_position(), basic_block.last_position());

            // Step 3.0: All predecessor must be processed
            log::trace!(
                "Step 3.0 for {} ({}) of \"{}\": Check if state of predecessors",
                basic_block_id,
                label,
                function.identifier()
            );
            for predecessor_id in cfg.get_predecessors(basic_block_id) {
                if !live_out.contains_key(predecessor_id) {
                    if !loops.natural_loops.iter().any(|natural_loop| {
                        natural_loop.back_edge().from() == *predecessor_id
                            && natural_loop.back_edge().to() == basic_block_id
                    }) {
                        log::trace!(
                            "Step 3.0 for {} ({}) of \"{}\": Re-added to working list due to unprocessed predecessor ({})",
                            basic_block_id,
                            label,
                            function.identifier(),
                            predecessor_id
                        );
                        working_queue.push_back(basic_block_id);
                        continue 'working_list;
                    }
                }
            }

            // Step 3.1: Calculate live-in set
            log::trace!(
                "Step 3.1 for {} ({}) of \"{}\": Calculate live-in set",
                basic_block_id,
                label,
                function.identifier()
            );
            let mut live_in: BTreeMap<VirtualRegister, BTreeSet<PhysicalRegister>> =
                BTreeMap::new();
            for predecessor_id in cfg.get_predecessors(basic_block_id) {
                if let Some(live_out) = live_out.get(predecessor_id) {
                    for (virt_reg, phys_reg) in live_out.iter() {
                        log::trace!(
                            "Step 3.1 for {} ({}) of \"{}\": Added {}@{} to live-in set",
                            basic_block_id,
                            label,
                            function.identifier(),
                            virt_reg,
                            phys_reg,
                        );
                        match live_in.get_mut(virt_reg) {
                            Some(live_in) => {
                                live_in.insert(*phys_reg);
                            }
                            None => {
                                let mut tmp = BTreeSet::new();
                                tmp.insert(*phys_reg);
                                let previous = live_in.insert(virt_reg.clone(), tmp);
                                assert!(previous.is_none());
                            }
                        }
                    }
                }
            }

            // Step 3.2: Process intervals
            assert!(state.active.is_empty());
            assert!(state.handled.is_empty());
            assert!(state.unhandled.is_empty());
            state
                .unhandled
                .extend(state.intervals.into_iter(&basic_block_id));
            state
                .unhandled
                .make_contiguous()
                .sort_by(|a: &Interval, b: &Interval| a.range.get_from().cmp(&b.range.get_from()));
            log::trace!(
                "Step 3.2 for {} ({}) of \"{}\": Process intervals",
                basic_block_id,
                label,
                function.identifier()
            );
            while let Some(mut current) = state.unhandled.pop_front() {
                // Step 3.2.0: Prepare initial register state
                log::trace!(
                    "Step 3.2.0 for {} ({}) of \"{}\": Prepare initial register state for {}",
                    basic_block_id,
                    label,
                    function.identifier(),
                    current
                );
                let mut register_state = BTreeMap::new();
                register_state.extend(
                    arch::LIR_CALLER_SAVED_REGS
                        .iter()
                        .map(|phys_reg| (*phys_reg, AllocationState::Unused)),
                );
                register_state.extend(
                    arch::LIR_CALLEE_SAVED_REGS
                        .iter()
                        .map(|phys_reg| (*phys_reg, AllocationState::Unused)),
                );

                // Step 3.2.1: Remove all stale entries from active set
                log::trace!(
                    "Step 3.2.1 for {} ({}) of \"{}\": Remove stale entries from active set",
                    basic_block_id,
                    label,
                    function.identifier()
                );
                let mut updated_active = Vec::new();
                while let Some(active) = state.active.pop_front() {
                    if !current.overlaps(&active) {
                        log::trace!(
                            "Step 3.2.1 for {} ({}) of \"{}\": Removed statle entry {} from active set",
                            basic_block_id,
                            label,
                            function.identifier(),
                            active
                        );
                        state.handled.push_back(active);
                    } else {
                        updated_active.push(active);
                    }
                }
                state.active.extend(updated_active.into_iter());

                // Step 3.2.2: Update register state
                log::trace!(
                    "Step 3.2.2 for {} ({}) of \"{}\": Update register state",
                    basic_block_id,
                    label,
                    function.identifier()
                );
                let mut cb_update_state_adjecent =
                    |virt_reg: &VirtualRegister, phys_reg: &PhysicalRegister| {
                        let phys_reg = phys_reg.resize(arch::WORD_SIZE);

                        let state = register_state.get_mut(&phys_reg);
                        match state {
                            Some(AllocationState::Preferred)
                                if virt_reg == current.get_virtual_register() =>
                            {
                                // Good Case: Nothing to do here :-)
                            }
                            Some(AllocationState::Unused)
                                if virt_reg == current.get_virtual_register() =>
                            {
                                log::trace!(
                                "Step 3.2.2 for {} ({}) of \"{}\": Updated state of {}: {} -> {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                AllocationState::Unused,
                                AllocationState::Preferred,
                            );
                                register_state.insert(phys_reg, AllocationState::Preferred);
                            }
                            Some(AllocationState::Used)
                                if virt_reg == current.get_virtual_register() =>
                            {
                                // Bad Case: Nothing to do here :-(
                            }
                            None if virt_reg == current.get_virtual_register() => {
                                log::trace!(
                                "Step 3.2.2 for {} ({}) of \"{}\": Updated state of {}: None -> {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                AllocationState::Preferred,
                            );
                                register_state.insert(phys_reg, AllocationState::Preferred);
                            }

                            Some(AllocationState::Preferred) => {
                                log::trace!(
                                "Step 3.2.2 for {} ({}) of \"{}\": Updated state of {}: {} -> {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                AllocationState::Preferred,
                                AllocationState::Used,
                            );
                                register_state.insert(phys_reg, AllocationState::Used);
                            }
                            Some(AllocationState::Unused) => {
                                log::trace!(
                                "Step 3.2.2 for {} ({}) of \"{}\": Updated state of {}: {} -> {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                AllocationState::Unused,
                                AllocationState::Used,
                            );
                                register_state.insert(phys_reg, AllocationState::Used);
                            }
                            Some(AllocationState::Used) => {
                                // Bad Case: Nothing to do here :-(
                            }
                            None => {
                                log::trace!(
                                "Step 3.2.2 for {} ({}) of \"{}\": Updated state of {}: None -> {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                AllocationState::Used,
                            );
                                register_state.insert(phys_reg, AllocationState::Used);
                            }
                        };
                    };
                if current.range.get_from() == basic_block_range.get_from() {
                    for (virt_reg, phys_regs) in live_in.iter() {
                        for phys_reg in phys_regs {
                            cb_update_state_adjecent(virt_reg, phys_reg);
                        }
                    }
                }
                for interval in state.handled.iter() {
                    if current.adjecent(interval, function, cfg) {
                        let virt_reg = &interval.virt_reg;
                        let phys_reg = &interval.phys_reg.as_ref().unwrap();
                        cb_update_state_adjecent(virt_reg, phys_reg);
                    }
                }
                for active in state.active.iter() {
                    assert!(current.overlaps(active));
                    let phys_reg = active.phys_reg.as_ref().unwrap();
                    let phys_reg = phys_reg.resize(arch::WORD_SIZE);
                    let state = register_state.get(&phys_reg);
                    match state {
                        Some(AllocationState::Preferred) => {
                            log::trace!(
                                "Step 3.2.2 for {} ({}) of \"{}\": Updated state of {}: {} -> {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                AllocationState::Preferred,
                                AllocationState::Used,
                            );
                            register_state.insert(phys_reg, AllocationState::Used);
                        }
                        Some(AllocationState::Unused) => {
                            log::trace!(
                                "Step 3.2.2 for {} ({}) of \"{}\": Updated state of {}: {} -> {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                AllocationState::Unused,
                                AllocationState::Used,
                            );
                            register_state.insert(phys_reg, AllocationState::Used);
                        }
                        Some(AllocationState::Used) => {
                            // Bad Case: Nothing to do here :-(
                        }
                        None => {
                            log::trace!(
                                "Step 3.2.2 for {} ({}) of \"{}\": Updated state of {}: None -> {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                AllocationState::Used,
                            );
                            register_state.insert(phys_reg, AllocationState::Used);
                        }
                    }
                }

                let mut register_state = Vec::from_iter(register_state.into_iter());
                register_state.sort_by(|(_, state_a), (_, state_b)| state_a.cmp(&state_b));
                for (phys_reg, state) in register_state.iter() {
                    log::trace!(
                        "Step 3.2.2 for {} ({}) of \"{}\": Final state of {}: {}",
                        basic_block_id,
                        label,
                        function.identifier(),
                        phys_reg,
                        state,
                    );
                }

                // Step 3.2.3: Perform actual register allocation
                log::trace!(
                    "Step 3.2.3 for {} ({}) of \"{}\": Perform actual register allocation for {}",
                    basic_block_id,
                    label,
                    function.identifier(),
                    current.get_virtual_register()
                );
                if let Some(hint) = current.hint.clone() {
                    let (_, reg_state) = register_state
                        .iter()
                        .find(|(phys_reg, _)| hint == *phys_reg)
                        .unwrap();
                    match reg_state {
                        AllocationState::Preferred | AllocationState::Unused => {
                            log::trace!(
                                "Step 3.2.3 for {} ({}) of \"{}\": Allocated for {} for Hinted (and {}) {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                hint,
                                reg_state,
                                current.get_virtual_register()
                            );
                            current.phys_reg = Some(hint);
                        }
                        AllocationState::Used => {
                            Self::split_interval(
                                state,
                                &mut current,
                                hint,
                                function,
                                cfg,
                                def_uses,
                            );

                            log::trace!(
                                "Step 3.2.3 for {} ({}) of \"{}\": Allocated for {} for Hinted (and {}) {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                hint,
                                reg_state,
                                current.get_virtual_register()
                            );
                            current.phys_reg = Some(hint);
                        }
                    };
                } else {
                    let (phys_reg, reg_state) = register_state[0];
                    match reg_state {
                        AllocationState::Unused => {
                            log::trace!(
                                "Step 3.2.3 for {} ({}) of \"{}\": Allocated for {} for {} {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                reg_state,
                                current.get_virtual_register()
                            );
                            current.phys_reg = Some(phys_reg);
                        }
                        AllocationState::Preferred => {
                            log::trace!(
                                "Step 3.2.3 for {} ({}) of \"{}\": Allocated for {} for {} {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                reg_state,
                                current.get_virtual_register()
                            );
                            current.phys_reg = Some(phys_reg);
                        }
                        AllocationState::Used => {
                            let phys_reg =
                                Self::select_spill_target(state, &current, phys_reg, def_uses);
                            Self::split_interval(
                                state,
                                &mut current,
                                phys_reg,
                                function,
                                cfg,
                                def_uses,
                            );

                            log::trace!(
                                "Step 3.2.3 for {} ({}) of \"{}\": Allocated for {} for Hinted (and {}) {}",
                                basic_block_id,
                                label,
                                function.identifier(),
                                phys_reg,
                                reg_state,
                                current.get_virtual_register()
                            );
                            current.phys_reg = Some(phys_reg);
                        }
                    }
                }

                // Add current to active set
                state.active.push_back(current);
            }

            // Add to live-out set
            live_out.insert(basic_block_id, BTreeSet::new());
            for interval in state.handled.iter().chain(state.active.iter()) {
                if interval.range.get_to() != basic_block_range.get_to() {
                    continue;
                }

                let virt_reg = interval.virt_reg.clone();
                let phys_reg = interval.phys_reg.unwrap();
                let phys_reg = phys_reg.resize(arch::WORD_SIZE);
                let live_out = live_out.get_mut(&basic_block_id).unwrap();
                live_out.insert((virt_reg, phys_reg));
            }

            // Re-add intervals
            while let Some(interval) = state.active.pop_back() {
                state.intervals.push(interval);
            }
            while let Some(interval) = state.handled.pop_back() {
                state.intervals.push(interval);
            }
        }

        for intervals in state.intervals.intervals.values() {
            for interval in intervals {
                log::trace!("Result of linear scan: {}", interval);
            }
        }
    }

    fn assign_phys_reg(state: &State, function: &mut Function) {
        let entry = function.basic_block_by_id(BasicBlockID::ENTRY);
        let position = entry.first_position();
        let mut phys_param_regs = BTreeMap::new();
        for (i, virt_reg) in function.virt_parameter_iter().enumerate() {
            if let Some(virt_reg) = virt_reg {
                if let Some(interval) = state.intervals.get_by_use(virt_reg, &position) {
                    let phys_reg = interval.phys_reg.unwrap();
                    phys_param_regs.insert(i, phys_reg);
                }
            }
        }
        for (i, phys_reg) in phys_param_regs.into_iter() {
            function.mark_as_phys_parameter_register(phys_reg, i);
        }

        let symbol = function.get_symbol().clone();
        for basic_block in function.basic_blocks_mut() {
            let basic_block_id = basic_block.get_id();

            for instruction in basic_block.instructions_mut() {
                let instruction_idx = instruction.get_idx();
                let position = Position::new(symbol.id(), basic_block_id, instruction_idx);

                let cb = |operand: &mut Operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            let interval = state.intervals.get_by_use(virt_reg, &position).unwrap();
                            let phys_reg = interval.phys_reg.unwrap().resize(virt_reg.size());
                            *operand = Operand::PhysicalRegister(phys_reg);
                        }
                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            let interval =
                                state.intervals.get_by_use(virt_reg_a, &position).unwrap();
                            let phys_reg_a = interval.phys_reg.unwrap().resize(virt_reg_a.size());

                            let interval =
                                state.intervals.get_by_use(virt_reg_b, &position).unwrap();
                            let phys_reg_b = interval.phys_reg.unwrap().resize(virt_reg_b.size());

                            *operand = Operand::PhysicalRegisterPair(phys_reg_a, phys_reg_b);
                        }
                        Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size,
                        }) => {
                            let interval = state.intervals.get_by_use(virt_reg, &position).unwrap();
                            let phys_reg = interval.phys_reg.unwrap().resize(virt_reg.size());
                            let size = *size;
                            *operand =
                                Operand::PhysicalRegisterIndirect(PhysicalRegisterIndirect {
                                    phys_reg,
                                    size,
                                });
                        }

                        _ => { /* Nothing to do here! */ }
                    }
                };

                instruction.for_each_input_operand_mut(cb);
                instruction.for_each_output_operand_mut(cb);
            }
        }
    }

    fn resolve_ssa(state: &mut State, function: &mut Function, cfg: &CFG) {
        // Allocate local variables to temporarily store result of PHI function
        let mut dst_virt_regs = Vec::new();
        for basic_block in function.basic_blocks() {
            for phi in basic_block.phi() {
                match phi.get_dst() {
                    Operand::VirtualRegister(virt_reg) => {
                        dst_virt_regs.push(virt_reg.clone());
                    }
                    Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                        dst_virt_regs.push(virt_reg_a.clone());
                        dst_virt_regs.push(virt_reg_b.clone());
                    }
                    _ => panic!(),
                }
            }
        }
        for virt_reg in dst_virt_regs.into_iter() {
            state.spill_slots.get_or_create_virt(function, &virt_reg);
        }

        // Insert MOVs
        for successor in function.basic_blocks() {
            let successor_position = successor.first_position();

            for phi in successor.phi() {
                match phi.get_dst() {
                    Operand::VirtualRegister(virt_reg) => {
                        let tmp = Operand::LocalVariable(
                            state.spill_slots.get_virt(function, virt_reg).unwrap(),
                        );
                        let interval = state
                            .intervals
                            .get_by_use_mut(virt_reg, &successor_position)
                            .unwrap();
                        let dst = Operand::PhysicalRegister(interval.phys_reg.unwrap());

                        // Insert MOV into successor
                        let instruction = Instruction::Mov(Mov::new(tmp.clone(), dst));
                        let insertion = Insertion::new(successor_position + 1usize, instruction);
                        state.patching.add_update(Update::Insertion(insertion));

                        // Insert MOVs into predecessors
                        'next_src_pair: for (label, src) in phi.get_srcs() {
                            let predecessor = function.basic_block_by_label(label);
                            let predecessor_position = predecessor.last_position();
                            let operand = match src {
                                Operand::Immediate(_) => Some(src.clone()),
                                Operand::LocalVariable(_) => Some(src.clone()),
                                Operand::VirtualRegister(virt_reg) => state
                                    .intervals
                                    .get_by_use(virt_reg, &predecessor_position)
                                    .map(|interval| {
                                        Operand::PhysicalRegister(interval.phys_reg.unwrap())
                                    }),
                                Operand::VirtualRegisterPair(..) => todo!(),
                                Operand::Symbol(_) => {
                                    // XXX: Handle global variables, such as
                                    //   %313 = phi ptr [ @.str.5, %310 ], [ @.str.6, %311 ]
                                    // correctly.
                                    let push = Instruction::Push(Push::new(
                                        Operand::PhysicalRegister(PhysicalRegister::RAX),
                                    ));
                                    let insertion = Insertion::new(predecessor_position, push);
                                    state.patching.add_update(Update::Insertion(insertion));

                                    let instruction = Instruction::Lea(Lea::new(
                                        src.clone(),
                                        Operand::PhysicalRegister(PhysicalRegister::RAX),
                                        None,
                                        None,
                                        None,
                                    ));
                                    let insertion =
                                        Insertion::new(predecessor_position, instruction);
                                    state.patching.add_update(Update::Insertion(insertion));

                                    let instruction = Instruction::Mov(Mov::new(
                                        Operand::PhysicalRegister(PhysicalRegister::RAX),
                                        tmp.clone(),
                                    ));
                                    let insertion =
                                        Insertion::new(predecessor_position, instruction);
                                    state.patching.add_update(Update::Insertion(insertion));

                                    let pop = Instruction::Pop(Pop::new(
                                        Operand::PhysicalRegister(PhysicalRegister::RAX),
                                    ));
                                    let insertion = Insertion::new(predecessor_position, pop);
                                    state.patching.add_update(Update::Insertion(insertion));

                                    continue 'next_src_pair;
                                }
                                _ => panic!(),
                            };

                            // Fast-path: Interval (or immediate) of predecessor existed
                            if let Some(operand) = operand {
                                let instruction =
                                    Instruction::Mov(Mov::new(operand.clone(), tmp.clone()));
                                let insertion = Insertion::new(predecessor_position, instruction);
                                state.patching.add_update(Update::Insertion(insertion));
                                continue 'next_src_pair;
                            }

                            // Slow path: Search for predecessor containing the virtual register
                            let virt_reg = match src {
                                Operand::VirtualRegister(virt_reg) => virt_reg,
                                Operand::VirtualRegisterPair(_, _) => todo!(),
                                _ => panic!(),
                            };
                            let mut handled_set: BTreeSet<BasicBlockID> = BTreeSet::new();
                            let mut working_stack: Vec<BasicBlockID> = vec![predecessor.get_id()];
                            'next_predecessor: while let Some(predecessor_bb_id) =
                                working_stack.pop()
                            {
                                // Mark predecessor as processed or skip already processed entry
                                if !handled_set.insert(predecessor_bb_id) {
                                    continue 'next_predecessor;
                                }
                                let predecessor = function.basic_block_by_id(predecessor_bb_id);

                                // Check for relevant entry in intervals
                                assert!(state.active.is_empty());
                                assert!(state.handled.is_empty());
                                assert!(state.unhandled.is_empty());
                                let mut interval: Option<&mut Interval> = None;
                                for unhandled in state.intervals.intervals_mut(&predecessor_bb_id) {
                                    // Skip non-relevant entries
                                    if unhandled.range.get_to().function()
                                        != function.get_symbol().id()
                                    {
                                        continue;
                                    }
                                    if unhandled.range.get_to().basic_block() != predecessor_bb_id {
                                        continue;
                                    }
                                    if unhandled.virt_reg != *virt_reg {
                                        continue;
                                    }

                                    match &mut interval {
                                        Some(interval) => {
                                            if interval.range.get_to() < unhandled.range.get_to() {
                                                *interval = unhandled;
                                            }
                                        }
                                        None => {
                                            interval = Some(unhandled);
                                        }
                                    }
                                }
                                match interval {
                                    Some(interval) => {
                                        let operand =
                                            Operand::PhysicalRegister(interval.phys_reg.unwrap());
                                        let position = Position::min(
                                            interval.range.get_to() + 1,
                                            predecessor.last_position(),
                                        );
                                        let instruction =
                                            Instruction::Mov(Mov::new(operand, tmp.clone()));
                                        let insertion = Insertion::new(position, instruction);
                                        state.patching.add_update(Update::Insertion(insertion));

                                        continue 'next_src_pair;
                                    }
                                    None => {
                                        for predecessor_bb_id in
                                            cfg.get_predecessors(predecessor_bb_id)
                                        {
                                            working_stack.push(*predecessor_bb_id);
                                        }
                                        continue 'next_predecessor;
                                    }
                                };
                            }
                            panic!();
                        }
                    }
                    Operand::VirtualRegisterPair(_, _) => {
                        todo!();
                    }
                    _ => panic!(),
                };
            }
        }

        for basic_block in function.basic_blocks_mut() {
            basic_block.resolve_phi();
        }
    }

    fn update_caller_callee_information(state: &State, function: &mut Function) {
        let callee_saved_regs = BTreeSet::from_iter(arch::LIR_CALLEE_SAVED_REGS.iter().cloned());
        let caller_saved_regs = BTreeSet::from_iter(arch::LIR_CALLER_SAVED_REGS.iter().cloned());
        let mut used_callee_saved_regs = BTreeSet::new();

        let mut cb_mark_callee_saved_regs = |operand: &Operand| {
            match operand {
                Operand::PhysicalRegister(phys_reg) => {
                    let phys_reg = phys_reg.resize(arch::WORD_SIZE);
                    if callee_saved_regs.contains(&phys_reg) {
                        used_callee_saved_regs.insert(phys_reg);
                    }
                }
                Operand::PhysicalRegisterPair(phys_reg_a, phys_reg_b) => {
                    let phys_reg_a = phys_reg_a.resize(arch::WORD_SIZE);
                    if callee_saved_regs.contains(&phys_reg_a) {
                        used_callee_saved_regs.insert(phys_reg_a);
                    }

                    let phys_reg_b = phys_reg_b.resize(arch::WORD_SIZE);
                    if callee_saved_regs.contains(&phys_reg_b) {
                        used_callee_saved_regs.insert(phys_reg_b);
                    }
                }
                Operand::PhysicalRegisterIndirect(PhysicalRegisterIndirect {
                    phys_reg, ..
                }) => {
                    let phys_reg = phys_reg.resize(arch::WORD_SIZE);
                    if callee_saved_regs.contains(&phys_reg) {
                        used_callee_saved_regs.insert(phys_reg);
                    }
                }
                _ => { /* Noting to do here! */ }
            }
        };

        let symbol = function.get_symbol().clone();
        for basic_block in function.basic_blocks_mut() {
            let basic_block_id = basic_block.get_id();

            for instruction in basic_block.instructions_mut() {
                instruction.for_each_input_operand(&mut cb_mark_callee_saved_regs);
                instruction.for_each_output_operand(&mut cb_mark_callee_saved_regs);

                if let Instruction::Call(call) = instruction {
                    let instruction_idx = call.get_idx();
                    let position = Position::new(symbol.id(), basic_block_id, instruction_idx);

                    let mut used_caller_saved_regs = BTreeSet::new();
                    for interval in state.intervals.intervals(&basic_block_id) {
                        let range = &interval.range;
                        if range.get_from() < position && position < range.get_to() {
                            let phys_reg = interval.phys_reg.unwrap().resize(arch::WORD_SIZE);
                            if caller_saved_regs.contains(&phys_reg) {
                                used_caller_saved_regs.insert(phys_reg);
                            }
                        }
                    }

                    call.set_used_caller_saved_regs(used_caller_saved_regs.into_iter());
                }
            }
        }

        function.set_used_callee_saved_regs(used_callee_saved_regs.into_iter());
    }

    fn split_interval(
        state: &mut State,
        current: &mut Interval,
        phys_reg: PhysicalRegister,
        function: &mut Function,
        cfg: &CFG,
        def_use: &DefinitionUses,
    ) {
        for i in 0..state.active.len() {
            let interval = &mut state.active[i];
            assert!(current.overlaps(interval));

            // Skip every non-relevant entry
            if interval.phys_reg.unwrap() != phys_reg {
                continue;
            }

            let position = current.range.get_from();
            let basic_block = function.basic_block_by_id(position.basic_block());

            // Case 0: Next use of physical register is at end of range
            //   active
            //    |   current
            //    |   |
            // +---------+
            // | +-+     | Basic Block
            // | | | +-+ |
            // | |X| | | | <- position
            // | +-+ | | |
            // |     +-+ |
            // +---------+
            if interval.range.get_to() == position {
                if position != basic_block.last_position() {
                    // Nothing left to do!
                    return;
                }
            }

            // Case 1: Next use of physical register is within interval of active
            //   active
            //    |   current
            //    |   |
            // +---------+
            // | +-+     | Basic Block
            // | | | +-+ |
            // | | | | | | <- position
            // | |x| | | |
            // | +-+ +-+ |
            // +---------+
            let mut next_usage = None;
            for usage in def_use.get_uses(&interval.virt_reg) {
                // Skip every non-relevant entries
                if !interval.range.contains(usage) {
                    continue;
                }
                if *usage < position {
                    continue;
                }

                // Find minimal next usage position
                match next_usage {
                    Some(other) => next_usage = Some(Position::min(other, *usage)),
                    None => {
                        next_usage = Some(*usage);
                    }
                }
            }
            if let Some(next_usage) = next_usage {
                log::trace!(
                    "Split interval {} before {} to spill register {}",
                    interval,
                    position,
                    interval.virt_reg,
                );
                let mut other = interval.split_before(&next_usage);

                // Update range of active interval
                interval.range.set_to(position - 1);

                // Assign spill slots
                other.move_to_mem = interval.move_to_mem;
                other.move_from_mem = true;
                interval.move_to_mem = true;

                let index = match state.unhandled.binary_search_by(|interval| {
                    interval.range.get_from().cmp(&other.range.get_from())
                }) {
                    Ok(index) | Err(index) => index,
                };
                state.unhandled.insert(index, other);
                return;
            }

            // Case 2: Next use of physical is within successive basic block(s)
            //   active
            //    |   current
            //    |   |
            // +---------+
            // | +-+     | Basic Block
            // | | | +-+ |
            // | | | | | | <- position
            // | | | | | |
            // | +-+ +-+ |
            // +---------+
            //
            // TODO: Remove unused accesses!

            log::trace!(
                "Split interval {} before {} to spill register {}",
                interval,
                position,
                interval.virt_reg,
            );

            interval.range.set_to(position - 1);
            interval.move_to_mem = true;

            let target_virt_reg = interval.virt_reg.clone();
            let mut handled_set: BTreeSet<BasicBlockID> = BTreeSet::new();
            let mut working_stack: Vec<BasicBlockID> =
                cfg.get_successors(basic_block.get_id()).copied().collect();
            'next_successor: while let Some(successor_bb_id) = working_stack.pop() {
                // Mark successor as processed or skip already processed entry
                if !handled_set.insert(successor_bb_id) {
                    continue;
                }
                let mut interval: Option<&mut Interval> = None;

                // Check for relevant entry in active set
                for active in state.active.iter_mut() {
                    // Skip non-relevant entries
                    if active.range.get_from().basic_block() != successor_bb_id {
                        continue;
                    }
                    if active.virt_reg != target_virt_reg {
                        continue;
                    }

                    match &mut interval {
                        Some(interval) => {
                            if interval.range.get_from() > active.range.get_from() {
                                *interval = active;
                            }
                        }
                        None => {
                            interval = Some(active);
                        }
                    }
                }

                // Check for relevant entry in handled set
                for handled in state.handled.iter_mut() {
                    // Skip non-relevant entries
                    if handled.range.get_from().basic_block() != successor_bb_id {
                        continue;
                    }
                    if handled.virt_reg != target_virt_reg {
                        continue;
                    }

                    match &mut interval {
                        Some(interval) => {
                            if interval.range.get_from() > handled.range.get_from() {
                                *interval = handled;
                            }
                        }
                        None => {
                            interval = Some(handled);
                        }
                    }
                }

                // Check for relevant entry in unhandled set
                for unhandled in state.unhandled.iter_mut() {
                    // Skip non-relevant entries
                    if unhandled.range.get_from().basic_block() != successor_bb_id {
                        continue;
                    }
                    if unhandled.virt_reg != target_virt_reg {
                        continue;
                    }
                    if unhandled.is_invalid() {
                        continue;
                    }

                    match &mut interval {
                        Some(interval) => {
                            if interval.range.get_from() > unhandled.range.get_from() {
                                *interval = unhandled;
                            }
                        }
                        None => {
                            interval = Some(unhandled);
                        }
                    }
                }

                // Check for relevant entry in remaining (also unhandled) intervals
                for unhandled in state.intervals.intervals_mut(&successor_bb_id) {
                    // Skip non-relevant entries
                    if unhandled.range.get_from().basic_block() != successor_bb_id {
                        continue;
                    }
                    if unhandled.virt_reg != target_virt_reg {
                        continue;
                    }
                    if unhandled.is_invalid() {
                        continue;
                    }

                    match &mut interval {
                        Some(interval) => {
                            if interval.range.get_from() > unhandled.range.get_from() {
                                *interval = unhandled;
                            }
                        }
                        None => {
                            interval = Some(unhandled);
                        }
                    }
                }

                // Process results
                let interval = match interval {
                    Some(interval) => interval,
                    None => {
                        // If no matching interval was found, add successors of successor to
                        // working list
                        for successor_bb_id in cfg.get_successors(successor_bb_id) {
                            working_stack.push(*successor_bb_id);
                        }
                        continue 'next_successor;
                    }
                };

                log::trace!(
                    "Interval {} must be loaded from memory due to spilling",
                    interval,
                );

                // If no access: ignore it!
                if !interval.move_from_mem && !interval.move_to_mem {
                    let virt_reg = &interval.virt_reg;
                    let range = &interval.range;
                    let mut accessed = false;

                    if range.contains(def_use.get_defintion(virt_reg)) {
                        accessed = true;
                    } else {
                        for usage in def_use.get_uses(&virt_reg) {
                            if range.contains(usage) {
                                accessed = true;
                                break;
                            }
                        }
                    }

                    if !accessed {
                        interval.mark_invalid(true);

                        // If no matching interval was found, add successors of successor to
                        // working list
                        for successor_bb_id in cfg.get_successors(successor_bb_id) {
                            working_stack.push(*successor_bb_id);
                        }
                        continue 'next_successor;
                    }
                }

                // Interval must be loaded from memory!
                interval.move_from_mem = true;

                // Every predecessor must store its value to memory
                let mut handled_set: BTreeSet<BasicBlockID> = BTreeSet::new();
                let mut working_stack: Vec<BasicBlockID> =
                    cfg.get_predecessors(successor_bb_id).copied().collect();
                'next_predecessor: while let Some(predecessor_bb_id) = working_stack.pop() {
                    // Mark predecessor as processed or skip already processed entry
                    if !handled_set.insert(predecessor_bb_id) {
                        continue;
                    }
                    let mut interval: Option<&mut Interval> = None;

                    // Check for relevant entry in active set
                    for active in state.active.iter_mut() {
                        // Skip non-relevant entries
                        if active.range.get_to().basic_block() != predecessor_bb_id {
                            continue;
                        }
                        if active.virt_reg != target_virt_reg {
                            continue;
                        }

                        match &mut interval {
                            Some(interval) => {
                                if interval.range.get_to() < active.range.get_to() {
                                    *interval = active;
                                }
                            }
                            None => {
                                interval = Some(active);
                            }
                        }
                    }

                    // Check for relevant entry in handled set
                    for handled in state.handled.iter_mut() {
                        // Skip non-relevant entries
                        if handled.range.get_to().basic_block() != predecessor_bb_id {
                            continue;
                        }
                        if handled.virt_reg != target_virt_reg {
                            continue;
                        }

                        match &mut interval {
                            Some(interval) => {
                                if interval.range.get_to() < handled.range.get_to() {
                                    *interval = handled;
                                }
                            }
                            None => {
                                interval = Some(handled);
                            }
                        }
                    }

                    // Check for relevant entry in unhandled set
                    for unhandled in state.unhandled.iter_mut() {
                        // Skip non-relevant entries
                        if unhandled.range.get_to().basic_block() != predecessor_bb_id {
                            continue;
                        }
                        if unhandled.virt_reg != target_virt_reg {
                            continue;
                        }
                        if unhandled.is_invalid() {
                            continue;
                        }

                        match &mut interval {
                            Some(interval) => {
                                if interval.range.get_to() < unhandled.range.get_to() {
                                    *interval = unhandled;
                                }
                            }
                            None => {
                                interval = Some(unhandled);
                            }
                        }
                    }

                    // Check for relevant entry in remaining (also unhandled) intervals
                    for unhandled in state.intervals.intervals_mut(&predecessor_bb_id) {
                        // Skip non-relevant entries
                        if unhandled.range.get_to().basic_block() != predecessor_bb_id {
                            continue;
                        }
                        if unhandled.virt_reg != target_virt_reg {
                            continue;
                        }
                        if unhandled.is_invalid() {
                            continue;
                        }

                        match &mut interval {
                            Some(interval) => {
                                if interval.range.get_to() < unhandled.range.get_to() {
                                    *interval = unhandled;
                                }
                            }
                            None => {
                                interval = Some(unhandled);
                            }
                        }
                    }

                    let interval = match interval {
                        Some(interval) => interval,
                        None => {
                            // If no matching interval was found, add predecessors of predecessor to
                            // working list
                            for predecessor_bb_id in cfg.get_predecessors(predecessor_bb_id) {
                                working_stack.push(*predecessor_bb_id);
                            }
                            continue 'next_predecessor;
                        }
                    };

                    log::trace!(
                        "Interval {} must be storedd to memory due to spilling",
                        interval,
                    );

                    // Interval must be stored to memory!
                    interval.move_to_mem = true;
                }
            }
            state.unhandled.retain(|interval| !interval.is_invalid());
            for (_, intervals) in state.intervals.intervals.iter_mut() {
                intervals.retain(|interval| !interval.is_invalid());
            }
            return;
        }
    }

    fn resolve_conflicts(state: &mut State, function: &mut Function, cfg: &CFG) {
        //
        // Resolve conflicts within basic blocks
        //
        for basic_block in function.basic_blocks() {
            let basic_block_id = basic_block.get_id();
            let mut intervals: Vec<_> = state.intervals.into_iter(&basic_block_id).collect();
            for i in 0..intervals.len() {
                let interval = &intervals[i];
                let interval_position = interval.range.get_from();

                let mut after: Option<usize> = None;
                for j in 0..intervals.len() {
                    let other = &intervals[j];
                    let other_position = other.range.get_from();

                    if interval.id == other.id {
                        continue;
                    }
                    if interval.virt_reg != other.virt_reg {
                        continue;
                    }
                    if interval_position >= other_position {
                        continue;
                    }

                    match &mut after {
                        Some(after) => {
                            let after_position = intervals[*after].range.get_from();
                            if other_position < after_position {
                                *after = j;
                            }
                        }
                        None => {
                            after = Some(j);
                        }
                    };
                }

                let before = i;
                if let Some(after) = after {
                    if intervals[before].phys_reg == intervals[after].phys_reg {
                        continue;
                    }
                    intervals[before].move_to_mem = true;
                    intervals[after].move_from_mem = true;
                }
            }
            state.intervals.extend(intervals.into_iter());
        }

        //
        // Resolve conflicts between basic blocks
        //

        // Iterate over all basic blocks
        let mut conflicts = BTreeMap::new();
        for successor_basic_block_id in function.basic_blocks().map(|bb| bb.get_id()) {
            let successor_basic_block = function.basic_block_by_id(successor_basic_block_id);

            'successor_interval_loop: for successor_interval in
                state.intervals.intervals(&successor_basic_block_id)
            {
                let virt_reg = &successor_interval.virt_reg;

                // Skip non-relevant entries
                if successor_interval.move_from_mem {
                    continue 'successor_interval_loop;
                }
                if successor_interval.range.get_from() != successor_basic_block.first_position() {
                    continue 'successor_interval_loop;
                }
                for phi in successor_basic_block.phi() {
                    match phi.get_dst() {
                        Operand::VirtualRegister(dst) => {
                            if dst == virt_reg {
                                continue 'successor_interval_loop;
                            }
                        }
                        Operand::VirtualRegisterPair(dst_a, dst_b) => {
                            if dst_a == virt_reg || dst_b == virt_reg {
                                continue 'successor_interval_loop;
                            }
                        }
                        _ => {
                            // Nothing to do here!
                        }
                    }
                }
                let expected_phys_reg = successor_interval.phys_reg.unwrap();

                let mut conflicting = false;
                let mut potential_conflicts = BTreeSet::new();
                'predecessor_loop: for predecessor_basic_block_id in
                    cfg.get_predecessors(successor_basic_block_id).copied()
                {
                    let predecessor_basic_block =
                        function.basic_block_by_id(predecessor_basic_block_id);

                    'predecessor_interval_loop: for predecessor_interval in
                        state.intervals.intervals(&predecessor_basic_block_id)
                    {
                        // Skip non-relevant entries
                        if predecessor_interval.range.get_to()
                            != predecessor_basic_block.last_position()
                        {
                            continue 'predecessor_interval_loop;
                        }
                        if predecessor_interval.virt_reg != *virt_reg {
                            continue 'predecessor_interval_loop;
                        }
                        let got_phys_reg = predecessor_interval.phys_reg.unwrap();

                        potential_conflicts
                            .insert((predecessor_basic_block_id, predecessor_interval.id));

                        if expected_phys_reg != got_phys_reg {
                            conflicting = true;
                        }
                        continue 'predecessor_loop;
                    }

                    panic!("No precedent use for {}", successor_interval);
                }

                if conflicting {
                    conflicts.insert(
                        (successor_basic_block_id, successor_interval.id),
                        potential_conflicts,
                    );
                }
            }
        }

        for ((successor_basic_block_id, successor_interval_id), predecessors) in conflicts {
            // Resolve conflict in predecessor
            let interval = state
                .intervals
                .get_by_id_mut(&successor_basic_block_id, &successor_interval_id)
                .unwrap();
            interval.move_from_mem = true;
            for (predecessor_basic_block_id, predecessor_interval_id) in predecessors {
                let interval = state
                    .intervals
                    .get_by_id_mut(&predecessor_basic_block_id, &predecessor_interval_id)
                    .unwrap();
                interval.move_to_mem = true;
            }
        }
    }

    fn spill_registers(state: &mut State, function: &mut Function) {
        let callback = |interval: &mut Interval| {
            let spill_slot = match interval.move_from_mem || interval.move_to_mem {
                true => state
                    .spill_slots
                    .get_or_create_virt(function, &interval.virt_reg),
                false => {
                    // Nothing to do here!
                    return;
                }
            };

            let phys_reg = interval.phys_reg.unwrap().resize(arch::WORD_SIZE);
            let basic_block = function.basic_block_by_id(interval.range.get_from().basic_block());

            if interval.move_from_mem {
                assert!(spill_slot.size() == arch::WORD_SIZE);
                let instruction = Instruction::Mov(Mov::new(
                    Operand::LocalVariable(spill_slot.clone()),
                    Operand::PhysicalRegister(phys_reg),
                ));
                let position =
                    Position::max(interval.range.get_from(), basic_block.first_position() + 1);
                let update = Update::Insertion(Insertion::new(position, instruction));
                state.patching.add_update(update);
            }

            if interval.move_to_mem {
                assert!(spill_slot.size() == arch::WORD_SIZE);
                let instruction = Instruction::Mov(Mov::new(
                    Operand::PhysicalRegister(phys_reg),
                    Operand::LocalVariable(spill_slot),
                ));
                let position =
                    Position::min(interval.range.get_to() + 1, basic_block.last_position());
                let update = Update::Insertion(Insertion::new(position, instruction));
                state.patching.add_update(update);
            }
        };
        state.intervals.for_each_interval_mut(callback);
    }

    fn apply_updates(state: &mut State, function: &mut Function) {
        state.patching.apply_updates(function);
    }

    fn select_spill_target(
        state: &State,
        current: &Interval,
        default: PhysicalRegister,
        def_uses: &DefinitionUses,
    ) -> PhysicalRegister {
        // Get a list of all condidates based on active set
        let mut candidates: Vec<_> = state
            .active
            .iter()
            .map(|interval| (interval, None))
            .collect();

        let start_position = current.range.get_from();
        for (interval, position) in candidates.iter_mut() {
            for usage in def_uses.get_uses(&interval.virt_reg) {
                if *usage <= start_position {
                    continue;
                }

                match position {
                    Some(position) => {
                        if usage < position {
                            *position = *usage;
                        }
                    }
                    None => {
                        *position = Some(*usage);
                    }
                };
            }
        }

        candidates.sort_by(|a, b| match (a, b) {
            ((_, None), (_, None)) => Ordering::Equal,
            ((_, None), (_, Some(_))) => Ordering::Greater,
            ((_, Some(_)), (_, None)) => Ordering::Less,
            ((_, Some(a)), (_, Some(b))) => a.cmp(b),
        });

        candidates
            .first()
            .map(|(interval, _)| interval.phys_reg.unwrap())
            .unwrap_or(default)
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for LinearScanPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::RegisterAllocation,
            PassIdentifier::SSADeconstruction,
        ]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::PreSimplification,
            PassIdentifier::CFG,
            PassIdentifier::DefUses,
            PassIdentifier::Lifetime,
        ]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &mut Compiler<Alloc, Asm>,
    ) -> Result<SymbolID, PassError> {
        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        let mut state = State::new();
        let mut function = compiler.lowered_functions.take(&symbol).unwrap();

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::RegisterAllocation,
            function.identifier()
        );

        // Get releveant analysis results
        let cfg = compiler.cfgs.get(&target).unwrap();
        let loops = compiler.loops.get(&target).unwrap();

        // Get and invalidate analysis results
        let def_uses = compiler.def_uses.remove(&target).unwrap();
        let lifetimes = compiler.lifetimes.remove(&target).unwrap();

        //
        // Step 1: Run Linear Scan on every function
        //
        log::trace!("Run Linear Scan on \"{}\"", function.identifier());
        Self::linear_scan(&mut state, &mut function, cfg, loops, &def_uses, &lifetimes);

        //
        // Step 2: Resolve register allocation conflicts
        //
        log::trace!("Run Linear Scan on \"{}\"", function.identifier());
        Self::resolve_conflicts(&mut state, &mut function, cfg);

        //
        // Step 3: Assign physical registers
        //
        log::trace!(
            "Assign allocated physical register to \"{}\"",
            function.identifier()
        );
        Self::assign_phys_reg(&mut state, &mut function);

        //
        // Step 4: Update caller/callee information
        //
        log::trace!(
            "Update caller/callee information for \"{}\"",
            function.identifier()
        );
        Self::update_caller_callee_information(&mut state, &mut function);

        //
        // Step 5: Resolve SSA form
        //
        log::trace!("Resolve SSA form of \"{}\"", function.identifier());
        Self::resolve_ssa(&mut state, &mut function, cfg);

        //
        // Step 6: Insert spilling MOVs
        //
        log::trace!("Spill registers of \"{}\"", function.identifier());
        Self::spill_registers(&mut state, &mut function);

        //
        // Step 7: Apply updates
        //
        log::trace!("Apply updates to \"{}\"", function.identifier());
        Self::apply_updates(&mut state, &mut function);

        // Step 8: Mark function as processed
        compiler.lowered_functions.insert(function);

        Ok(target)
    }
}
