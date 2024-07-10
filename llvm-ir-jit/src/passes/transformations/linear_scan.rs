//! Perform register allocation and SSA deconstruct using Linear Scan Algorithm.
//!
//! For more information, see:
//! - Wimmer et al. "Optimized Interval Splitting in a Linear Scan Register Allocator"
//! - Wimmer et al. "Linear Scan Register Allocation on SSA Form"
//! - Traub et al. "Quality and Speed in Linear-scan Register Allocation"
//! - [stackoverflow - How to eliminate phi instructions in transformed SSA?](https://stackoverflow.com/questions/75703913/how-to-eliminate-phi-instructions-in-transformed-ssa)

use core::cmp::Ordering;
use core::fmt::Display;

use alloc::collections::BTreeMap;
use alloc::collections::VecDeque;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;

use crate::instructions::function::Function;
use crate::instructions::function::FunctionIdentifer;
use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::mov::Mov;
use crate::instructions::operand::LocalSymbol;
use crate::instructions::operand::Operand;
use crate::instructions::operand::PhysicalRegister;
use crate::instructions::operand::PhysicalRegisterIndirect;
use crate::instructions::operand::VirtualRegister;
use crate::instructions::operand::VirtualRegisterIndirect;
use crate::instructions::position::Position;
use crate::jit::JITCompiler;
use crate::passes::analysis::lifetime::Lifetime;
use crate::passes::analysis::lifetime::Lifetimes;
use crate::passes::analysis::lifetime::Range;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::patching::Insertion;
use crate::passes::patching::Patching;
use crate::passes::patching::Update;

#[derive(Debug, Eq, PartialEq)]
struct RegisterPosition {
    phys_reg: PhysicalRegister,
    position: Position,
}

impl RegisterPosition {
    fn new(phys_reg: PhysicalRegister, position: Position) -> Self {
        Self { phys_reg, position }
    }
}

impl Display for RegisterPosition {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}[{}]", self.phys_reg, self.position)
    }
}

impl PartialOrd for RegisterPosition {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.position.partial_cmp(&other.position) {
            Some(Ordering::Equal) => self.phys_reg.partial_cmp(&other.phys_reg),
            Some(ordering) => Some(ordering),
            None => None,
        }
    }
}

impl Ord for RegisterPosition {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.position.cmp(&other.position) {
            Ordering::Equal => self.phys_reg.cmp(&other.phys_reg),
            ordering => ordering,
        }
    }
}

#[derive(Debug)]
struct Interval {
    virt_reg: VirtualRegister,
    move_to_mem: Option<LocalSymbol>,
    move_from_mem: Option<LocalSymbol>,
    phys_reg: Option<PhysicalRegister>,
    lifetime: Lifetime,
}

impl Interval {
    /// Create a new [`Interval`].
    pub fn new(virt_reg: VirtualRegister, lifetime: Lifetime) -> Self {
        Self {
            virt_reg,
            phys_reg: None,
            lifetime,
            move_to_mem: None,
            move_from_mem: None,
        }
    }

    /// Get minimum covered [`Position`]
    pub fn min_position(&self) -> Position {
        let line = self.ranges().first().unwrap().get_from();

        if cfg!(debug_assertions) {
            for range in self.ranges().iter() {
                if range.get_from() < line {
                    panic!();
                }
            }
        }

        line
    }

    /// Get maximum covered [`Position`]
    pub fn max_position(&self) -> Position {
        let line = self.ranges().last().unwrap().get_to();

        if cfg!(debug_assertions) {
            for range in self.ranges().iter() {
                if range.get_to() > line {
                    panic!();
                }
            }
        }

        line
    }

    /// Get a slice of all ranges
    pub fn ranges(&self) -> &[Range] {
        self.lifetime.ranges()
    }

    /// Check if [`Lifetime`] ends before (non-inclusive) `position`.
    pub fn ends_before(&self, position: Position) -> bool {
        self.lifetime.ends_before(position)
    }

    /// Check if [`Lifetime`] covers `position`.
    pub fn covers(&self, position: Position) -> bool {
        self.lifetime.covers(position)
    }

    /// Get next intersection of two [`Lifetime`] spans (if any).
    pub fn next_intersection(&self, other: &Lifetime) -> Option<Position> {
        self.lifetime.next_intersection(other)
    }

    /// Split [`lifetime`] before `position`.
    pub fn split_before(&mut self, position: Position) -> Self {
        let lifetime = self.lifetime.split_before(position);
        Self {
            virt_reg: self.virt_reg.clone(),
            phys_reg: None,
            lifetime,
            move_to_mem: None,
            move_from_mem: None,
        }
    }
}

impl Display for Interval {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}: ", self.virt_reg)?;
        match &self.phys_reg {
            Some(location) => write!(f, "{}", location)?,
            None => write!(f, "None")?,
        };
        write!(f, "@{}", self.lifetime)
    }
}

impl Eq for Interval {}

impl PartialEq for Interval {
    fn eq(&self, other: &Self) -> bool {
        if self.virt_reg == other.virt_reg {
            if self.ranges().len() == other.ranges().len() {
                if self
                    .ranges()
                    .iter()
                    .zip(other.ranges().iter())
                    .all(|(range_a, range_b)| {
                        range_a.get_from() == range_b.get_from()
                            && range_a.get_to() == range_b.get_to()
                    })
                {
                    return true;
                }
            }
        }
        false
    }
}

impl PartialOrd for Interval {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if let Some(a) = self.lifetime.ranges().first() {
            if let Some(b) = other.lifetime.ranges().first() {
                return a.get_from().partial_cmp(&b.get_from());
            }
        }

        None
    }
}

impl Ord for Interval {
    fn cmp(&self, other: &Self) -> Ordering {
        if let Some(a) = self.lifetime.ranges().first() {
            if let Some(b) = other.lifetime.ranges().first() {
                return a.get_from().cmp(&b.get_from());
            }
        }

        panic!("Unable to compare invalid range(s)!");
    }
}

/// Perform register allocation and SSA deconstruct using Linear Scan Algorithm.
#[derive(Debug)]
pub struct LinearScanPass {
    intervals: BTreeMap<FunctionIdentifer, Vec<Interval>>,
    patching: Patching,
}

impl LinearScanPass {
    /// Create a new instance of the linear scan pass.
    pub fn new() -> Self {
        Self {
            intervals: BTreeMap::new(),
            patching: Patching::new(),
        }
    }

    fn linear_scan(&mut self, jit: &mut JITCompiler, func: &mut Function) {
        let lifetimes = jit.lifetimes.get(func.identifier()).unwrap();

        // Step 1 for Linear Scan: Prepare the required sets
        log::debug!("Step 1 for Linear Scan: Prepare initial sets");

        // Unhandled intervals start after position
        let mut unhandled: VecDeque<Interval> = VecDeque::new();
        for virt_reg in func.virtual_registers() {
            let mut it = Interval::new(
                virt_reg.clone(),
                lifetimes
                    .try_get_lifetime_for_virt_reg(virt_reg)
                    .unwrap()
                    .clone(),
            );
            if let Some(pos) = func.get_pos_of_virt_parameter(virt_reg.clone()) {
                let parameter_phys_regs = [
                    PhysicalRegister::RDI,
                    PhysicalRegister::RSI,
                    PhysicalRegister::RDX,
                    PhysicalRegister::RCX,
                    PhysicalRegister::R8,
                    PhysicalRegister::R9,
                ];
                it.phys_reg = parameter_phys_regs.get(pos).map(|phys_reg| *phys_reg);
            }

            // Skip every empty interval (e.g. as result of different optimization passes)
            if it.lifetime.ranges().is_empty() {
                log::trace!(
                    "Step 1 for Linear Scan: Skipping empyt interval of {}",
                    virt_reg
                );
                continue;
            }

            log::trace!("Step 1 for Linear Scan: Adding {} to unhandled set", it);
            unhandled.push_back(it);
            unhandled.make_contiguous().sort();
        }

        // Active intervals cover position and have a physical register assigned.
        let mut active: VecDeque<Interval> = VecDeque::new();

        // Inactive intervals start before and end after position but do not cover it because of a lifetime hole.
        let mut inactive: VecDeque<Interval> = VecDeque::new();

        // Handled intervals end before position or are spilled to memory.
        let mut handled: VecDeque<Interval> = VecDeque::new();

        // Step 2 for Linear Scan: Iterate over all unhandled intervals
        log::debug!("Step 2 for Linear Scan: Iterate over all unhandled intervals");
        while let Some(mut current) = unhandled.pop_front() {
            log::trace!("Step 2 for Linear Scan: Handling interval {}", current);
            let position = current.min_position();

            // Step 2.1 for Linear Scan: Check for intervals in active that are handled or inactive:
            log::debug!("Step 2.1 for Linear Scan: Check for active intervals which are handled or inactive");
            let mut updated_active = VecDeque::new();
            while let Some(interval) = active.pop_front() {
                // Step 2.1.1 for Linear Scan: If an interval within active ends before the current position, move
                // it to handled.
                if interval.ends_before(position) {
                    log::trace!(
                        "Step 2.1.1 for Linear Scan: Move {} to handled set",
                        interval
                    );
                    handled.push_back(interval);
                    handled.make_contiguous().sort();

                    // Step 2.1.2 for Linear Scan:  If an interval within active does not cover the current position, move it to
                    // inactive.
                } else if !interval.covers(position) {
                    log::trace!(
                        "Step 2.1.1 for Linear Scan: Move {} to inactive set",
                        interval
                    );
                    inactive.push_back(interval);
                    inactive.make_contiguous().sort();

                    // Step 2.1.3 for Linear Scan: Otherwise, re-add it to the active set
                } else {
                    updated_active.push_back(interval);
                    updated_active.make_contiguous().sort();
                }
            }
            active = updated_active;

            // Step 2.2 for Linear Scan: Check for intervals in inactive that are handled or active:
            log::debug!("Step 2.2 for Linear Scan: Check for inactive intervals which are handled or active");
            let mut updated_inactive = VecDeque::new();
            while let Some(interval) = inactive.pop_front() {
                // Step 2.2.1 for Linear Scan: If an interval within inactive ends before the current position, move
                // it to handled.
                if interval.ends_before(position) {
                    log::trace!(
                        "Step 2.2.1 for Linear Scan: Move {} to handled set",
                        interval
                    );
                    handled.push_back(interval);
                    handled.make_contiguous().sort();

                    // Step 2.2.2 for Linear Scan:  If an interval within inactive covers the current position, move it to
                    // active.
                } else if interval.covers(position) {
                    log::trace!(
                        "Step 2.2.1 for Linear Scan: Move {} to active set",
                        interval
                    );
                    active.push_back(interval);
                    active.make_contiguous().sort();

                    // Step 2.2.3 for Linear Scan: Otherwise, re-add it to the active set
                } else {
                    updated_inactive.push_back(interval);
                    updated_inactive.make_contiguous().sort();
                }
            }
            inactive = updated_inactive;

            // Step 3 for Linear Scan: Try to allocate free register
            log::debug!("Step 3 for Linear Scan: Try to allocate free register");
            if let Some(phys_reg) = &current.phys_reg {
                log::debug!(
                    "Step 3 for Linear Scan: Physical register {} for {} already assigned!",
                    phys_reg,
                    current.virt_reg
                );

                // Step 4 for Linear Scan: Add current to active set
                log::debug!("Step 4 for Linear Scan: Re-add {} to active set", current);
                active.push_back(current);
                active.make_contiguous().sort();
                continue;
            }

            // Step 3.1 for Linear Scan: Calculate free-until-position of each physical register
            //
            // IMPORTANT: The order of the `free_until_pos` is determined by the
            // calling convention: Preserved registers first and scratch registers second!
            let mut free_until_pos = vec![
                // Preserved registers
                RegisterPosition::new(PhysicalRegister::RBX, Position::MAX),
                RegisterPosition::new(PhysicalRegister::R12, Position::MAX),
                RegisterPosition::new(PhysicalRegister::R13, Position::MAX),
                RegisterPosition::new(PhysicalRegister::R14, Position::MAX),
                RegisterPosition::new(PhysicalRegister::R15, Position::MAX),
                // Scratch registers
                RegisterPosition::new(PhysicalRegister::RAX, Position::MAX),
                RegisterPosition::new(PhysicalRegister::R10, Position::MAX),
                RegisterPosition::new(PhysicalRegister::R11, Position::MAX),
                RegisterPosition::new(PhysicalRegister::RDI, Position::MAX), // Parameter 0
                RegisterPosition::new(PhysicalRegister::RSI, Position::MAX), // Parameter 1
                RegisterPosition::new(PhysicalRegister::RDX, Position::MAX), // Parameter 2
                RegisterPosition::new(PhysicalRegister::RCX, Position::MAX), // Parameter 3
                RegisterPosition::new(PhysicalRegister::R8, Position::MAX),  // Parameter 4
                RegisterPosition::new(PhysicalRegister::R9, Position::MAX),  // Parameter 5
            ];

            // Step 3.2 for Linear Scan: If a register is already assigned to an active interval, it must be
            // excluded from the allocation decision. This is represented by a free-until-position of 0.
            for it in active.iter() {
                if let Some(phys_reg) = it.phys_reg {
                    if let Some(pos) = free_until_pos
                        .iter_mut()
                        .find(|pos| pos.phys_reg == phys_reg)
                    {
                        let prev_line = pos.position;
                        pos.position = Position::MIN;
                        log::trace!("Step 3.2 for Linear Scan: Lower priority of {} for allocation: {} -> {} (due to being within active set)", phys_reg, prev_line, pos.position);
                    }
                }
            }

            // Step 3.3 for Linear Scan: For inactive intervals, the free-until-position is set to the next intersection
            // with current because the register is not available after this position
            for it in inactive.iter() {
                if let Some(phys_reg) = it.phys_reg {
                    if let Some(intersection) = current.next_intersection(&it.lifetime) {
                        if let Some(pos) = free_until_pos
                            .iter_mut()
                            .find(|pos| pos.phys_reg == phys_reg)
                        {
                            let prev_line = pos.position;
                            pos.position = intersection;
                            log::trace!("Step 3.3 for Linear Scan: Lower priority of {} for allocation: {} -> {} (due to being within inactive set)", phys_reg, prev_line, intersection);
                        }
                    }
                }
            }

            let reg = free_until_pos.iter().max().unwrap();
            if reg.position == Position::MIN {
                log::trace!(
                    "Step 3.4.1 for Linear Scan: No physical registers available for {} in line {}",
                    current.virt_reg,
                    position
                );

                let mut next_use_pos = vec![
                    (
                        RegisterPosition::new(PhysicalRegister::RAX, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RBX, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RCX, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RDI, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RDX, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RSI, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R8, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R9, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R10, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R11, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R12, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R13, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R14, Position::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R15, Position::MAX),
                        None,
                    ),
                ];

                // Set next use pos of each register accordingly to next use by active set
                for it in active.iter() {
                    let phys_reg = it.phys_reg.unwrap();

                    let next_use_after_current = it
                        .lifetime
                        .accesses()
                        .iter()
                        .filter(|access| **access >= current.min_position())
                        .min()
                        .unwrap();

                    let (pos, interval) = next_use_pos
                        .iter_mut()
                        .find(|(pos, _)| pos.phys_reg == phys_reg)
                        .unwrap();

                    pos.position = *next_use_after_current;
                    *interval = Some(it);
                }

                // Set next use pos of each register accordingly to next use by inactive set
                for it in inactive.iter() {
                    if let Some(phys_reg) = it.phys_reg {
                        if current.next_intersection(&it.lifetime).is_some() {
                            let next_use_after_current = it
                                .lifetime
                                .accesses()
                                .iter()
                                .filter(|access| **access >= current.min_position())
                                .min()
                                .unwrap();

                            let (pos, interval) = next_use_pos
                                .iter_mut()
                                .find(|(pos, _)| pos.phys_reg == phys_reg)
                                .unwrap();

                            pos.position = *next_use_after_current;
                            *interval = Some(it);
                        }
                    }
                }

                // Choose register based on hightest next_use_pos
                next_use_pos.sort_by(|(a, _), (b, _)| a.position.cmp(&b.position));
                let (pos, it) = next_use_pos.last().unwrap();
                let phys_reg = pos.phys_reg;
                let it = it.unwrap();

                // Split interval
                if let Some((idx, _)) = active.iter().enumerate().find(|(_, active)| *active == it)
                {
                    log::trace!(
                        "Step 3.4.1.1 for Linear Scan: Split interval {} at {}",
                        it,
                        current.min_position()
                    );
                    let mut it_first = active.remove(idx).unwrap();
                    let mut it_second = it_first.split_before(current.min_position());

                    let spill_slot = func.allocate_symbol(8, 8);

                    assert!(it_first.move_to_mem.is_none());
                    it_first.move_to_mem = Some(spill_slot.clone());
                    assert!(it_second.move_to_mem.is_none());
                    it_second.move_from_mem = Some(spill_slot.clone());

                    unhandled.push_back(it_first);
                    unhandled.push_back(it_second);
                    unhandled.make_contiguous().sort();

                    current.phys_reg = Some(phys_reg);

                    log::trace!(
                        "Step 3.4.1.2 for Linear Scan: Physical registers {} for {} in line {}",
                        reg.phys_reg,
                        current.virt_reg,
                        position
                    );
                } else if let Some((idx, _)) = inactive
                    .iter()
                    .enumerate()
                    .find(|(_, active)| *active == it)
                {
                    log::trace!(
                        "Step 3.4.1.1 for Linear Scan: Split interval {} at {}",
                        it,
                        current.min_position()
                    );
                    let mut it_first = inactive.remove(idx).unwrap();
                    let mut it_second = it_first.split_before(current.min_position());

                    let spill_slot = func.allocate_symbol(8, 8);

                    assert!(it_first.move_to_mem.is_none());
                    it_first.move_to_mem = Some(spill_slot.clone());
                    assert!(it_second.move_to_mem.is_none());
                    it_second.move_from_mem = Some(spill_slot.clone());

                    unhandled.push_back(it_first);
                    unhandled.push_back(it_second);
                    unhandled.make_contiguous().sort();

                    current.phys_reg = Some(phys_reg);

                    log::trace!(
                        "Step 3.4.1.2 for Linear Scan: Physical registers {} for {} in line {}",
                        reg.phys_reg,
                        current.virt_reg,
                        position
                    );
                } else {
                    panic!();
                }
            } else if current.max_position() < reg.position {
                log::trace!(
                    "Step 3.4.2 for Linear Scan: Physical registers {} for {} in line {}",
                    reg.phys_reg,
                    current.virt_reg,
                    position
                );

                current.phys_reg = Some(reg.phys_reg);
            } else {
                log::trace!(
                    "Step 3.4.3 for Linear Scan: Physical registers {} available for first part of interval for {} in line {}",
                    reg.phys_reg,
                    current.virt_reg,
                    position
                    );

                todo!("TODO: Implement Interval splitting");
            }

            // Step 4: Add current to active set
            log::debug!("Step 4 for Linear Scan: Re-add {} to active set", current);
            active.push_back(current);
            active.make_contiguous().sort();
        }
        assert!(
            unhandled.is_empty(),
            "Non-empty unhandled set: {:?}",
            unhandled
        );
        assert!(
            inactive.is_empty(),
            "Non-empty inactive set: {:?}",
            inactive
        );

        let mut intervals = Vec::new();
        intervals.extend(active.into_iter());
        intervals.extend(handled.into_iter());
        self.intervals
            .insert(func.identifier().to_string(), intervals);
    }

    #[allow(unused_labels)]
    fn resolve_ssa(&mut self, jit: &mut JITCompiler, func: &mut Function) {
        let _ = jit;

        // Collect physcial register for each PHI destination operand
        let mut phi_dst_operands = Vec::new();
        let intervals = self.intervals.get(func.identifier()).unwrap();
        for successor in func.basic_blocks() {
            for phi in successor.phi() {
                phi_dst_operands.push(phi.get_dst().unwrap());
            }
        }

        // Allocate a new temporary value for each PHI destination operand
        let mut phi_spill_slots = BTreeMap::new();
        for phi_dst_operand in phi_dst_operands {
            let spill_slot = func.allocate_symbol(8, 8);
            phi_spill_slots.insert(phi_dst_operand, spill_slot);
        }

        for successor in func.basic_blocks() {
            // Iterate over every PHI function associated with successor
            for phi in successor.phi() {
                let dst = phi.get_dst().unwrap();
                let tmp = Operand::LocalSymbol(phi_spill_slots.get(&dst).unwrap().clone());

                // Find physical register for dst
                let dst = intervals
                    .iter()
                    .find(|interval| {
                        matches!(&dst, Operand::VirtualRegister(dst) if *dst == interval.virt_reg)
                            && interval.covers(successor.first_position())
                    })
                    .map(|interval| interval.phys_reg.unwrap())
                    .unwrap();
                let dst = Operand::PhysicalRegister(dst.resize(8));

                for (predecessor_label, src) in phi.get_srcs() {
                    let predecessor = func.basic_block_by_label(predecessor_label);

                    let src = match src {
                        Operand::VirtualRegister(src_virt) => {
                            let src_phys = intervals
                                .iter()
                                .find(|interval| {
                                    *src_virt == interval.virt_reg
                                        && interval.covers(predecessor.last_position())
                                })
                                .map(|interval| interval.phys_reg.unwrap())
                                .unwrap();
                            let src_phys = src_phys.resize(8);
                            Operand::PhysicalRegister(src_phys)
                        }
                        x => x.clone(),
                    };

                    let update = Update::Insertion(Insertion::new(
                        predecessor.last_position(),
                        Instruction::Mov(Mov::new(src, tmp.clone())),
                    ));
                    self.patching.add_update(update);
                }

                let update = Update::Insertion(Insertion::new(
                    successor.first_position() + 1usize,
                    Instruction::Mov(Mov::new(tmp.clone(), dst)),
                ));
                self.patching.add_update(update);
            }
        }
    }

    fn assign_phys_reg(&mut self, func: &mut Function) {
        log::debug!("Step 1: Assign physical registers");
        // Create lookup map: (Virtual Register) to [(Physical Register, Range)]
        let mut virt_to_phys = BTreeMap::new();
        for virt_reg in func.virtual_registers() {
            virt_to_phys.insert(virt_reg.clone(), Vec::new());
        }
        for interval in self.intervals.get(func.identifier()).unwrap().iter() {
            let virt_reg = &interval.virt_reg;
            let phys_reg: PhysicalRegister = match interval.phys_reg.as_ref() {
                Some(phys_reg) => *phys_reg,
                None => continue,
            };
            let lifetime = &interval.lifetime;
            let virt_to_phys = virt_to_phys.get_mut(&virt_reg).unwrap();
            for range in lifetime.ranges() {
                virt_to_phys.push((phys_reg, range));
            }
        }

        // Update instructions
        let function_idx = func.get_idx();
        for basic_block in func.basic_blocks_mut() {
            let basic_block_id = basic_block.get_id();
            for instruction in basic_block.instructions_mut() {
                let instruction_idx = instruction.get_idx();
                let position = Position::new(function_idx, basic_block_id, instruction_idx);

                match instruction {
                    crate::instructions::instruction::Instruction::Add(add) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = add.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            add.set_src(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = add.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            add.set_dst(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    crate::instructions::instruction::Instruction::And(and) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = and.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            and.set_src(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = and.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            and.set_dst(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    crate::instructions::instruction::Instruction::Call(call) => {
                        if let Operand::VirtualRegister(virt_reg) = call.get_target() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            call.set_target(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = call.get_dst() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            call.set_dst(Some(Operand::PhysicalRegister(phys_reg)));
                        } else if let Some(Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b)) =
                            call.get_dst()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg_a).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg_a =
                                PhysicalRegister::resize(phys_reg, virt_reg_a.size as usize);

                            let phys_regs_per_range = virt_to_phys.get(&virt_reg_b).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg_b =
                                PhysicalRegister::resize(phys_reg, virt_reg_b.size as usize);

                            call.set_dst(Some(Operand::PhysicalRegisterPair(
                                phys_reg_a, phys_reg_b,
                            )));
                        }

                        let mut parameters = Vec::with_capacity(call.get_parameters().len());
                        for parameter in call.get_parameters() {
                            if let Operand::VirtualRegister(virt_reg) = parameter {
                                let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                                let (phys_reg, _) = phys_regs_per_range
                                    .iter()
                                    .find(|(_, range)| range.contains(position))
                                    .unwrap()
                                    .clone();

                                let phys_reg =
                                    PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                                parameters.push(Operand::PhysicalRegister(phys_reg));
                            }
                        }
                        call.set_parameters(parameters.into_iter());
                    }
                    crate::instructions::instruction::Instruction::Cmp(cmp) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = cmp.get_left_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            cmp.set_left_src(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) =
                            cmp.get_right_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            cmp.set_right_src(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = cmp.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            cmp.set_dst(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    crate::instructions::instruction::Instruction::Jmp(jmp) => {
                        if let Operand::VirtualRegister(virt_reg) = jmp.get_target().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            jmp.set_target(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) =
                            jmp.get_condition().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            jmp.set_condition(Some(Operand::PhysicalRegister(phys_reg)));
                        }
                    }
                    crate::instructions::instruction::Instruction::Lea(lea) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = lea.get_src() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            lea.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = lea.get_src()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            lea.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = lea.get_index() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            lea.set_index(Some(Operand::PhysicalRegister(phys_reg)));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = lea.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            lea.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = lea.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            lea.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    crate::instructions::instruction::Instruction::Mov(mov) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = mov.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = mov.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = mov.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = mov.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    crate::instructions::instruction::Instruction::MovSx(mov) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = mov.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = mov.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = mov.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = mov.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    crate::instructions::instruction::Instruction::MovZx(mov) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = mov.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = mov.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = mov.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = mov.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    crate::instructions::instruction::Instruction::Mul(mul) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = mul.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mul.set_src(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = mul.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mul.set_dst(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    crate::instructions::instruction::Instruction::CMov(mov) => {
                        if let Operand::VirtualRegister(virt_reg) = mov.get_condition().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_condition(Operand::PhysicalRegister(phys_reg));
                        } else if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size,
                        }) = mov.get_condition().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_condition(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = mov.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = mov.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = mov.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = mov.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    crate::instructions::instruction::Instruction::Ret(ret) => {
                        match ret.get_src() {
                            None => { /* Nothing to do here ! */ }
                            Some(Operand::Immediate(_)) => { /* Nothing to do here! */ }
                            Some(Operand::VirtualRegister(virt_reg)) => {
                                let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                                let (phys_reg, _) = phys_regs_per_range
                                    .iter()
                                    .find(|(_, range)| range.contains(position))
                                    .unwrap()
                                    .clone();

                                let phys_reg =
                                    PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                                ret.set_src(Some(Operand::PhysicalRegister(phys_reg)));
                            }
                            Some(Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b)) => {
                                let phys_regs_per_range = virt_to_phys.get(&virt_reg_a).unwrap();
                                let (phys_reg_a, _) = phys_regs_per_range
                                    .iter()
                                    .find(|(_, range)| range.contains(position))
                                    .unwrap()
                                    .clone();
                                let phys_reg_a =
                                    PhysicalRegister::resize(phys_reg_a, virt_reg_a.size as usize);

                                let phys_regs_per_range = virt_to_phys.get(&virt_reg_b).unwrap();
                                let (phys_reg_b, _) = phys_regs_per_range
                                    .iter()
                                    .find(|(_, range)| range.contains(position))
                                    .unwrap()
                                    .clone();
                                let phys_reg_b =
                                    PhysicalRegister::resize(phys_reg_b, virt_reg_b.size as usize);

                                ret.set_src(Some(Operand::PhysicalRegisterPair(
                                    phys_reg_a, phys_reg_b,
                                )));
                            }
                            _ => panic!(),
                        }
                    }
                    crate::instructions::instruction::Instruction::Unreachable(_) => {
                        // Nothing to do here!
                    }
                    crate::instructions::instruction::Instruction::Sub(sub) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = sub.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            sub.set_src(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = sub.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            sub.set_dst(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    Instruction::Push(push) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = push.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            push.set_src(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    Instruction::Pop(pop) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = pop.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            pop.set_dst(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    Instruction::Shift(shift) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = shift.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            shift.set_src(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = shift.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            shift.set_dst(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    Instruction::Or(or) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = or.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            or.set_src(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = or.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            or.set_dst(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    Instruction::Xor(xor) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = xor.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            xor.set_src(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = xor.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            xor.set_dst(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    Instruction::UDiv(div) => {
                        if let Operand::VirtualRegister(virt_reg) = div.get_lower_dividend().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            div.set_lower_dividend(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_upper_dividend().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            div.set_upper_dividend(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_divisor() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            div.set_divisor(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_quotient().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            div.set_quotient(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_remainder().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            div.set_remainder(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    Instruction::SDiv(div) => {
                        if let Operand::VirtualRegister(virt_reg) = div.get_lower_dividend().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            div.set_lower_dividend(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_upper_dividend().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            div.set_upper_dividend(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_divisor() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            div.set_divisor(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_quotient().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            div.set_quotient(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_remainder().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            div.set_remainder(Operand::PhysicalRegister(phys_reg));
                        }
                    }
                    Instruction::AtomicExchange(exchange) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = exchange.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = exchange.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = exchange.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = exchange.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Operand::VirtualRegister(virt_reg) = exchange.get_target().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_target(Operand::PhysicalRegister(phys_reg));
                        } else if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size,
                        }) = exchange.get_target().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_target(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    Instruction::AtomicExchangeAdd(exchange) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = exchange.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = exchange.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = exchange.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = exchange.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Operand::VirtualRegister(virt_reg) = exchange.get_target().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_target(Operand::PhysicalRegister(phys_reg));
                        } else if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size,
                        }) = exchange.get_target().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_target(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    Instruction::AtomicExchangeSub(exchange) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = exchange.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = exchange.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = exchange.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = exchange.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Operand::VirtualRegister(virt_reg) = exchange.get_target().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_target(Operand::PhysicalRegister(phys_reg));
                        } else if let Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            size,
                        }) = exchange.get_target().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            exchange.set_target(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    Instruction::AtomicLoad(load) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = load.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            load.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = load.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            load.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = load.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            load.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = load.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            load.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    Instruction::AtomicStore(store) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = store.get_dst().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            store.set_dst(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = store.get_dst().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            store.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = store.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            store.set_src(Operand::PhysicalRegister(phys_reg));
                        } else if let Some(Operand::VirtualRegisterIndirect(
                            VirtualRegisterIndirect { virt_reg, size },
                        )) = store.get_src().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(position))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            store.set_src(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                }
            }
        }

        // Step 2: Update parameter register list
        let mut phys_regs = Vec::new();
        for (i, virt_reg) in func.virt_parameter_iter().enumerate() {
            if let Some(virt_reg) = virt_reg {
                let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                if let Some((phys_reg, _)) = phys_regs_per_range
                    .iter()
                    .min_by(|a, b| a.1.get_from().cmp(&b.1.get_from()))
                {
                    phys_regs.push((i, phys_reg));
                }
            }
        }
        for (i, phys_reg) in phys_regs.into_iter() {
            func.mark_as_phys_parameter_register(*phys_reg, i);
        }
    }

    fn remove_phis(&self, func: &mut Function) {
        log::debug!("Step 1 of PHI Removeal: Remove all phi functions");
        for basic_block in func.basic_blocks_mut() {
            basic_block.resolve_phi();
        }
    }

    fn update_lifetimes(&self, jit: &mut JITCompiler) {
        let mut lifetimes_per_function = BTreeMap::new();
        // Iterate over every function
        for function_identifier in jit.lifetimes.keys() {
            let mut lifetimes = Lifetimes::new();

            // Iterate over every interval associated with the function
            let intervals = self.intervals.get(function_identifier).unwrap();
            for interval in intervals {
                let mut lifetime = interval.lifetime.clone();
                lifetime.set_operand(Operand::PhysicalRegister(interval.phys_reg.unwrap()));
                lifetimes.add_lifetime(lifetime);
            }

            lifetimes_per_function.insert(function_identifier.clone(), lifetimes);
        }

        jit.lifetimes = lifetimes_per_function;
    }

    fn insert_spill_moves(&mut self, func: &mut Function) {
        let intervals = self.intervals.get(func.identifier()).unwrap();

        // Iterate over intervals and check for spill-slots
        for interval in intervals.iter() {
            let phys_reg = interval.phys_reg.unwrap();

            if let Some(spill_slot) = &interval.move_to_mem {
                log::debug!(
                    "Step 1 of Inserting Spill Moves: Store {} to {} after {}",
                    phys_reg,
                    spill_slot,
                    interval.max_position()
                );

                let instruction = Instruction::Mov(Mov::new(
                    Operand::PhysicalRegister(phys_reg),
                    Operand::LocalSymbol(spill_slot.clone()),
                ));
                let position = interval.max_position() + 1usize;
                let update = Update::Insertion(Insertion::new(position, instruction));

                self.patching.add_update(update);
            }

            if let Some(spill_slot) = &interval.move_from_mem {
                log::debug!(
                    "Step 2 of Inserting Spill Moves: Store {} to {} after {}",
                    spill_slot,
                    phys_reg,
                    interval.min_position()
                );

                let instruction = Instruction::Mov(Mov::new(
                    Operand::LocalSymbol(spill_slot.clone()),
                    Operand::PhysicalRegister(phys_reg),
                ));
                let position = interval.min_position();
                let update = Update::Insertion(Insertion::new(position, instruction));
                self.patching.add_update(update);
            }
        }
    }
}

impl Pass for LinearScanPass {
    fn pass_identifiers(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::RegisterAllocation,
            PassIdentifier::SSADeconstruction,
        ]
    }

    fn required_passes(&self) -> &[crate::passes::pass::PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::CFG,
            PassIdentifier::Lifetime,
        ]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        log::debug!("Perform Linear Scan Algorithm");

        // Step 1: Run Linear Scan on every function
        let mut updated_functions = Vec::new();
        while let Some(mut func) = jit.lowered_functions.pop_first() {
            // Step 1.1: Run linear scan
            log::debug!("Running Linear Scan on \"{}\"", func.identifier());
            self.linear_scan(jit, &mut func);

            // Step 1.2: Assign physical registers
            log::debug!(
                "Assign allocated physical register to \"{}\"",
                func.identifier()
            );
            self.assign_phys_reg(&mut func);

            // Step 1.3: Add movs to resolve SSA form
            log::debug!("Add movs to resolve SSA form of \"{}\"", func.identifier());
            self.resolve_ssa(jit, &mut func);

            // Step 1.4: Add movs operations
            log::debug!(
                "Insert required moves for spill operation in \"{}\"",
                func.identifier()
            );
            self.insert_spill_moves(&mut func);

            // Step 1.5: Remove all phi instructions
            log::debug!(
                "Remove all PHI functions to resolve SSA form of \"{}\"",
                func.identifier()
            );
            self.remove_phis(&mut func);

            updated_functions.push(func);
        }
        jit.lowered_functions.extend(updated_functions.into_iter());

        // Step 2: Use physical register in lifetime information
        log::debug!("Set phsycial registers in lifetime analysis");
        self.update_lifetimes(jit);

        // Step 3: Apply updates
        log::debug!("Apply updates to finialize linear scan");
        self.patching.apply_updates(jit);

        Ok(())
    }
}
