//! Infrastructure for creating new functions.

use crate::error;
use crate::internal_bitcode::basic_block;
use crate::internal_bitcode::blocks::function;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::instructions::alloca;
use crate::internal_bitcode::instructions::bin_op;
use crate::internal_bitcode::instructions::br;
use crate::internal_bitcode::instructions::call;
use crate::internal_bitcode::instructions::cast_op;
use crate::internal_bitcode::instructions::gep;
use crate::internal_bitcode::instructions::icmp;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::load;
use crate::internal_bitcode::instructions::ret;
use crate::internal_bitcode::instructions::select;
use crate::internal_bitcode::instructions::store;
use crate::internal_bitcode::instructions::unreachable;
use crate::internal_bitcode::local_variable;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::program_counter::ProgramCounter;
use crate::parser::codes;

use alloc::collections::BTreeMap;
use alloc::collections::LinkedList;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// Function builder.
#[derive(Debug)]
pub struct FunctionBuilder {
    function_identifier: String,
    function_ty: ty::TypeInternalRef,

    curr_label_id: usize,
    instructions: LinkedList<Instruction>,

    parameters: Vec<operand::OperandInternalRef>,
    local_vars: Vec<operand::OperandInternalRef>,
}

/// Pseudo-label used by [FunctionBuilder].
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
pub struct Label(usize);

#[derive(Debug, Eq, PartialEq)]
enum Instruction {
    Instruction(crate::internal_bitcode::instructions::instruction::InstructionInternalRef),
    InstructionWithLabels(
        crate::internal_bitcode::instructions::instruction::InstructionInternalRef,
        Vec<Label>,
    ),
    Label(Label),
}

impl FunctionBuilder {
    /// Create a new function builder.
    ///
    /// # Panics
    /// This function expects a [Type::Function](crate::internal_bitcode::blocks::type::Type::Function) as its
    /// second parameter, otherwise it will trigger a panic situation.
    pub fn new(identifier: String, ty: ty::TypeInternalRef) -> Self {
        /* Create unitialized FunctionBuilder */
        let mut builder = Self {
            function_identifier: identifier,
            function_ty: ty.clone(),
            curr_label_id: 0,
            instructions: LinkedList::new(),
            parameters: Vec::new(),
            local_vars: Vec::new(),
        };

        /* Get types of parameters */
        let param_tys = match &*ty.as_ref() {
            ty::Type::Function {
                variadic: _,
                ret_ty: _,
                param_tys,
            } => param_tys.clone(),
            _ => panic!("Expected function type!"),
        };

        /* Allocate local variables for parameters */
        for param_ty in &param_tys {
            let parameter = builder.allocate_local_variable(param_ty.clone());
            builder.parameters.push(parameter);
        }

        return builder;
    }

    /// Get paramter based on its index
    pub fn get_parameter(&self, index: usize) -> Option<operand::OperandInternalRef> {
        self.parameters.get(index).cloned()
    }

    /// Allocate new local variable.
    ///
    /// Create a new local variable in the scope of the future function. Hereby, no attributes will
    /// be added. Instead, the local variable may be updated afterwards.
    pub fn allocate_local_variable(
        &mut self,
        ty: ty::TypeInternalRef,
    ) -> operand::OperandInternalRef {
        /* Create new local_variable */
        let local_variable = local_variable::LocalVariableInternalRef::new(
            local_variable::LocalVariable::new(self.local_vars.len(), ty).unwrap(),
        );

        let operand =
            operand::OperandInternalRef::new(operand::Operand::LocalVariable(local_variable));

        self.local_vars.push(operand.clone());
        return operand;
    }

    /// Allocate a fresh label.
    pub fn allocate_label(&mut self) -> Label {
        let label = Label {
            0: self.curr_label_id,
        };
        self.curr_label_id += 1;
        return label;
    }

    /// Add new `Alloca` instruction to builder.
    ///
    /// Create and append new `allloc` instruction. The allocation size will be determined by the
    /// `ty` parameter and the provided source operand `src_operand`. Its required alignment will
    /// be derived from the given `ty` parameter as well.
    ///
    /// The returned operand identifies the created destination operand.
    ///
    /// To change any of the default behaviour, apply those changes to the underlying instruction
    /// after finalizing the associated sequence.
    ///
    /// For more details, see [Alloca](crate::internal_bitcode::instructions::alloca::Alloca).
    pub fn add_alloca(
        &mut self,
        ty: ty::TypeInternalRef,
        src_operand: operand::OperandInternalRef,
    ) -> operand::OperandInternalRef {
        /* Determine destination type */
        let dst_ty = ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 });

        /* Create new local_variable/operand */
        let dst_operand = self.allocate_local_variable(dst_ty);

        /* Calculate alignment */
        let alignment = ty.as_ref().alignment();

        /* Create instruction */
        let instr = instruction::Instruction::Alloca(alloca::Alloca::new(
            ty,
            dst_operand.clone(),
            src_operand,
            alignment,
        ));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));

        return dst_operand;
    }

    /// Add new `Store` instruction to builder.
    ///
    /// Create and append new `store` instruction using `src_operand` and `dst_operand`. Hereby,
    /// the required alignment will be derived from the type of the `src_operand` operand. This
    /// function will default to non-volatile store operations.
    ///
    /// To change any of the default behaviour, apply those changes to the underlying instruction
    /// after finalizing the associated sequence.
    ///
    /// For more details, see [Store](crate::internal_bitcode::instructions::store::Store).
    pub fn add_store(
        &mut self,
        dst_operand: operand::OperandInternalRef,
        src_operand: operand::OperandInternalRef,
    ) {
        /* Calculate alignment */
        let alignment = src_operand.as_ref().alignment();

        /* Create instruction */
        let instr = instruction::Instruction::Store(store::Store::new(
            dst_operand,
            src_operand,
            alignment,
            false,
        ));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));
    }

    /// Add new `Load` instruction to builder.
    ///
    /// Create and append new `load` instruction using the `src_operand` operand. Hereby, the
    /// required alignment will be derived from the `ty` parameter. This function will default to
    /// non-volatile load operations.
    ///
    /// The returned operand identifies the created destination operand.
    ///
    /// To change any of the default behaviour, apply those changes to the underlying instruction
    /// after finalizing the associated sequence.
    ///
    /// For more details, see [Load](crate::internal_bitcode::instructions::load::Load).
    pub fn add_load(
        &mut self,
        ty: ty::TypeInternalRef,
        src_operand: operand::OperandInternalRef,
    ) -> operand::OperandInternalRef {
        /* Calculate alignment */
        let alignment = ty.as_ref().alignment();

        /* Create new local_variable/operand */
        let dst_operand = self.allocate_local_variable(ty);

        /* Create instruction */
        let instr = instruction::Instruction::Load(load::Load::new(
            dst_operand.clone(),
            src_operand,
            alignment,
            false,
        ));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));

        return dst_operand;
    }

    /// Add new `Ret` instruction to builder.
    ///
    /// For more details, see [Ret](crate::internal_bitcode::instructions::ret::Ret).
    pub fn add_ret(&mut self, operand: Option<operand::OperandInternalRef>) {
        /* Create instruction */
        let instr = instruction::Instruction::Ret(ret::Ret::new(operand));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));
    }

    /// Add new `Call` instruction to builder.
    ///
    /// Create and append new `call` instruction using `function` operand and its associated
    /// parameter list `parameters`. Caution: This function will not set any call markers by
    /// default.
    ///
    /// To change any of the default behaviour, apply those changes to the underlying instruction
    /// after finalizing the associated sequence.
    ///
    /// The returned operand identifies the created destination operand (if any).
    ///
    /// # Panics
    ///
    /// This function expects a [Type::Function](crate::internal_bitcode::blocks::type::Type::Function) associated
    /// with the first parameter, otherwise it will trigger a panic situation.
    ///
    /// For more details, see [Call](crate::internal_bitcode::instructions::call::Call).
    pub fn add_call(
        &mut self,
        function: operand::OperandInternalRef,
        parameters: Vec<operand::OperandInternalRef>,
    ) -> Option<operand::OperandInternalRef> {
        /* Get type of function */
        let ty = function.as_ref().internal_typed();

        /* Get types of parameters */
        let (variadic, ret_ty) = match &*ty.as_ref() {
            ty::Type::Function {
                variadic,
                ret_ty,
                param_tys: _,
            } => (*variadic, ret_ty.clone()),
            _ => panic!("Expected function type!"),
        };

        /* Create new local_variable/operand */
        let dst_operand = match &*ret_ty.as_ref() {
            ty::Type::Void => None,
            _ => Some(self.allocate_local_variable(ret_ty.clone())),
        };

        /* Create instruction */
        let instr = instruction::Instruction::Call(call::Call::new(
            ty,
            function,
            dst_operand.clone(),
            parameters,
            variadic,
            Vec::new(),
        ));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));

        return dst_operand;
    }

    /// Add new `ICmp` instruction to builder.
    ///
    /// Create and append new `icmp` instruction using `left_src_operand` and `right_src_operand`
    /// operand. The specific operation is determined by the `kind` parameter.
    ///
    /// The returned operand identifies the created destination operand.
    ///
    /// For more details, see [ICmp](crate::internal_bitcode::instructions::icmp::ICmp).
    pub fn add_icmp(
        &mut self,
        kind: codes::opcode::CmpPredicateCodes,
        left_src_operand: operand::OperandInternalRef,
        right_src_operand: operand::OperandInternalRef,
    ) -> operand::OperandInternalRef {
        /* Determine destination type */
        let dst_ty = ty::TypeInternalRef::new(ty::Type::Integer { width: 1 });

        /* Create new local_variable/operand */
        let dst_operand = self.allocate_local_variable(dst_ty);

        /* Create instruction */
        let instr = instruction::Instruction::ICmp(icmp::ICmp::new(
            dst_operand.clone(),
            left_src_operand,
            right_src_operand,
            kind,
        ));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));

        return dst_operand;
    }

    /// Add new `Br` instruction to builder.
    ///
    /// Create and append new `br` instruction. If no condition operand is provided, the `br`
    /// instruction will perform an unconditional jump to the specified `true_label`. Otherwise,
    /// the condition will be evaluated and depending on the result, either the `true_label` or
    /// `false_label` branch will be taken.
    ///
    /// For more details, see [Br](crate::internal_bitcode::instructions::br::Br).
    pub fn add_br(
        &mut self,
        condition: Option<operand::OperandInternalRef>,
        true_label: Label,
        false_label: Option<Label>,
    ) {
        /* Create instruction */
        let instr = instruction::Instruction::Br(br::Br::new(
            condition, None, None, None, None, None, None,
        ));

        /* Save labels */
        let mut labels = Vec::new();
        labels.push(true_label);
        if let Some(false_label) = false_label {
            labels.push(false_label);
        }

        /* Append instruction */
        self.instructions
            .push_back(Instruction::InstructionWithLabels(
                instruction::InstructionInternalRef::new(instr),
                labels,
            ));
    }

    /// Add new `BinOp` instruction to builder.
    ///
    /// Create and append new `binop` instruction using `left_src_operand` and `right_src_operand`.
    /// The specific operation is determined by the `kind` parameter. By default, no poison flag
    /// will be set.
    ///
    /// The returned operand identifies the created destination operand.
    ///
    /// To change any of the default behaviour, apply those changes to the underlying instruction
    /// after finalizing the associated sequence.
    ///
    /// For more details, see [BinOp](crate::internal_bitcode::instructions::bin_op::BinOp).
    pub fn add_binop(
        &mut self,
        opcode: codes::opcode::BinaryOpcode,
        left_src_operand: operand::OperandInternalRef,
        right_src_operand: operand::OperandInternalRef,
    ) -> operand::OperandInternalRef {
        /* Determine destination type */
        let dst_ty = left_src_operand.as_ref().internal_typed();

        /* Create new local_variable/operand */
        let dst_operand = self.allocate_local_variable(dst_ty);

        /* Create instruction */
        let instr = instruction::Instruction::BinOp(bin_op::BinOp::new(
            dst_operand.clone(),
            left_src_operand,
            right_src_operand,
            opcode,
            false,
            false,
            false,
        ));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));

        return dst_operand;
    }

    /// Add new `CastOp` instruction to builder.
    ///
    /// Create and append new `castop` instruction allocating a new destination operand of type
    /// `dst_ty` from `src_operand`.
    ///
    /// The returned operand identifies the created destination operand.
    ///
    /// For more details, see [CastOp](crate::internal_bitcode::instructions::cast_op::CastOp).
    pub fn add_castop(
        &mut self,
        opcode: codes::opcode::CastOpcode,
        dst_ty: ty::TypeInternalRef,
        src_operand: operand::OperandInternalRef,
    ) -> operand::OperandInternalRef {
        /* Create new local_variable/operand */
        let dst_operand = self.allocate_local_variable(dst_ty.clone());

        /* Create instruction */
        let instr = instruction::Instruction::CastOp(cast_op::CastOp::new(
            dst_ty,
            src_operand.as_ref().internal_typed(),
            dst_operand.clone(),
            src_operand.clone(),
            opcode,
        ));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));

        return dst_operand;
    }

    /// Add new `Gep` instruction to builder.
    ///
    /// Create and append new `getelementptr` instruction allocating a new destination operand of type
    /// `dst_ty` for `src_operand` and `offsets`.
    ///
    /// The returned operand identifies the created destination operand.
    ///
    /// For more details, see [Gep](crate::internal_bitcode::instructions::gep::Gep).
    pub fn add_gep(
        &mut self,
        src_ty: ty::TypeInternalRef,
        src_operand: operand::OperandInternalRef,
        offsets: Vec<operand::OperandInternalRef>,
    ) -> operand::OperandInternalRef {
        /* Determine destination type */
        let dst_ty = ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 });

        /* Create new local_variable/operand */
        let dst_operand = self.allocate_local_variable(dst_ty);

        /* Create instruction */
        let instr = instruction::Instruction::Gep(gep::Gep::new(
            true,
            src_ty,
            src_operand,
            dst_operand.clone(),
            offsets,
        ));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));

        return dst_operand;
    }

    /// Add new `Switch` instruction to builder.
    ///
    /// For more details, see [Switch](crate::internal_bitcode::instructions::switch::Switch).
    pub fn add_switch(
        &mut self,
        _values: Vec<operand::OperandInternalRef>,
        _labels: Vec<Label>,
        _default_label: Label,
    ) {
        todo!("TODO: Implement me!");
    }

    /// Add new `Unreachable` instruction to builder.
    ///
    /// Create and append new `unreachable` instruction.
    ///
    /// For more details, see [Unreachable](crate::internal_bitcode::instructions::unreachable::Unreachable).
    pub fn add_unreachable(&mut self) {
        /* Create instruction */
        let instr = instruction::Instruction::Unreachable(unreachable::Unreachable::new());

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));
    }

    /// Add new `Select` instruction to builder.
    ///
    /// Create and append new `select` instruction using `condition`, `true_operand` and
    /// `false_operand`.
    ///
    /// The returned operand identifies the created destination operand.
    ///
    /// For more details, see [Select](crate::internal_bitcode::instructions::select::Select).
    pub fn add_select(
        &mut self,
        condition: operand::OperandInternalRef,
        true_operand: operand::OperandInternalRef,
        false_operand: operand::OperandInternalRef,
    ) -> operand::OperandInternalRef {
        /* Determine destination type */
        let dst_ty = true_operand.as_ref().internal_typed();

        /* Create new local_variable/operand */
        let dst_operand = self.allocate_local_variable(dst_ty);

        /* Create instruction */
        let instr = instruction::Instruction::Select(select::Select::new(
            condition,
            dst_operand.clone(),
            true_operand,
            false_operand,
        ));

        /* Append instruction */
        self.instructions.push_back(Instruction::Instruction(
            instruction::InstructionInternalRef::new(instr),
        ));

        return dst_operand;
    }

    /// Add new `ExtractValue` instruction to builder.
    ///
    /// For more details, see [ExtractValue](crate::internal_bitcode::instructions::extract_val::ExtractValue).
    pub fn add_extractvalue(
        &mut self,
        _src_operand: operand::OperandInternalRef,
        _index: Vec<usize>,
    ) -> operand::OperandInternalRef {
        todo!("TODO: Implement me!");
    }

    /// Add new `CompareExchange` instruction to builder.
    ///
    /// For more details, see [CompareExchange](crate::internal_bitcode::instructions::cmpxchg::CompareExchange).
    pub fn add_compareexchange(&mut self) {
        todo!("TODO: Implement me!");
    }

    /// Add new `AtomicRMW` instruction to builder.
    ///
    /// For more details, see [AtomicRMW](crate::internal_bitcode::instructions::atomicrmw::AtomicRMW).
    pub fn add_atomicrmw(&mut self) {
        todo!("TODO: Implement me!");
    }

    /// Add new (internal) label.
    pub fn add_label(&mut self, label: Label) {
        /* Append label */
        self.instructions.push_back(Instruction::Label(label));
    }

    /// Finalize and generate function.
    ///
    /// Generate a function containing the requested instruction sequence that starts at the
    /// logical program counter `0x0`. Per default, the function will be attributed with
    ///
    /// - [`CallingConventionCode::CCC`](codes::calling_convention::CallingConventionCode::CCC)
    /// - [`LinkageCode::External`](codes::linkage_code::LinkageCode::External)
    /// - [`VisibilityCode::Default`](codes::visibility_code::VisibilityCode::Default)
    /// - [`UnnamedAddrCode::UnnamedAddr`](codes::unnamed_addr_code::UnnamedAddrCode::UnnamedAddr)
    /// - [`DLLStorageClassCode::Default`](codes::dll_storage_class_clode::DLLStorageClassCode::Default)
    /// - [`PreemptionSpecifierCode::DSOPreemptable`](codes::preemption_specifier_code::PreemptionSpecifierCode::DSOPreemptable)
    /// - No function [`Attributes`](crate::internal_bitcode::blocks::attribute::Attribute)
    /// - No return [`Attributes`](crate::internal_bitcode::blocks::attribute::Attribute)
    ///
    /// To change any of the default behaviour, apply those changes to the returned function.
    pub fn finalize(&mut self) -> Result<function::Function, error::ParserError> {
        /* Step 0: Assign logical program counter to each instruction */
        let mut pc = 0;
        for instruction in self.instructions.iter() {
            let instruction = match instruction {
                Instruction::Instruction(i) => i.clone(),
                Instruction::InstructionWithLabels(i, _) => i.clone(),
                Instruction::Label(_) => continue,
            };

            instruction.as_mut().set_pc(pc);
            pc += 1;
        }

        /* Step 1: Split instruction sequence into raw basic blocks */
        let mut raw_basic_blocks: LinkedList<LinkedList<Instruction>> = LinkedList::new();
        raw_basic_blocks.push_back(LinkedList::new());
        while let Some(instruction) = self.instructions.pop_front() {
            /* If the next instruction is a label, a new basic block may be created */
            if let Instruction::Label(label) = &instruction {
                /* If the last examined instruction was a non-terminator instruction, an
                 * unconditional jump to the current label must be inserted. */
                let last_instr = raw_basic_blocks.back().unwrap().back();
                if last_instr.map_or(false, |i| match i {
                    Instruction::Instruction(i) => !i.as_ref().is_terminator(),
                    Instruction::InstructionWithLabels(i, _) => !i.as_ref().is_terminator(),
                    Instruction::Label(_) => false,
                }) {
                    /* Create instruction */
                    let instr =
                        instruction::InstructionInternalRef::new(instruction::Instruction::Br(
                            br::Br::new(None, None, None, None, None, None, None),
                        ));

                    /* Create label list */
                    let labels = vec![label.clone()];

                    /* Append instruction to last basic block */
                    raw_basic_blocks
                        .back_mut()
                        .unwrap()
                        .push_back(Instruction::InstructionWithLabels(instr, labels));

                    /* Create a new empty basic block */
                    raw_basic_blocks.push_back(LinkedList::new());
                }
            }

            /* Append instruction to last basic block */
            raw_basic_blocks.back_mut().unwrap().push_back(instruction);

            /* If current instruction is terminator, insert a new basic block */
            match raw_basic_blocks.back().unwrap().back().unwrap() {
                Instruction::Instruction(instruction)
                | Instruction::InstructionWithLabels(instruction, _) => {
                    if instruction.as_ref().is_terminator() {
                        raw_basic_blocks.push_back(LinkedList::new());
                    }
                }
                Instruction::Label(_) => { /* Nothing to do here! */ }
            };
        }

        /* Step 2: Retain last (empty) basic blocks */
        assert!(raw_basic_blocks.back().unwrap().is_empty());
        raw_basic_blocks.pop_back();

        /* Step 3: Resolve basic block IDs and local variable identifies */
        let mut current_id = self.parameters.len();
        let mut basic_block_index_to_id = BTreeMap::new();
        for (i, raw_basic_block) in raw_basic_blocks.iter().enumerate() {
            /* Save current ID as actual basic block ID */
            basic_block_index_to_id.insert(i, current_id);

            /* Increase current identifier ID */
            current_id += 1;

            /* Check for invalid identifier of destination operand */
            for instruction in raw_basic_block.iter() {
                let instruction = match instruction {
                    Instruction::Instruction(i) => i.clone(),
                    Instruction::InstructionWithLabels(i, _) => i.clone(),
                    Instruction::Label(_) => continue,
                };

                /* Skip any instruction without a destination operand */
                if !instruction.as_ref().has_result() {
                    continue;
                }

                /* Get destination variable */
                let dst_operand = instruction.as_ref().get_destination_operand();
                match &mut *dst_operand.as_mut() {
                    operand::Operand::LocalVariable(local_var) => {
                        /* Update identifier */
                        local_var.as_mut().identifier = current_id;

                        /* Increase current identifier ID */
                        current_id += 1;
                    }
                    _ => { /* Nothing to do here! */ }
                };
            }
        }

        /* Step 4: Resolve labels */
        let mut label_id_to_basic_block_id = BTreeMap::new();
        let mut label_id_to_pc = BTreeMap::new();
        for (i, raw_basic_block) in raw_basic_blocks.iter().enumerate() {
            for instruction in raw_basic_block.iter() {
                if let Instruction::Label(label) = instruction {
                    let basic_block_id = basic_block_index_to_id.get(&i).unwrap();

                    label_id_to_basic_block_id.insert(label.0, *basic_block_id);

                    label_id_to_pc.insert(
                        label.0,
                        raw_basic_block
                            .iter()
                            .find_map(|i| match i {
                                Instruction::Instruction(i) => Some(i.get_pc()),
                                Instruction::InstructionWithLabels(i, _) => Some(i.get_pc()),
                                Instruction::Label(_) => None,
                            })
                            .unwrap(),
                    );
                }
            }
        }
        for raw_basic_block in raw_basic_blocks.iter() {
            for instruction in raw_basic_block.iter() {
                let (instruction, labels) = match instruction {
                    Instruction::InstructionWithLabels(i, labels) => (i.clone(), labels),
                    _ => continue,
                };

                match &mut *instruction.as_mut() {
                    instruction::Instruction::Br(br) => {
                        let true_label = labels
                            .get(0)
                            .map(|l| *label_id_to_basic_block_id.get(&l.0).unwrap());
                        let false_label = labels
                            .get(1)
                            .map(|l| *label_id_to_basic_block_id.get(&l.0).unwrap());

                        let true_pc = labels.get(0).map(|l| *label_id_to_pc.get(&l.0).unwrap());
                        let false_pc = labels.get(0).map(|l| *label_id_to_pc.get(&l.0).unwrap());

                        match br.condition {
                            Some(_) => {
                                br.if_true_dst_label = true_label;
                                br.if_false_dst_label = false_label;

                                br.if_true_dst = Some(
                                    isize::try_from(true_pc.unwrap()).unwrap()
                                        - isize::try_from(br.get_pc()).unwrap(),
                                );
                                br.if_false_dst = Some(
                                    isize::try_from(false_pc.unwrap()).unwrap()
                                        - isize::try_from(br.get_pc()).unwrap(),
                                );
                            }
                            None => {
                                br.dst_label = true_label;
                                br.dst = Some(
                                    isize::try_from(true_pc.unwrap()).unwrap()
                                        - isize::try_from(br.get_pc()).unwrap(),
                                );
                            }
                        }
                    }
                    _ => panic!("Unable to resolve label(s)"),
                };
            }
        }

        /* Step 6: Create actual instruction sequence/basic blocks */
        let mut instructions = Vec::new();
        let mut basic_blocks = Vec::new();
        for (i, raw_basic_block) in raw_basic_blocks.iter().enumerate() {
            /* Create empty basic block */
            let basic_block_id = basic_block_index_to_id.get(&i).unwrap();
            let mut basic_block = basic_block::BasicBlock::new(*basic_block_id);

            for internal_instruction in raw_basic_block.iter() {
                /* Create a shallow-copy of instruction */
                let instruction = match internal_instruction {
                    Instruction::Instruction(i) => i.clone(),
                    Instruction::InstructionWithLabels(i, _) => i.clone(),
                    Instruction::Label(_) => continue,
                };

                /* Append instruction */
                basic_block.instructions.push(instruction.clone());
                instructions.push(instruction);
            }

            basic_blocks.push(basic_block::BasicBlockInternalRef::new(basic_block));
        }

        /* Step 7: Create function */
        let parameters = self
            .parameters
            .iter()
            .map(|v| match &*v.as_ref() {
                operand::Operand::LocalVariable(v) => v.clone(),
                _ => panic!(),
            })
            .collect();

        let mut function = function::Function::new(
            self.function_identifier.clone(),
            parameters,
            self.function_ty.clone(),
            codes::calling_convention::CallingConventionCode::CCC,
            false,
            codes::linkage_code::LinkageCode::External,
            codes::visibility_code::VisibilityCode::Default,
            codes::unnamed_addr_code::UnnamedAddrCode::UnnamedAddr,
            codes::dll_storage_class_clode::DLLStorageClassCode::Default,
            0,
            codes::preemption_specifier_code::PreemptionSpecifierCode::DSOPreemptable,
            vec![],
            vec![],
        );

        /* Step 8: Update function */
        function.instructions = instructions;
        function.basic_blocks = basic_blocks;
        function.local_variables.extend(
            self.local_vars
                .iter()
                .map(|e| e.clone().try_into().unwrap()),
        );

        return Ok(function);
    }
}
