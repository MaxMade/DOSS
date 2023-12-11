//! Perform register allocation and SSA deconstruct using Linear Scan Algorithm.
//!
//! For more information, see:
//! - Wimmer et al. "Optimized Interval Splitting in a Linear Scan Register Allocator"
//! - Wimmer et al. "Linear Scan Register Allocation on SSA Form"

use core::cmp::Ordering;
use core::fmt::Display;

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use crate::instructions::operand::PhysicalRegister;
use crate::instructions::operand::VirtualRegister;
use crate::jit::JITCompiler;
use crate::passes::analysis::lifetime::Line;
use crate::passes::analysis::lifetime::Range;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

#[derive(Debug, Eq, PartialEq)]
struct RegisterPosition {
    phys_reg: PhysicalRegister,
    line: Line,
}

impl RegisterPosition {
    fn new(phys_reg: PhysicalRegister, line: Line) -> Self {
        Self { phys_reg, line }
    }
}

impl Display for RegisterPosition {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}[{}]", self.phys_reg, self.line)
    }
}

impl PartialOrd for RegisterPosition {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.line.partial_cmp(&other.line) {
            Some(Ordering::Equal) => self.phys_reg.partial_cmp(&other.phys_reg),
            Some(ordering) => Some(ordering),
            None => None,
        }
    }
}

impl Ord for RegisterPosition {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.line.cmp(&other.line) {
            Ordering::Equal => self.phys_reg.cmp(&other.phys_reg),
            ordering => ordering,
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Interval {
    virt_reg: VirtualRegister,
    phys_reg: Option<PhysicalRegister>,
    ranges: BTreeSet<Range>,
}

impl Interval {
    fn new<Iter: Iterator<Item = Range>>(virt_reg: VirtualRegister, ranges: Iter) -> Self {
        Self {
            virt_reg,
            phys_reg: None,
            ranges: BTreeSet::from_iter(ranges),
        }
    }

    fn contains_line(&self, line: Line) -> bool {
        for range in self.ranges.iter() {
            if range.contains(line) {
                return true;
            }
        }

        return false;
    }

    fn line_min(&self) -> Line {
        self.ranges.first().unwrap().from
    }

    fn line_max(&self) -> Line {
        self.ranges.first().unwrap().from
    }
}

impl Display for Interval {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let ranges = self
            .ranges
            .iter()
            .map(|range| format!("{}:{}", range.from, range.to))
            .collect::<Vec<_>>()
            .join(", ");

        if let Some(phys_register) = self.phys_reg {
            write!(f, "{}/{}[{}]", self.virt_reg, phys_register, ranges,)
        } else {
            write!(f, "{}[{}]", self.virt_reg, ranges)
        }
    }
}

impl PartialOrd for Interval {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let self_first = self.ranges.first().unwrap();
        let other_first = other.ranges.first().unwrap();
        match self_first.partial_cmp(&other_first) {
            Some(Ordering::Equal) => self.virt_reg.partial_cmp(&other.virt_reg),
            Some(ordering) => Some(ordering),
            None => None,
        }
    }
}

impl Ord for Interval {
    fn cmp(&self, other: &Self) -> Ordering {
        let self_first = self.ranges.first().unwrap();
        let other_first = other.ranges.first().unwrap();
        match self_first.cmp(&other_first) {
            Ordering::Equal => self.virt_reg.cmp(&other.virt_reg),
            ordering => ordering,
        }
    }
}

/// Perform register allocation and SSA deconstruct using Linear Scan Algorithm.
#[derive(Debug)]
pub struct LinearScanPass {}

impl LinearScanPass {
    /// Create a new instance of the linear scan pass.
    pub fn new() -> Self {
        Self {}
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
        &[PassIdentifier::Lowering, PassIdentifier::Lifetime]
    }

    fn requires_invalidation(&self) -> bool {
        true
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        log::debug!("Perform Linear Scan Algorithm");
        for func in jit.lowered_functions.iter() {
            log::debug!("Running Linear Scan on \"{}\"", func.identifier);

            let lifetimes = jit.lifetimes.get(&func.identifier).unwrap();

            // Step 1: Prepare the required sets
            log::debug!("Step 1: Prepare initial sets");

            // Unhandled intervals start after position
            let mut unhandled: BTreeSet<Interval> = BTreeSet::new();
            for virt_reg in func.virtual_registers() {
                let mut it = Interval::new(
                    virt_reg.clone(),
                    lifetimes.life_times(virt_reg.clone()).cloned(),
                );
                if let Some(pos) = func.get_pos_of_parameter(virt_reg.clone()) {
                    let parameter_phys_regs = [
                        PhysicalRegister::RDI,
                        PhysicalRegister::RSI,
                        PhysicalRegister::RDX,
                        PhysicalRegister::RCX,
                        PhysicalRegister::R8,
                        PhysicalRegister::R9,
                    ];
                    it.phys_reg = parameter_phys_regs.get(pos).copied();
                }

                log::trace!("Step 1: Adding {} to unhandled set", it);
                unhandled.insert(it);
            }

            // Active intervals cover position and have a physical register assigned.
            let mut active: BTreeSet<Interval> = BTreeSet::new();

            // Inactive intervals start before and end after position but do not cover it because of a lifetime hole.
            let mut inactive: BTreeSet<Interval> = BTreeSet::new();

            // Handled intervals end before position or are spilled to memory.
            let mut handled: BTreeSet<Interval> = BTreeSet::new();

            // Step 2: Iterate over all unhandled intervals
            log::debug!("Step 2: Iterate over all unhandled intervals");
            while let Some(mut current) = unhandled.pop_first() {
                log::trace!("Step 2: Handling interval {}", current);
                let position = current.line_min();

                // Step 2.1: Check for intervals in active that are handled or inactive:
                log::debug!("Step 2.1: Check for active intervals which are handled or inactive");
                let mut updated_active = BTreeSet::new();
                while let Some(interval) = active.pop_first() {
                    // Step 2.1.1: If an interval within active ends before the current position, move
                    // it to handled.
                    if interval.line_max() < position {
                        log::trace!("Step 2.1.1: Move {} to handled set", interval);
                        handled.insert(interval);

                    // Step 2.1.2:  If an interval within active does not cover the current position, move it to
                    // inactive.
                    } else if !interval.contains_line(position) {
                        log::trace!("Step 2.1.1: Move {} to inactive set", interval);
                        inactive.insert(interval);

                    // Step 2.1.3: Otherwise, re-add it to the active set
                    } else {
                        updated_active.insert(interval);
                    }
                }
                active = updated_active;

                // Step 2.2: Check for intervals in inactive that are handled or active:
                log::debug!("Step 2.2: Check for inactive intervals which are handled or active");
                let mut updated_inactive = BTreeSet::new();
                while let Some(interval) = inactive.pop_first() {
                    // Step 2.2.1: If an interval within inactive ends before the current position, move
                    // it to handled.
                    if interval.line_max() < position {
                        log::trace!("Step 2.2.1: Move {} to handled set", interval);
                        handled.insert(interval);

                    // Step 2.2.2:  If an interval within inactive covers the current position, move it to
                    // active.
                    } else if interval.contains_line(position) {
                        log::trace!("Step 2.2.1: Move {} to active set", interval);
                        active.insert(interval);

                    // Step 2.2.3: Otherwise, re-add it to the active set
                    } else {
                        updated_inactive.insert(interval);
                    }
                }
                inactive = updated_inactive;

                // Step 3: Try to allocate free register
                log::debug!("Step 3: Try to allocate free register");
                // XXX: If a physical registers is already assigned (due to being a parameter
                // simply proceed.
                if let Some(phys_reg) = current.phys_reg {
                    log::warn!(
                        "Step 3: Physical register {} for {} already assigned!",
                        phys_reg,
                        current.virt_reg
                    );

                    // Step 4: Add current to active set
                    log::debug!("Step 4: Re-add {} to active set", current);
                    active.insert(current);
                    continue;
                }

                // Step 3.1: Calculate free-until-position of each physical register
                //
                // IMPORTANT: The order of the `free_until_pos` is determined by the
                // calling convention: Flags register first, preserved registers second and scratch registers last!
                let mut free_until_pos = vec![
                    // Flags register
                    RegisterPosition::new(PhysicalRegister::RFLAGS, usize::MAX),
                    // Preserved registers
                    RegisterPosition::new(PhysicalRegister::RBX, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::R12, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::R13, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::R14, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::R15, usize::MAX),
                    // Scratch registers
                    RegisterPosition::new(PhysicalRegister::RAX, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::RDI, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::RSI, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::RDX, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::RCX, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::R8, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::R9, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::R10, usize::MAX),
                    RegisterPosition::new(PhysicalRegister::R11, usize::MAX),
                ];

                // Step 3.2: If a register is already assigned to an active interval, it must be
                // excluded from the allocation decision. This is represented by a free-until-position of 0.
                for it in active.iter() {
                    if let Some(phys_reg) = it.phys_reg {
                        if let Some(pos) = free_until_pos
                            .iter_mut()
                            .find(|pos| pos.phys_reg == phys_reg)
                        {
                            let prev_line = pos.line;
                            pos.line = 0;
                            log::trace!("Step 3.2: Lower priority of {} for allocation: {:#x} -> {:#x} (due to being within active set)", phys_reg, prev_line, 0);
                        }
                    }
                }

                // Step 3.3: For inactive intervals, the free-until-position is set to the next intersection
                // with current because the register is not available after this position
                for it in inactive.iter() {
                    if let Some(phys_reg) = it.phys_reg {
                        let mut intersection = None;
                        'intersection_outer: for x in it.ranges.iter() {
                            for y in current.ranges.iter() {
                                let from = Line::max(x.from, y.from);
                                let to = Line::min(x.to, y.to);
                                if from <= to {
                                    intersection = Some(from);
                                    break 'intersection_outer;
                                }
                            }
                        }

                        if let Some(intersection) = intersection {
                            if let Some(pos) = free_until_pos
                                .iter_mut()
                                .find(|pos| pos.phys_reg == phys_reg)
                            {
                                let prev_line = pos.line;
                                pos.line = intersection;
                                log::trace!("Step 3.3: Lower priority of {} for allocation: {:#x} -> {:#x} (due to being within inactive set)", phys_reg, prev_line, intersection);
                            }
                        }
                    }
                }

                // Step 3.4: The register with the highest free-until-position is searched and used for allocation.
                let reg = match func.is_flag_register(current.virt_reg.clone()) {
                    true => &free_until_pos[0],
                    false => free_until_pos.iter().skip(1).max().unwrap(),
                };

                if reg.line == 0 {
                    log::trace!(
                        "Step 3.4.1: No physical registers available for {} in line {}",
                        current.virt_reg,
                        position
                    );

                    todo!("TODO: Implement register spilling");
                } else if current.line_max() < reg.line {
                    log::trace!(
                        "Step 3.4.2: Physical registers {} for {} in line {}",
                        reg.phys_reg,
                        current.virt_reg,
                        position
                    );

                    current.phys_reg = Some(reg.phys_reg.clone());
                } else {
                    log::trace!(
                        "Step 3.4.3: Physical registers {} available for first part of interval for {} in line {}",
                        reg.phys_reg,
                        current.virt_reg,
                        position
                    );

                    todo!("TODO: Implement Interval splitting");
                }

                // Step 4: Add current to active set
                log::debug!("Step 4: Re-add {} to active set", current);
                active.insert(current);
            }
        }

        todo!();
    }
}
