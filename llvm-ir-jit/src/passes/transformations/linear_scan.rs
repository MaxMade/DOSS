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
use alloc::collections::BTreeSet;
use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;

use crate::instructions::basic_block::BasicBlockID;
use crate::instructions::function::Function;
use crate::instructions::function::FunctionIdentifer;
use crate::instructions::instruction::Instruction;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::mov::Mov;
use crate::instructions::operand::Operand;
use crate::instructions::operand::PhysicalRegister;
use crate::instructions::operand::PhysicalRegisterIndirect;
use crate::instructions::operand::VirtualRegister;
use crate::instructions::operand::VirtualRegisterIndirect;
use crate::jit::JITCompiler;
use crate::passes::analysis::lifetime::Lifetime;
use crate::passes::analysis::lifetime::Line;
use crate::passes::analysis::lifetime::Range;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

#[derive(Debug)]
struct Insertion {
    basic_block: BasicBlockID,
    line: Line,
    instruction: Instruction,
}

impl Eq for Insertion {}

impl PartialEq for Insertion {
    fn eq(&self, other: &Self) -> bool {
        if self.basic_block == other.basic_block {
            if self.line == other.line {
                return true;
            }
        }
        false
    }
}

impl Ord for Insertion {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.basic_block.cmp(&other.basic_block) {
            Ordering::Less => Ordering::Less,
            Ordering::Greater => Ordering::Greater,
            Ordering::Equal => self.line.cmp(&other.line),
        }
    }
}

impl PartialOrd for Insertion {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.basic_block.partial_cmp(&other.basic_block) {
            Some(Ordering::Less) => Some(Ordering::Less),
            Some(Ordering::Greater) => Some(Ordering::Greater),
            Some(Ordering::Equal) => self.line.partial_cmp(&other.line),
            None => None,
        }
    }
}

impl Display for Insertion {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} @({}:{})",
            self.instruction, self.basic_block, self.line
        )
    }
}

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

#[derive(Debug)]
struct Interval {
    virt_reg: VirtualRegister,
    move_to_mem: bool,
    move_from_mem: bool,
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
            move_to_mem: false,
            move_from_mem: false,
        }
    }

    /// Get minimum covered [`Line`]
    pub fn line_min(&self) -> Line {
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

    /// Get maximum covered [`Line`]
    pub fn line_max(&self) -> Line {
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
    pub fn ends_before(&self, position: Line) -> bool {
        self.lifetime.ends_before(position)
    }

    /// Check if [`Lifetime`] covers `position`.
    pub fn covers(&self, position: Line) -> bool {
        self.lifetime.covers(position)
    }

    /// Get next intersection of two [`Lifetime`] spans (if any).
    pub fn next_intersection(&self, other: &Lifetime) -> Option<Line> {
        self.lifetime.next_intersection(other)
    }

    /// Split [`lifetime`] before `position`.
    pub fn split_before(&mut self, position: Line) -> Self {
        let lifetime = self.lifetime.split_before(position);
        Self {
            virt_reg: self.virt_reg.clone(),
            phys_reg: None,
            lifetime,
            move_to_mem: false,
            move_from_mem: false,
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

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Hint {
    line: Line,
    phys_reg: PhysicalRegister,
}

impl Hint {
    fn matches_interval(&self, interval: &Interval) -> bool {
        interval.covers(self.line)
    }

    fn matches_range(&self, range: &Range) -> bool {
        range.contains(self.line)
    }
}

/// Perform register allocation and SSA deconstruct using Linear Scan Algorithm.
#[derive(Debug)]
pub struct LinearScanPass {
    intervals: BTreeMap<FunctionIdentifer, Vec<Interval>>,
    call_locations: BTreeMap<FunctionIdentifer, BTreeSet<Line>>,
    hints: BTreeMap<FunctionIdentifer, BTreeMap<VirtualRegister, BTreeSet<Hint>>>,
    insertions: BTreeMap<FunctionIdentifer, VecDeque<Insertion>>,
}

impl LinearScanPass {
    /// Create a new instance of the linear scan pass.
    pub fn new() -> Self {
        Self {
            intervals: BTreeMap::new(),
            call_locations: BTreeMap::new(),
            hints: BTreeMap::new(),
            insertions: BTreeMap::new(),
        }
    }

    fn hints(&mut self, func: &mut Function) {
        log::debug!("Get register hints for \"{}\"", func.identifier);

        // Step 1: Get instruction-specific hints
        log::debug!("Step 1 of Hints: Get instruction-specific hints");
        let mut hints = BTreeMap::new();
        for virt_reg in func.virtual_registers() {
            hints.insert(virt_reg.clone(), BTreeSet::new());
        }

        for basic_block in func.basic_blocks() {
            for instruction in basic_block.instructions() {
                match instruction {
                    Instruction::Add(_) => { /* Nothing to do here! */ }
                    Instruction::And(_) => { /* Nothing to do here! */ }
                    Instruction::Xor(_) => { /* Nothing to do here! */ }
                    Instruction::Call(call) => {
                        const PARAMETER_REGISTER: [PhysicalRegister; 6] = [
                            PhysicalRegister::RDI,
                            PhysicalRegister::RSI,
                            PhysicalRegister::RDX,
                            PhysicalRegister::RCX,
                            PhysicalRegister::R8,
                            PhysicalRegister::R9,
                        ];
                        for (i, parameter) in call.get_parameters().enumerate() {
                            if let Operand::VirtualRegister(virt_reg) = parameter {
                                if let Some(phys_reg) = PARAMETER_REGISTER.get(i) {
                                    log::trace!(
                                        "Step 1 of Hints: Add {} -> {}",
                                        virt_reg,
                                        phys_reg
                                    );

                                    let hint = Hint {
                                        line: call.get_idx(),
                                        phys_reg: *phys_reg,
                                    };
                                    hints.get_mut(virt_reg).unwrap().insert(hint);
                                }
                            }
                        }

                        if let Some(Operand::VirtualRegister(virt_reg)) = call.get_dst() {
                            let phys_reg = PhysicalRegister::RAX;
                            log::trace!("Step 1 of Hints: Add {} -> {}", virt_reg, phys_reg);
                            let hint = Hint {
                                line: call.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&virt_reg).unwrap().insert(hint);
                        }
                    }
                    Instruction::Cmp(_) => { /* Nothing to do here! */ }
                    Instruction::Jmp(_) => { /* Nothing to do here! */ }
                    Instruction::Lea(_) => { /* Nothing to do here! */ }
                    Instruction::Mov(_) => { /* Nothing to do here! */ }
                    Instruction::MovSx(_) => { /* Nothing to do here! */ }
                    Instruction::MovZx(_) => { /* Nothing to do here! */ }
                    Instruction::Mul(_) => { /* Nothing to do here! */ }
                    Instruction::CMov(_) => { /* Nothing to do here! */ }
                    Instruction::Ret(_) => { /* Nothing to do here! */ }
                    Instruction::Sub(_) => { /* Nothing to do here! */ }
                    Instruction::Push(_) => { /* Nothing to do here! */ }
                    Instruction::Pop(_) => { /* Nothing to do here! */ }
                    Instruction::Shift(shift) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = shift.get_src() {
                            let phys_reg = PhysicalRegister::CL;
                            log::trace!("Step 1 of Hints: Add {} -> {}", virt_reg, phys_reg);
                            let hint = Hint {
                                line: shift.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&virt_reg).unwrap().insert(hint);
                        }
                    }
                    Instruction::Or(_) => { /* Nothing to do here! */ }
                    Instruction::UDiv(div) => {
                        if let Operand::VirtualRegister(lower_dividend) = div.get_lower_dividend() {
                            let phys_reg = PhysicalRegister::RAX;
                            log::trace!("Step 1 of Hints: Add {} -> {}", lower_dividend, phys_reg);
                            let hint = Hint {
                                line: div.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&lower_dividend).unwrap().insert(hint);
                        }

                        if let Operand::VirtualRegister(upper_dividend) = div.get_upper_dividend() {
                            let phys_reg = PhysicalRegister::RDX;
                            log::trace!("Step 1 of Hints: Add {} -> {}", upper_dividend, phys_reg);
                            let hint = Hint {
                                line: div.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&upper_dividend).unwrap().insert(hint);
                        }

                        if let Operand::VirtualRegister(quotient) = div.get_quotient() {
                            let phys_reg = PhysicalRegister::RAX;
                            log::trace!("Step 1 of Hints: Add {} -> {}", quotient, phys_reg);
                            let hint = Hint {
                                line: div.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&quotient).unwrap().insert(hint);
                        }

                        if let Operand::VirtualRegister(remainder) = div.get_remainder() {
                            let phys_reg = PhysicalRegister::RDX;
                            log::trace!("Step 1 of Hints: Add {} -> {}", remainder, phys_reg);
                            let hint = Hint {
                                line: div.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&remainder).unwrap().insert(hint);
                        }
                    }
                    Instruction::SDiv(div) => {
                        if let Operand::VirtualRegister(lower_dividend) = div.get_lower_dividend() {
                            let phys_reg = PhysicalRegister::RAX;
                            log::trace!("Step 1 of Hints: Add {} -> {}", lower_dividend, phys_reg);
                            let hint = Hint {
                                line: div.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&lower_dividend).unwrap().insert(hint);
                        }

                        if let Operand::VirtualRegister(upper_dividend) = div.get_upper_dividend() {
                            let phys_reg = PhysicalRegister::RDX;
                            log::trace!("Step 1 of Hints: Add {} -> {}", upper_dividend, phys_reg);
                            let hint = Hint {
                                line: div.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&upper_dividend).unwrap().insert(hint);
                        }

                        if let Operand::VirtualRegister(quotient) = div.get_quotient() {
                            let phys_reg = PhysicalRegister::RAX;
                            log::trace!("Step 1 of Hints: Add {} -> {}", quotient, phys_reg);
                            let hint = Hint {
                                line: div.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&quotient).unwrap().insert(hint);
                        }

                        if let Operand::VirtualRegister(remainder) = div.get_remainder() {
                            let phys_reg = PhysicalRegister::RDX;
                            log::trace!("Step 1 of Hints: Add {} -> {}", remainder, phys_reg);
                            let hint = Hint {
                                line: div.get_idx(),
                                phys_reg,
                            };
                            hints.get_mut(&remainder).unwrap().insert(hint);
                        }
                    }
                    Instruction::AtomicExchange(_) => { /* Nothing to do here! */ }
                    Instruction::AtomicExchangeAdd(_) => { /* Nothing to do here! */ }
                    Instruction::AtomicLoad(_) => { /* Nothing to do here! */ }
                    Instruction::AtomicStore(_) => { /* Nothing to do here! */ }
                }
            }
        }
        self.hints.insert(func.identifier.clone(), hints);
    }

    fn find_calls(&mut self, func: &mut Function) {
        let mut call_locations = BTreeSet::new();

        for basic_block in func.basic_blocks() {
            for instruction in basic_block.instructions() {
                if matches!(instruction, Instruction::Call(_)) {
                    call_locations.insert(instruction.get_idx());
                }
            }
        }

        self.call_locations
            .insert(func.identifier.clone(), call_locations);
    }

    fn linear_scan(&mut self, jit: &mut JITCompiler, func: &mut Function) {
        let hints = self.hints.get(&func.identifier).unwrap();
        let lifetimes = jit.lifetimes.get(&func.identifier).unwrap();

        // Step 1 for Linear Scan: Prepare the required sets
        log::debug!("Step 1 for Linear Scan: Prepare initial sets");

        // Unhandled intervals start after position
        let mut unhandled: VecDeque<Interval> = VecDeque::new();
        for virt_reg in func.virtual_registers() {
            let mut it = Interval::new(virt_reg.clone(), lifetimes.lifetime(virt_reg).clone());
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
            let position = current.line_min();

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
            // XXX: If a physical registers is already assigned (due to being a parameter
            // simply proceed.
            if let Some(phys_reg) = &current.phys_reg {
                log::warn!(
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
                RegisterPosition::new(PhysicalRegister::RBX, usize::MAX),
                RegisterPosition::new(PhysicalRegister::R12, usize::MAX),
                RegisterPosition::new(PhysicalRegister::R13, usize::MAX),
                RegisterPosition::new(PhysicalRegister::R14, usize::MAX),
                RegisterPosition::new(PhysicalRegister::R15, usize::MAX),
                // Scratch registers
                RegisterPosition::new(PhysicalRegister::RAX, usize::MAX),
                RegisterPosition::new(PhysicalRegister::R10, usize::MAX),
                RegisterPosition::new(PhysicalRegister::R11, usize::MAX),
                RegisterPosition::new(PhysicalRegister::RDI, usize::MAX), // Parameter 0
                RegisterPosition::new(PhysicalRegister::RSI, usize::MAX), // Parameter 1
                RegisterPosition::new(PhysicalRegister::RDX, usize::MAX), // Parameter 2
                RegisterPosition::new(PhysicalRegister::RCX, usize::MAX), // Parameter 3
                RegisterPosition::new(PhysicalRegister::R8, usize::MAX),  // Parameter 4
                RegisterPosition::new(PhysicalRegister::R9, usize::MAX),  // Parameter 5
            ];

            // Step 3.2 for Linear Scan: If a register is already assigned to an active interval, it must be
            // excluded from the allocation decision. This is represented by a free-until-position of 0.
            for it in active.iter() {
                if let Some(phys_reg) = it.phys_reg {
                    if let Some(pos) = free_until_pos
                        .iter_mut()
                        .find(|pos| pos.phys_reg == phys_reg)
                    {
                        let prev_line = pos.line;
                        pos.line = 0;
                        log::trace!("Step 3.2 for Linear Scan: Lower priority of {} for allocation: {:#x} -> {:#x} (due to being within active set)", phys_reg, prev_line, 0);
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
                            let prev_line = pos.line;
                            pos.line = intersection;
                            log::trace!("Step 3.3 for Linear Scan: Lower priority of {} for allocation: {:#x} -> {:#x} (due to being within inactive set)", phys_reg, prev_line, intersection);
                        }
                    }
                }
            }

            let mut hint_reg = None;
            for hint in hints.get(&current.virt_reg).unwrap().iter() {
                if hint.matches_interval(&current) {
                    hint_reg = Some(hint.phys_reg);
                    break;
                }
            }

            let (reg, hint) = match hint_reg {
                None => {
                    let reg = free_until_pos.iter().max().unwrap();
                    (reg, false)
                }
                Some(hint_reg) => {
                    let reg = free_until_pos
                        .iter()
                        .find(|pos| PhysicalRegister::in_group(pos.phys_reg, hint_reg))
                        .unwrap();
                    (reg, true)
                }
            };

            if reg.line == 0 && !hint {
                log::trace!(
                    "Step 3.4.1 for Linear Scan: No physical registers available for {} in line {}",
                    current.virt_reg,
                    position
                );

                let mut next_use_pos = vec![
                    (
                        RegisterPosition::new(PhysicalRegister::RAX, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RBX, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RCX, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RDI, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RDX, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::RSI, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R8, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R9, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R10, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R11, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R12, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R13, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R14, usize::MAX),
                        None,
                    ),
                    (
                        RegisterPosition::new(PhysicalRegister::R15, usize::MAX),
                        None,
                    ),
                ];

                // Set next use pos of each register accordingly to next use by active set
                for it in active.iter() {
                    let phys_reg = it.phys_reg.unwrap();

                    log::error!("{} & {}", current, it);
                    let next_use_after_current = it
                        .lifetime
                        .accesses()
                        .iter()
                        .filter(|access| **access >= current.line_min())
                        .min()
                        .unwrap();

                    let (pos, interval) = next_use_pos
                        .iter_mut()
                        .find(|(pos, _)| pos.phys_reg == phys_reg)
                        .unwrap();

                    pos.line = *next_use_after_current;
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
                                .filter(|access| **access >= current.line_min())
                                .min()
                                .unwrap();

                            let (pos, interval) = next_use_pos
                                .iter_mut()
                                .find(|(pos, _)| pos.phys_reg == phys_reg)
                                .unwrap();

                            pos.line = *next_use_after_current;
                            *interval = Some(it);
                        }
                    }
                }

                // Choose register based on hightest next_use_pos
                next_use_pos.sort_by(|(a, _), (b, _)| a.line.cmp(&b.line));
                let (pos, it) = next_use_pos.last().unwrap();
                let phys_reg = pos.phys_reg;
                let it = it.unwrap();

                // Split interval
                if let Some((idx, _)) = active.iter().enumerate().find(|(_, active)| *active == it)
                {
                    log::trace!(
                        "Step 3.4.1.1 for Linear Scan: Split interval {} at {}",
                        it,
                        current.line_min()
                    );
                    let mut it_first = active.remove(idx).unwrap();
                    let mut it_second = it_first.split_before(current.line_min());

                    it_first.move_to_mem = true;
                    it_second.move_from_mem = true;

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
                        current.line_min()
                    );
                    let mut it_first = inactive.remove(idx).unwrap();
                    let mut it_second = it_first.split_before(current.line_min());

                    it_first.move_to_mem = true;
                    it_second.move_from_mem = true;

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
            } else if reg.line == 0 && hint {
                log::trace!(
                    "Step 3.4.2 for Linear Scan: Unavailable {} for {} in line {}",
                    reg.phys_reg,
                    current.virt_reg,
                    position
                );
                let phys_reg = reg.phys_reg;

                if let Some((idx, it)) = active
                    .iter()
                    .enumerate()
                    .find(|(_, active)| active.phys_reg.unwrap() == phys_reg)
                {
                    log::trace!(
                        "Step 3.4.2.1 for Linear Scan: Split interval {} at {}",
                        it,
                        current.line_min()
                    );
                    let mut it_first = active.remove(idx).unwrap();
                    let mut it_second = it_first.split_before(current.line_min());

                    it_first.move_to_mem = true;
                    it_second.move_from_mem = true;

                    unhandled.push_back(it_first);
                    unhandled.push_back(it_second);
                    unhandled.make_contiguous().sort();

                    current.phys_reg = Some(phys_reg);

                    log::trace!(
                        "Step 3.4.2.2 for Linear Scan: Physical registers {} for {} in line {}",
                        reg.phys_reg,
                        current.virt_reg,
                        position
                    );
                } else if let Some((idx, it)) = inactive
                    .iter()
                    .enumerate()
                    .find(|(_, inactive)| inactive.phys_reg.unwrap() == phys_reg)
                {
                    log::trace!(
                        "Step 3.4.2.1 for Linear Scan: Split interval {} at {}",
                        it,
                        current.line_min()
                    );
                    let mut it_first = inactive.remove(idx).unwrap();
                    let mut it_second = it_first.split_before(current.line_min());

                    it_first.move_to_mem = true;
                    it_second.move_from_mem = true;

                    unhandled.push_back(it_first);
                    unhandled.push_back(it_second);
                    unhandled.make_contiguous().sort();

                    current.phys_reg = Some(phys_reg);

                    log::trace!(
                        "Step 3.4.2.2 for Linear Scan: Physical registers {} for {} in line {}",
                        reg.phys_reg,
                        current.virt_reg,
                        position
                    );
                } else {
                    panic!();
                }
            } else if current.line_max() < reg.line {
                log::trace!(
                    "Step 3.4.3 for Linear Scan: Physical registers {} for {} in line {}",
                    reg.phys_reg,
                    current.virt_reg,
                    position
                );

                current.phys_reg = Some(reg.phys_reg);
            } else {
                log::trace!(
                    "Step 3.4.4 for Linear Scan: Physical registers {} available for first part of interval for {} in line {}",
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
        self.intervals.insert(func.identifier.clone(), intervals);
    }

    #[allow(unused_labels)]
    fn resolve_ssa(&mut self, jit: &mut JITCompiler, func: &mut Function) {
        let _ = jit;

        // Collect size/alignment information for each PHI destination operand
        let mut size_alignment_regs = Vec::new();
        for basic_block in func.basic_blocks() {
            for phi in basic_block.phi() {
                let dst = match phi.get_dst().unwrap() {
                    Operand::VirtualRegister(reg) => reg,
                    _ => panic!(),
                };

                let tmp = (dst.size, dst.size);
                size_alignment_regs.push(tmp);
            }
        }

        // Allocate a new temporary value for each PHI destination operand
        let mut tmps = Vec::new();
        for (size, alignment) in size_alignment_regs {
            let tmp = func.allocate_symbol(size, alignment);
            tmps.push(tmp);
        }
        tmps.reverse();

        // Iterate over all basic blocks and consider them as a potential successor
        let mut insertions = Vec::new();
        let intervals = self.intervals.get(&func.identifier).unwrap();
        for successor in func.basic_blocks() {
            // Iterate over every PHI function associated with successor
            for phi in successor.phi() {
                let dst = phi.get_dst().unwrap();
                let dst_virt = match dst {
                    Operand::VirtualRegister(reg) => reg,
                    _ => panic!(),
                };
                let dst_phys = intervals
                    .iter()
                    .find(|interval| {
                        dst_virt == interval.virt_reg && interval.covers(successor.first_line())
                    })
                    .map(|interval| interval.phys_reg.unwrap())
                    .unwrap();
                let dst_phys = dst_phys.resize(dst_virt.size as usize);

                let tmp = tmps.pop().unwrap();

                for (predecessor_label, src) in phi.get_srcs() {
                    let predecessor = func.basic_block_by_label(predecessor_label);

                    let src = match src {
                        Operand::VirtualRegister(src_virt) => {
                            let src_phys = intervals
                                .iter()
                                .find(|interval| {
                                    *src_virt == interval.virt_reg
                                        && interval.covers(predecessor.last_line())
                                })
                                .map(|interval| interval.phys_reg.unwrap())
                                .unwrap();
                            let src_phys = src_phys.resize(src_virt.size as usize);
                            Operand::PhysicalRegister(src_phys)
                        }
                        x => x.clone(),
                    };

                    let insertion = Insertion {
                        basic_block: predecessor.get_id(),
                        line: predecessor.last_line(),
                        instruction: Instruction::Mov(Mov::new(
                            src,
                            Operand::LocalSymbol(tmp.clone()),
                        )),
                    };
                    insertions.push(insertion);
                }

                let insertion = Insertion {
                    basic_block: successor.get_id(),
                    line: successor.first_line() + 1,
                    instruction: Instruction::Mov(Mov::new(
                        Operand::LocalSymbol(tmp.clone()),
                        Operand::PhysicalRegister(dst_phys),
                    )),
                };
                insertions.push(insertion);
            }
        }

        match self.insertions.get_mut(&func.identifier) {
            Some(i) => {
                i.extend(insertions.into_iter());
            }
            None => {
                let insertions = VecDeque::from(insertions);
                self.insertions.insert(func.identifier.clone(), insertions);
            }
        };
    }

    fn assign_phys_reg(&mut self, func: &mut Function) {
        let hints = self.hints.get(&func.identifier).unwrap();

        log::debug!("Step 1: Assign physical registers");
        // Create lookup map: (Virtual Register) to [(Physical Register, Range)]
        let mut virt_to_phys = BTreeMap::new();
        for virt_reg in func.virtual_registers() {
            virt_to_phys.insert(virt_reg.clone(), Vec::new());
        }
        for interval in self.intervals.get(&func.identifier).unwrap().iter() {
            let virt_reg = &interval.virt_reg;
            let phys_reg: PhysicalRegister = match interval.phys_reg.as_ref() {
                Some(phys_reg) => *phys_reg,
                None => continue,
            };
            let lifetime = &interval.lifetime;
            let virt_to_phys = virt_to_phys.get_mut(&virt_reg).unwrap();
            for range in lifetime.ranges() {
                // Consider register hints
                let phys_reg = match hints
                    .get(virt_reg)
                    .unwrap()
                    .iter()
                    .find(|hint| hint.matches_range(&range))
                {
                    Some(hint) => {
                        assert!(PhysicalRegister::in_group(phys_reg, hint.phys_reg));
                        hint.phys_reg
                    }
                    None => phys_reg,
                };
                virt_to_phys.push((phys_reg, range));
            }
        }

        // Update instructions
        for basic_block in func.basic_blocks_mut() {
            for instruction in basic_block.instructions_mut() {
                let line = instruction.get_idx();

                match instruction {
                    crate::instructions::instruction::Instruction::Add(add) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = add.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            call.set_target(Operand::PhysicalRegister(phys_reg));
                        }

                        let mut parameters = Vec::with_capacity(call.get_parameters().len());
                        for parameter in call.get_parameters() {
                            if let Operand::VirtualRegister(virt_reg) = parameter {
                                let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                                let (phys_reg, _) = phys_regs_per_range
                                    .iter()
                                    .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
                                .unwrap()
                                .clone();

                            let phys_reg =
                                PhysicalRegister::resize(phys_reg, virt_reg.size as usize);
                            mov.set_dst(Operand::PhysicalRegisterIndirect(
                                PhysicalRegisterIndirect { phys_reg, size },
                            ));
                        }
                    }
                    crate::instructions::instruction::Instruction::Ret(_) => {
                        // Nothing to do here!
                    }
                    crate::instructions::instruction::Instruction::Sub(sub) => {
                        if let Some(Operand::VirtualRegister(virt_reg)) = sub.get_src().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
                                .unwrap()
                                .clone();

                            div.set_lower_dividend(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_upper_dividend().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(line))
                                .unwrap()
                                .clone();

                            div.set_upper_dividend(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_divisor() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
                                .unwrap()
                                .clone();

                            div.set_quotient(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_remainder().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
                                .unwrap()
                                .clone();

                            div.set_lower_dividend(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_upper_dividend().clone()
                        {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(line))
                                .unwrap()
                                .clone();

                            div.set_upper_dividend(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_divisor() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(line))
                                .unwrap()
                                .clone();

                            div.set_divisor(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_quotient().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(line))
                                .unwrap()
                                .clone();

                            div.set_quotient(Operand::PhysicalRegister(phys_reg));
                        }

                        if let Operand::VirtualRegister(virt_reg) = div.get_remainder().clone() {
                            let phys_regs_per_range = virt_to_phys.get(&virt_reg).unwrap();
                            let (phys_reg, _) = phys_regs_per_range
                                .iter()
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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
                                .find(|(_, range)| range.contains(line))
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

    fn save_restore_callee_reg(&mut self, func: &mut Function) {
        // Skip routine for leaf functions!
        if !func.basic_blocks().any(|bb| {
            bb.instructions()
                .any(|instr| matches!(instr, Instruction::Call(_)))
        }) {
            log::trace!(
                "Function \"{}\" is leaf, skipping saving/restoring of callee-saved registers",
                func.identifier
            );
            return;
        }

        let insertions = match self.insertions.get_mut(&func.identifier) {
            Some(insertions) => insertions,
            None => {
                let insertions = VecDeque::new();
                self.insertions.insert(func.identifier.clone(), insertions);
                self.insertions.get_mut(&func.identifier).unwrap()
            }
        };

        let mut used_callee_reg = BTreeSet::new();
        for interval in self.intervals.get(&func.identifier).unwrap().iter() {
            if let Some(phys_reg) = interval.phys_reg {
                // Skip any non callee-saved registers
                if !phys_reg.is_callee_saved() {
                    continue;
                }

                let phys_reg = PhysicalRegister::resize(phys_reg, 8);
                used_callee_reg.insert(phys_reg);
            }
        }

        for phys_reg in used_callee_reg {
            log::debug!(
                "Step 1 for Save/restore routine: Add routines handling {} for function \"{}\"",
                phys_reg,
                func.identifier
            );

            let symbol = Operand::LocalSymbol(func.allocate_symbol(8, 8));
            let phys_reg = Operand::PhysicalRegister(phys_reg);
            let saving_mov = Instruction::Mov(Mov::new(phys_reg.clone(), symbol.clone()));
            let restoring_mov = Instruction::Mov(Mov::new(symbol, phys_reg));

            // Add save routine for function entry
            if let Some(basic_block) = func.regular_basic_blocks_mut().next() {
                let line = basic_block.first_line() + 1;
                let insertion = Insertion {
                    basic_block: basic_block.get_id(),
                    line,
                    instruction: saving_mov,
                };
                insertions.push_back(insertion);
            }

            // Add restore routine for each function exit
            for basic_block in func.regular_basic_blocks_mut() {
                if let Some(Instruction::Ret(ret)) = basic_block.instructions().last() {
                    let line = ret.get_idx();
                    let insertion = Insertion {
                        basic_block: basic_block.get_id(),
                        line,
                        instruction: restoring_mov.clone(),
                    };
                    insertions.push_back(insertion);
                }
            }
        }
    }

    fn save_restore_caller_reg(&mut self, func: &mut Function) {
        let intervals = self.intervals.get(&func.identifier).unwrap();
        let call_locations = self.call_locations.get(&func.identifier).unwrap();

        let insertions = match self.insertions.get_mut(&func.identifier) {
            Some(insertions) => insertions,
            None => {
                let insertions = VecDeque::new();
                self.insertions.insert(func.identifier.clone(), insertions);
                self.insertions.get_mut(&func.identifier).unwrap()
            }
        };

        for call_location in call_locations {
            for interval in intervals {
                let phys_reg = interval.phys_reg.unwrap();

                if !phys_reg.is_caller_saved() {
                    continue;
                }

                if !(interval.line_min() < *call_location && *call_location < interval.line_max()) {
                    continue;
                }

                log::debug!(
                    "Step 2 for Save/restore routine: Add routines handling {} for function \"{}\"",
                    phys_reg,
                    func.identifier
                );

                let symbol = Operand::LocalSymbol(func.allocate_symbol(8, 8));
                let phys_reg = Operand::PhysicalRegister(phys_reg);
                let saving_mov = Instruction::Mov(Mov::new(phys_reg.clone(), symbol.clone()));
                let restoring_mov = Instruction::Mov(Mov::new(symbol, phys_reg));

                let basic_block = func.basic_block_by_line(*call_location);

                let insertion = Insertion {
                    basic_block: basic_block.get_id(),
                    line: *call_location,
                    instruction: saving_mov,
                };
                insertions.push_back(insertion);

                let insertion = Insertion {
                    basic_block: basic_block.get_id(),
                    line: *call_location + 1,
                    instruction: restoring_mov,
                };
                insertions.push_back(insertion);
            }
        }
    }

    fn insert_spill_moves(&mut self, func: &mut Function) {
        let intervals = self.intervals.get(&func.identifier).unwrap();
        let insertions = match self.insertions.get_mut(&func.identifier) {
            Some(insertions) => insertions,
            None => {
                let insertions = VecDeque::new();
                self.insertions.insert(func.identifier.clone(), insertions);
                self.insertions.get_mut(&func.identifier).unwrap()
            }
        };

        // Iterate over intervals and check for spill-slots
        let mut spill_slots = BTreeMap::new();
        for interval in intervals.iter() {
            // Skip every
            if !interval.move_to_mem && !interval.move_from_mem {
                continue;
            }
            let virt_reg = &interval.virt_reg;
            let phys_reg = interval.phys_reg.unwrap();

            // Get spill slot
            let spill_slot = match spill_slots.get(&virt_reg) {
                Some(spill_slot) => spill_slot,
                None => {
                    // Allocate fresh spill slot
                    let spill_slot = func.allocate_symbol(8, 8);
                    spill_slots.insert(virt_reg, spill_slot);
                    spill_slots.get(&virt_reg).unwrap()
                }
            };

            if interval.move_to_mem {
                log::debug!(
                    "Step 1 of Inserting Spill Moves: Store {} to {} after {}",
                    phys_reg,
                    spill_slot,
                    interval.line_max()
                );

                let instruction = Instruction::Mov(Mov::new(
                    Operand::PhysicalRegister(phys_reg),
                    Operand::LocalSymbol(spill_slot.clone()),
                ));
                let line = interval.line_max() + 1;
                let basic_block = func.basic_block_by_line(line).get_id();

                let insertion = Insertion {
                    basic_block,
                    line,
                    instruction,
                };

                insertions.push_back(insertion);
            }

            if interval.move_from_mem {
                log::debug!(
                    "Step 2 of Inserting Spill Moves: Store {} to {} after {}",
                    phys_reg,
                    spill_slot,
                    interval.line_min()
                );

                let instruction = Instruction::Mov(Mov::new(
                    Operand::LocalSymbol(spill_slot.clone()),
                    Operand::PhysicalRegister(phys_reg),
                ));
                let line = interval.line_min();
                let basic_block = func.basic_block_by_line(line).get_id();

                let insertion = Insertion {
                    basic_block,
                    line,
                    instruction,
                };

                insertions.push_back(insertion);
            }
        }
    }

    fn apply_movs(&mut self, func: &mut Function) {
        let mut insertions = match self.insertions.remove(&func.identifier) {
            Some(insertions) => insertions,
            None => return,
        };
        insertions.make_contiguous().sort();

        // Step 1: Update lines based on position in mappings array
        log::debug!("Step 1 of MOV insertions: Correct lines of each individual update");
        let num_insertions = insertions.len();
        let mut outer_loop_idx = 0;
        while outer_loop_idx < num_insertions {
            let curr_basic_block = insertions[outer_loop_idx].basic_block;

            let mut offset = 1;
            let mut inner_loop_idx = outer_loop_idx + 1;
            while inner_loop_idx < num_insertions {
                let next_basic_block = insertions[inner_loop_idx].basic_block;
                if curr_basic_block == next_basic_block {
                    insertions[inner_loop_idx].line += offset;
                    offset += 1;
                } else {
                    break;
                }

                inner_loop_idx += 1;
                outer_loop_idx += 1;
            }

            outer_loop_idx += 1;
        }

        // Step 2: Insert `mov`s
        log::debug!("Step 2 of MOV Insertion: Insert mov instructions");
        for (i, insertion) in insertions.into_iter().enumerate() {
            log::trace!("Step 2.{} of MOV Insertion: Insert {}", i, insertion);
            let basic_block = func.basic_block_by_id_mut(insertion.basic_block);
            basic_block.insert_instruction(insertion.line, insertion.instruction);
            basic_block.update_line_numbers();
        }
    }

    fn remove_phis(&self, func: &mut Function) {
        log::debug!("Step 1 of PHI Removeal: Remove all phi functions");
        for basic_block in func.basic_blocks_mut() {
            basic_block.resolve_phi();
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

    fn requires_invalidation(&self) -> bool {
        true
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        log::debug!("Perform Linear Scan Algorithm");

        let mut updated_functions = Vec::new();
        while let Some(mut func) = jit.lowered_functions.pop_first() {
            // Step 0: Reset state
            *self = LinearScanPass::new();

            // Step 1: Get register hints
            log::debug!("Get register hints for \"{}\"", func.identifier);
            self.hints(&mut func);

            // Step 2: Identify all call statements
            log::debug!("Find call statements for \"{}\"", func.identifier);
            self.find_calls(&mut func);

            // Step 3: Run linear scan
            log::debug!("Running Linear Scan on \"{}\"", func.identifier);
            self.linear_scan(jit, &mut func);

            // Step 4: Assign physical registers
            log::debug!(
                "Assign allocated physical register to \"{}\"",
                func.identifier
            );
            self.assign_phys_reg(&mut func);

            // Step 5: Add movs to resolve SSA form
            log::debug!("Add mov to resolve SSA form of \"{}\"", func.identifier);
            self.resolve_ssa(jit, &mut func);

            // Step 6: Add save/restore routine for callee-saved registers
            log::debug!(
                "Add save/restore routine for callee-saved registers of \"{}\"",
                func.identifier
            );
            self.save_restore_callee_reg(&mut func);

            // Step 6: Add save/restore routine for caller_saved registers
            log::debug!(
                "Add save/restore routine for caller_saved registers of \"{}\"",
                func.identifier
            );
            self.save_restore_caller_reg(&mut func);

            // Step 7: Add movs operations
            log::debug!(
                "Insert required moves for spill operation in \"{}\"",
                func.identifier
            );
            self.insert_spill_moves(&mut func);

            // Step 8: Apply mov insertions
            log::debug!("Apply mov insertions for \"{}\"", func.identifier);
            self.apply_movs(&mut func);

            // Step 9: Remove all phi instructions
            self.remove_phis(&mut func);

            // Mark function as processed
            updated_functions.push(func);
        }

        // Re-add function to JIT
        jit.lowered_functions.extend(updated_functions.into_iter());

        Ok(())
    }
}
