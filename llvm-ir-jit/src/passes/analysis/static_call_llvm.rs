//! Analysis pass to identify potential static calls.

use core::fmt::Display;

use crate::arch::arch;
use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;
use crate::compiler::symbol::SymbolType;
use crate::compiler::symbol::TemporarySymbol;

use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_set::BTreeSet;
use alloc::collections::linked_list::LinkedList;

use alloc::vec::Vec;
use llvm_ir_parser::bitcode::basic_block::BasicBlockID;
use llvm_ir_parser::bitcode::constant::Constant;
use llvm_ir_parser::bitcode::function::FunctionRef;
use llvm_ir_parser::bitcode::instructions::instruction::HasDestinationOperand;
use llvm_ir_parser::bitcode::instructions::instruction::Instruction;
use llvm_ir_parser::bitcode::instructions::instruction::InstructionRef;
use llvm_ir_parser::bitcode::instructions::instruction::UnaryInstruction;
use llvm_ir_parser::bitcode::local_variable::LocalVariableRef;
use llvm_ir_parser::bitcode::operand::Operand;
use llvm_ir_parser::bitcode::program_counter::ProgramCounter;
use llvm_ir_parser::bitcode::program_counter::PC;
use llvm_ir_parser::bitcode::r#type::Type;
use llvm_ir_parser::bitcode::r#type::TypeRef;
use llvm_ir_parser::bitcode::r#type::Typed;

/// Information for static-call optimisation targeting LLVM bitcode.
#[derive(Debug)]
pub struct StaticCallInfoEntry {
    source: LocalVariableRef,
    base_offset: usize,
    callback_offset: usize,
    symbol: TemporarySymbol,
    pc: PC,
}

impl StaticCallInfoEntry {
    /// Get input parameter.
    pub fn source(&self) -> LocalVariableRef {
        self.source.clone()
    }

    /// Get [`TemporarySymbol`].
    pub fn symbol(&self) -> &TemporarySymbol {
        &self.symbol
    }

    /// Get byte offset of callback structure relative to beginning.
    ///
    /// # Example
    /// ```c
    /// struct ops {
    ///     void (*foo)(void);
    ///     void (*bar)(void);
    /// };
    ///
    /// struct state {
    ///     int x;
    ///     int y;
    ///     struct ops *ops;
    /// };
    ///
    /// struct state *state = ...;
    ///
    /// // Base Offset: offsetof(typeof(*state), ops)
    /// ```
    pub fn base_offset(&self) -> usize {
        self.base_offset
    }

    /// Get byte offset of callback relative to struct beginning.
    ///
    /// # Example
    /// ```c
    /// struct ops {
    ///     void (*foo)(void);
    ///     void (*bar)(void);
    /// };
    ///
    /// struct state {
    ///     int x;
    ///     int y;
    ///     struct ops *ops;
    /// };
    ///
    /// struct state *state = ...;
    ///
    /// // Callback Offset: offsetof(struct ops, bar)
    /// ```
    pub fn callback_offset(&self) -> usize {
        self.callback_offset
    }

    /// Get [`PC`] of target call instruction.
    pub fn pc(&self) -> PC {
        self.pc
    }
}

impl Display for StaticCallInfoEntry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}, {}, {} (@{})",
            self.source, self.base_offset, self.callback_offset, self.pc
        )
    }
}

/// Information for static-call optimisation.
#[derive(Debug)]
pub struct StaticCallInfo(Vec<StaticCallInfoEntry>);

impl StaticCallInfo {
    /// Extracts a slice containing all [`StaticCallInfo`].
    pub fn as_slice(&self) -> &[StaticCallInfoEntry] {
        &self.0
    }
}

/// Abstraction of Control-Flow-Graph for one particular function.
#[derive(Debug)]
struct StaticCall {
    predecessors: BTreeMap<BasicBlockID, BTreeSet<BasicBlockID>>,
    successors: BTreeMap<BasicBlockID, BTreeSet<BasicBlockID>>,
    dominators: BTreeMap<BasicBlockID, BTreeSet<BasicBlockID>>,
    info: Vec<StaticCallInfoEntry>,
}

impl StaticCall {
    const ENTRY_BASIC_BLOCK_ID: BasicBlockID = BasicBlockID::MAX - 1;
    const EXIT_BASIC_BLOCK_ID: BasicBlockID = BasicBlockID::MAX - 2;

    #[cfg(feature = "std")]
    fn analyze(&mut self, function: FunctionRef) -> StaticCallInfo {
        // Iterate over instructions
        for basic_block in function.basic_blocks.iter() {
            let mut i = 0;
            'next_instruction: while i < basic_block.instructions.len() {
                let instruction = &basic_block.instructions[i];

                //
                // Identify call instructions
                //
                let call = match instruction.as_ref() {
                    Instruction::Call(call) => call,
                    _ => {
                        // Nothing to do here!
                        i += 1;
                        continue 'next_instruction;
                    }
                };

                //
                //Identify (indirect) call target
                //
                let mut target = match &call.func {
                    operand @ Operand::LocalVariable(_) => operand.clone(),
                    _ => {
                        // Nothing to do here!
                        i += 1;
                        continue 'next_instruction;
                    }
                };

                log::trace!("Found indirect call using {}: {}", target, call);

                //
                // Calculate CFG (if necessary)
                //
                if self.successors.is_empty() {
                    self.cfg(function.clone());
                }

                //
                // Calculate dominators (if necessary)
                //
                if self.dominators.is_empty() {
                    self.dom(function.clone());
                }

                //
                // Search for definition of target
                //

                // Step 1: Examine remaining basic block

                let mut indirect = None;
                let mut offset = 0;
                let mut callback_offset = None;
                let prev_instructions = basic_block.instructions[0..i].iter().rev();
                if let Err(_) = self.def_use(
                    &mut target,
                    &mut indirect,
                    &mut offset,
                    &mut callback_offset,
                    prev_instructions,
                ) {
                    // Unable to proceed with analysis
                    i += 1;
                    continue 'next_instruction;
                }

                // Check if `struct ops *` was used
                if matches!(indirect, Some(false)) {
                    // Unable to proceed with analysis
                    i += 1;
                    continue 'next_instruction;
                }

                // Step 2: Iterate over predecessors
                let mut visited = BTreeSet::new();
                visited.insert(basic_block.get_id());

                // Exclude artifical ENTRY node
                visited.insert(StaticCall::ENTRY_BASIC_BLOCK_ID);

                let mut working_queue = LinkedList::new();
                for predecessor in self.predecessors.get(&basic_block.get_id()).unwrap().iter() {
                    if visited.contains(predecessor) {
                        continue;
                    }

                    working_queue.push_back(*predecessor);
                }

                // Step 2: Examine predecessors
                while let Some(prev_basic_block_id) = working_queue.pop_front() {
                    // Mark as visisted
                    visited.insert(prev_basic_block_id);

                    let prev_basic_block = function
                        .basic_blocks
                        .iter()
                        .find(|basic_block| basic_block.get_id() == prev_basic_block_id)
                        .unwrap();

                    let updated = match self.def_use(
                        &mut target,
                        &mut indirect,
                        &mut offset,
                        &mut callback_offset,
                        prev_basic_block.instructions.iter().rev(),
                    ) {
                        Ok(updated) => updated,
                        Err(_) => {
                            // Unable to proceed with analysis
                            i += 1;
                            continue 'next_instruction;
                        }
                    };

                    // Check if `struct ops *` was used.
                    if matches!(indirect, Some(false)) {
                        // Unable to proceed with analysis
                        i += 1;
                        continue 'next_instruction;
                    }

                    if updated {
                        // Check whether prev_basic_block dominates basic_block... Othewise
                        let dominators = self.dominators.get(&basic_block.get_id()).unwrap();
                        if !dominators.contains(&prev_basic_block_id) {
                            // Nothing to do here!
                            i += 1;
                            continue 'next_instruction;
                        }
                    }

                    for pre_predecessor in
                        self.predecessors.get(&prev_basic_block_id).unwrap().iter()
                    {
                        if visited.contains(pre_predecessor) {
                            continue;
                        }

                        working_queue.push_back(*pre_predecessor);
                    }
                }

                //
                // Check if target is parameter
                //
                let target = match target {
                    Operand::LocalVariable(target) => target,
                    _ => {
                        // Nothing to do here!
                        i += 1;
                        continue 'next_instruction;
                    }
                };
                if !function.parameters.contains(&target) {
                    // Nothing to do here!
                    i += 1;
                    continue 'next_instruction;
                }

                use crate::jit::jit::JIT;

                let callback_offset = callback_offset.unwrap_or(0);
                let base_offset = offset - callback_offset;
                let mut identifier = alloc::format!(
                    "__static_call_{}_{}_{}_{}",
                    function.identifier,
                    target,
                    base_offset,
                    callback_offset
                );
                identifier.retain(|c| c != '%');

                let symbol = match self.info.iter().find(|info| {
                    info.source == target
                        && info.base_offset == base_offset
                        && info.callback_offset == callback_offset
                }) {
                    Some(info) => info.symbol.clone(),
                    None => match JIT.symbol_by_identifier(&identifier) {
                        Some(symbol) => symbol.downgrade(),
                        None => TemporarySymbol::create(
                            SymbolType::GlobalVariable,
                            identifier,
                            arch::WORD_SIZE,
                            arch::WORD_SIZE,
                            false,
                        ),
                    },
                };

                let info = StaticCallInfoEntry {
                    source: target,
                    base_offset,
                    callback_offset,
                    pc: instruction.get_pc(),
                    symbol,
                };

                log::trace!(
                    "Found suitable candidate for static call optimisation: {}",
                    info
                );

                self.info.push(info);

                // Continue with next instruction
                i += 1;
            }
        }

        StaticCallInfo(core::mem::take(&mut self.info))
    }

    fn new() -> Self {
        Self {
            predecessors: BTreeMap::new(),
            successors: BTreeMap::new(),
            info: Vec::new(),
            dominators: BTreeMap::new(),
        }
    }

    fn cfg_add_edge(&mut self, from: BasicBlockID, to: BasicBlockID) {
        let predecessors = self.predecessors.get_mut(&to).unwrap();
        predecessors.insert(from);

        let successors = self.successors.get_mut(&from).unwrap();
        successors.insert(to);
    }

    fn cfg(&mut self, function: FunctionRef) {
        // initialize sets
        for basic_block in function.basic_blocks.iter() {
            self.predecessors
                .insert(basic_block.get_id(), BTreeSet::new());
            self.successors
                .insert(basic_block.get_id(), BTreeSet::new());
        }

        self.predecessors
            .insert(Self::ENTRY_BASIC_BLOCK_ID, BTreeSet::new());
        self.successors
            .insert(Self::ENTRY_BASIC_BLOCK_ID, BTreeSet::new());

        self.predecessors
            .insert(Self::EXIT_BASIC_BLOCK_ID, BTreeSet::new());
        self.successors
            .insert(Self::EXIT_BASIC_BLOCK_ID, BTreeSet::new());

        // Add ENTRY -> EXIT
        self.cfg_add_edge(Self::ENTRY_BASIC_BLOCK_ID, Self::EXIT_BASIC_BLOCK_ID);

        // Add Entry -> Basic Block
        let mut basic_blocks = function.basic_blocks.iter().peekable();
        self.cfg_add_edge(
            Self::ENTRY_BASIC_BLOCK_ID,
            basic_blocks.peek().unwrap().get_id(),
        );

        // Add remaining edges
        while let Some(basic_block) = basic_blocks.next() {
            let from = basic_block.get_id();

            let terminator = basic_block.instructions.last().unwrap();

            match terminator.as_ref() {
                Instruction::Br(br) => {
                    if br.condition.is_some() {
                        let to = br.if_true_dst_label.unwrap();
                        self.cfg_add_edge(from, to);

                        let to = br.if_false_dst_label.unwrap();
                        self.cfg_add_edge(from, to);
                    } else {
                        let to = br.dst_label.unwrap();
                        self.cfg_add_edge(from, to);
                    }
                }
                Instruction::Ret(_) => {
                    self.cfg_add_edge(from, Self::EXIT_BASIC_BLOCK_ID);
                }
                Instruction::Unreachable(_) => {
                    self.cfg_add_edge(from, Self::EXIT_BASIC_BLOCK_ID);
                }
                Instruction::Switch(switch) => {
                    let to = switch.default_label;
                    self.cfg_add_edge(from, to);

                    for to in switch.labels.iter() {
                        self.cfg_add_edge(from, *to);
                    }
                }
                _ => panic!("Unexpected terminator instruction: {}", terminator),
            };
        }
    }

    fn dom(&mut self, function: FunctionRef) {
        // DOM(ENTRY) = { ENTRY }
        let mut tmp = BTreeSet::new();
        tmp.insert(Self::ENTRY_BASIC_BLOCK_ID);
        self.dominators.insert(Self::ENTRY_BASIC_BLOCK_ID, tmp);

        // DOM(n) = { ENTRY, ..., EXIT }
        let mut all: BTreeSet<_> = function.basic_blocks.iter().map(|bb| bb.get_id()).collect();
        all.insert(Self::ENTRY_BASIC_BLOCK_ID);
        all.insert(Self::EXIT_BASIC_BLOCK_ID);

        for basic_block_id in all.iter() {
            if *basic_block_id == Self::ENTRY_BASIC_BLOCK_ID {
                continue;
            }

            self.dominators.insert(*basic_block_id, all.clone());
        }

        // Start fix-point algorithm
        let mut changed = true;
        while changed {
            changed = false;

            // Iterate over all basic blocks
            for basic_block_id in all.iter() {
                // Skip ENTRY
                if *basic_block_id == Self::ENTRY_BASIC_BLOCK_ID {
                    continue;
                }

                let predecessors = self.predecessors.get(basic_block_id).unwrap();

                // Handle unreachable code
                if predecessors.is_empty() {
                    continue;
                }

                // DOM(n) = {n} UNION { INTERSECTION { DOM(p) | p IN PREDECESSOR(n) } }
                let mut new_dom: Option<BTreeSet<_>> = None;
                for predecessor in predecessors {
                    let dominators = self.dominators.get(predecessor).unwrap();

                    if let Some(new_dom) = &mut new_dom {
                        *new_dom = new_dom.intersection(dominators).cloned().collect();
                    } else {
                        new_dom = Some(dominators.clone());
                    }
                }

                let mut new_dom = new_dom.unwrap();
                new_dom.insert(*basic_block_id);

                let dominators = self.dominators.get_mut(basic_block_id).unwrap();
                if new_dom != *dominators {
                    *dominators = new_dom;
                    changed = true;
                }
            }
        }
    }

    fn def_use<'a, Iter: Iterator<Item = &'a InstructionRef>>(
        &mut self,
        target: &mut Operand,
        indirect: &mut Option<bool>,
        offset: &mut usize,
        callback_offset: &mut Option<usize>,
        instructions: Iter,
    ) -> Result<bool, ()> {
        let mut updated = false;

        for instruction in instructions {
            let new_target = match instruction.as_ref() {
                Instruction::Store(store) if store.dst_operand == *target => {
                    if *indirect == None {
                        *indirect = Some(false);
                        return Err(());
                    }

                    store.src_operand.clone()
                }
                Instruction::Load(load) if load.get_destination_operand() == *target => {
                    if *indirect == None {
                        *indirect = Some(true);
                    }

                    load.get_src_operand()
                }
                Instruction::CastOp(cast_op) if cast_op.get_destination_operand() == *target => {
                    if *indirect == None {
                        *indirect = Some(false);
                        return Err(());
                    }

                    cast_op.get_src_operand()
                }
                Instruction::Gep(gep) if gep.get_destination_operand() == *target => {
                    if *indirect == None {
                        *indirect = Some(false);
                        return Err(());
                    }

                    let offsets = &gep.offsets[..];
                    let src_operand = gep.src_operand.clone();
                    let base_ty = gep.base_ty.clone();

                    let old_offset = *offset;

                    // Get more accurate representation of the type
                    let mut ty = match src_operand.typed().as_ref() {
                        Type::Pointer { .. } => TypeRef::new(Type::Pointer {
                            ty: base_ty.clone(),
                            addr_space: 0,
                        }),
                        Type::OpaquePointer { .. } => TypeRef::new(Type::Pointer {
                            ty: base_ty.clone(),
                            addr_space: 0,
                        }),
                        _ => base_ty.clone(),
                    };

                    for index in offsets.iter() {
                        let index = match index {
                            Operand::Constant(constant) => match constant.as_ref() {
                                Constant::Null { .. } => 0,
                                Constant::Integer { value, .. } => *value as usize,
                                _ => return Err(()),
                            },
                            _ => return Err(()),
                        };

                        match ty.as_ref() {
                            Type::Pointer {
                                ty: next_ty,
                                addr_space: _,
                            } => {
                                *offset += next_ty.size() * index;

                                // Update type
                                ty = next_ty.clone();
                            }
                            Type::Array { len, ty: next_ty } => {
                                assert!(index < *len);
                                *offset += next_ty.size() * index;

                                // Update type
                                ty = next_ty.clone();
                            }
                            Type::Struct {
                                name: _,
                                packed,
                                tys,
                            } => {
                                let mut next_ty = ty.clone();

                                let struct_size = ty.size();
                                let struct_alignment = ty.alignment();

                                // Skip preceeding struct members
                                let mut displacement = 0;
                                for i in 0..=index {
                                    // Update ty
                                    next_ty = tys[i].clone();

                                    // Only update ty, not displacement
                                    if i == index {
                                        break;
                                    }

                                    let size = next_ty.size();
                                    let alignment = next_ty.alignment();

                                    if !packed {
                                        // Meet required alignment
                                        assert!(alignment <= struct_alignment);
                                        displacement =
                                            (displacement + alignment - 1) & !(alignment - 1);
                                    }

                                    // Skip member
                                    displacement += size;
                                }

                                // Consider alignment of current member
                                let size = tys[index].size();
                                let alignment = tys[index].alignment();
                                if !packed {
                                    // Meet required alignment
                                    assert!(alignment <= struct_alignment);
                                    displacement =
                                        (displacement + alignment - 1) & !(alignment - 1);
                                }
                                assert!(displacement + size <= struct_size);

                                *offset += displacement;

                                ty = next_ty;
                            }
                            Type::OpaquePointer { addr_space: _ } => todo!(),
                            _ => panic!(
                                "Did not expect {} as input type of getelementptr instruction",
                                ty
                            ),
                        }
                    }

                    if callback_offset.is_none() {
                        *callback_offset = Some(*offset - old_offset);
                    }

                    gep.get_src_operand()
                }
                Instruction::Select(select) if select.get_destination_operand() == *target => {
                    if *indirect == None {
                        *indirect = Some(false);
                        return Err(());
                    }

                    select.get_src_operand()
                }
                Instruction::ExtractValue(extract_value)
                    if extract_value.get_destination_operand() == *target =>
                {
                    if *indirect == None {
                        *indirect = Some(false);
                        return Err(());
                    }

                    extract_value.get_src_operand()
                }
                _ => {
                    // Nothing to do here!
                    continue;
                }
            };

            // Step 1.2: Update target
            log::trace!(
                "Update target: {} => {} ({})",
                target,
                new_target,
                instruction
            );

            *target = new_target;
            updated = true;
        }

        Ok(updated)
    }
}

/// Pass to construct control flow graph of every function known to bitcode module.
#[derive(Debug)]
pub struct StaticCallPass {}

impl StaticCallPass {
    /// Create a new StaticCall pass.
    pub const fn new() -> Self {
        Self {}
    }
}

impl Pass for StaticCallPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::StaticCallLLVM];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn invalidate_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn cleanup_state(&self, state: &mut CompilerState) {
        state.invalidate_static_call_info();
    }

    fn run_pass(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerState,
    ) -> Result<SymbolID, PassError> {
        // Check if option is active
        if !compiler_state.is_static_call_enabled() {
            return Ok(target);
        }

        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::StaticCallLLVM,
            symbol.identifier()
        );

        // Get function
        let function = compiler
            .bitcode
            .functions
            .iter()
            .find(|function| function.identifier == symbol.identifier())
            .unwrap();

        // XXX: Handle more than 6 parameters
        if function.parameters.len() > arch::NUM_PARAM_REGS {
            return Ok(target);
        }

        // Create function state
        #[cfg(feature = "std")]
        {
            let mut state = StaticCall::new();
            let info = state.analyze(function.clone());
            compiler_state.set_static_call_info(info);
        }

        return Ok(target);
    }
}
