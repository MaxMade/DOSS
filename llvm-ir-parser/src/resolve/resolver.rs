//! Resolve whole bitcode module.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::bitcode::asm::Asm;
use crate::bitcode::bitcode::Bitcode;
use crate::bitcode::operand::Operand;
use crate::internal_bitcode::basic_block::BasicBlock as InternalBasicBlock;
use crate::internal_bitcode::basic_block::BasicBlockInternalRef;
use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::blocks::comdat::ComdatIndex;
use crate::internal_bitcode::blocks::constant::Constant as InternalConstant;
use crate::internal_bitcode::blocks::constant::ConstantIndex;
use crate::internal_bitcode::blocks::function::Function as InternalFunction;
use crate::internal_bitcode::blocks::function::FunctionInternalRef;
use crate::internal_bitcode::blocks::global_variable::GlobalVariableIndex;
use crate::internal_bitcode::blocks::metadata::MetadataIndex;
use crate::internal_bitcode::blocks::r#type::Type as InternalType;
use crate::internal_bitcode::blocks::r#type::TypeInternalRef;
use crate::internal_bitcode::blocks::section_name::SectionNameIndex;
use crate::internal_bitcode::instructions::instruction::InstructionIndex;
use crate::internal_bitcode::local_variable::LocalVariable as InternalLocalVariable;
use crate::internal_bitcode::local_variable::LocalVariableInternalRef;
use crate::internal_bitcode::operand::OperandInternalRef;

use crate::internal_bitcode::reference::InternalReference;

use crate::bitcode::basic_block::BasicBlockRef;
use crate::bitcode::comdat::ComdatRef;
use crate::bitcode::constant::ConstantRef;
use crate::bitcode::function::{FunctionRef, FunctionWeakRef};
use crate::bitcode::global_variable::GlobalVariableRef;
use crate::bitcode::instructions::instruction::InstructionRef;
use crate::bitcode::local_variable::LocalVariableRef;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::r#type::TypeRef;
use crate::bitcode::section_name::SectionNameRef;

#[derive(Debug, Clone)]
pub(in crate::resolve) struct LookupWrapper<T>(InternalReference<T>);

impl<T> LookupWrapper<T> {
    pub(in crate::resolve) fn new(value: InternalReference<T>) -> Self {
        Self(value)
    }
}

impl<T> PartialEq for LookupWrapper<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_ptr().eq(&other.0.as_ptr())
    }
}

impl<T> Eq for LookupWrapper<T> {}

impl<T> PartialOrd for LookupWrapper<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.as_ptr().partial_cmp(&other.0.as_ptr())
    }
}

impl<T> Ord for LookupWrapper<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.0.as_ptr().cmp(&other.0.as_ptr())
    }
}

/// Resolve bitcode module.
pub struct BitcodeResolver {
    pub(in crate::resolve) basic_blocks: BTreeMap<LookupWrapper<InternalBasicBlock>, BasicBlockRef>,

    pub(in crate::resolve) comdats: BTreeMap<ComdatIndex, ComdatRef>,

    pub(in crate::resolve) constants: BTreeMap<ConstantIndex, ConstantRef>,

    pub(in crate::resolve) functions: BTreeMap<LookupWrapper<InternalFunction>, FunctionRef>,

    pub(in crate::resolve) function_operands:
        BTreeMap<LookupWrapper<InternalFunction>, FunctionWeakRef>,

    pub(in crate::resolve) global_variables: BTreeMap<GlobalVariableIndex, GlobalVariableRef>,

    pub(in crate::resolve) instructions: BTreeMap<InstructionIndex, InstructionRef>,

    pub(in crate::resolve) local_variables:
        BTreeMap<LookupWrapper<InternalLocalVariable>, LocalVariableRef>,

    pub(in crate::resolve) metadata: BTreeMap<MetadataIndex, MetadataRef>,
    pub(in crate::resolve) metadata_ids: BTreeMap<MetadataIndex, MetadataRef>,

    pub(in crate::resolve) section_names: BTreeMap<SectionNameIndex, SectionNameRef>,

    pub(in crate::resolve) types: BTreeMap<LookupWrapper<InternalType>, TypeRef>,
}

impl BitcodeResolver {
    /// Create a new `BitcodeResolver` instance
    pub const fn new() -> Self {
        Self {
            basic_blocks: BTreeMap::new(),
            comdats: BTreeMap::new(),
            constants: BTreeMap::new(),
            functions: BTreeMap::new(),
            function_operands: BTreeMap::new(),
            global_variables: BTreeMap::new(),
            instructions: BTreeMap::new(),
            local_variables: BTreeMap::new(),
            metadata: BTreeMap::new(),
            metadata_ids: BTreeMap::new(),
            section_names: BTreeMap::new(),
            types: BTreeMap::new(),
        }
    }

    /// Resolve (internal) `Bitcode`.
    pub fn resolve_bitcode(&mut self, internal_bitcode: InternalBitcode) -> Bitcode {
        let mut internal_bitcode = internal_bitcode;

        let mut metadata = Vec::with_capacity(internal_bitcode.metadata.num_elements());
        internal_bitcode.metadata.for_each(|index, _| {
            let reference = self.resolve_metadata(&internal_bitcode, index);
            metadata.push(reference);
        });
        internal_bitcode.metadata.clear();

        let mut named_metadata = BTreeMap::new();
        for (name, index) in &internal_bitcode.named_metadata {
            let reference = self.resolve_metadata(&internal_bitcode, *index);
            named_metadata.insert(name.clone(), reference);
        }
        internal_bitcode.named_metadata.clear();

        let mut metadata_by_id = BTreeMap::new();
        for metadata in metadata.iter().chain(named_metadata.values()) {
            if let Some(id) = metadata.id() {
                metadata_by_id.insert(id, metadata.clone());
            }
        }

        // XXX: Reslove functions operands first
        for function in internal_bitcode.functions.iter() {
            self.resolve_function_operand(&internal_bitcode, function.clone());
        }

        let mut instructions = Vec::with_capacity(internal_bitcode.instructions.num_elements());
        internal_bitcode.instructions.for_each(|index, _| {
            let instruction = self.resolve_instruction(&internal_bitcode, index);
            instructions.push(instruction);
        });
        internal_bitcode.instructions.clear();

        let assembler: Vec<_> = internal_bitcode
            .assembler
            .iter()
            .map(|asm| Asm {
                assembler: asm.assembler.clone(),
            })
            .collect();
        internal_bitcode.assembler.clear();

        let types: Vec<_> = internal_bitcode
            .types
            .iter()
            .map(|ty| self.resolve_type(ty.clone()))
            .collect();
        internal_bitcode.types.clear();

        let mut global_variables =
            Vec::with_capacity(internal_bitcode.global_variables.num_elements());
        internal_bitcode.global_variables.for_each(|index, _| {
            let global_variable = self.resolve_global_variable(&internal_bitcode, index);
            global_variables.push(global_variable);
        });
        internal_bitcode.global_variables.clear();

        let functions: Vec<_> = internal_bitcode
            .functions
            .iter()
            .map(|func| self.resolve_function(&internal_bitcode, func.clone()))
            .collect();
        internal_bitcode.functions.clear();

        let declared_functions: Vec<_> = internal_bitcode
            .declared_functions
            .iter()
            .map(|func| self.resolve_function(&internal_bitcode, func.clone()))
            .collect();
        internal_bitcode.declared_functions.clear();

        let mut constants = Vec::with_capacity(internal_bitcode.constants.num_elements());
        internal_bitcode.constants.for_each(|index, constant| {
            if !matches!(constant, InternalConstant::SetType { .. }) {
                log::error!("{}", constant);
                let constant = self.resolve_constant(&internal_bitcode, index);
                constants.push(constant);
            }
        });
        internal_bitcode.functions.clear();

        let mut comdats: Vec<_> = Vec::with_capacity(internal_bitcode.comdats.num_elements());
        internal_bitcode
            .comdats
            .for_each(|index, _| comdats.push(self.resolve_comdat(&internal_bitcode, index)));
        internal_bitcode.comdats.clear();

        Bitcode {
            producer: internal_bitcode.producer.clone(),
            epoch: internal_bitcode.epoch.clone(),
            version: internal_bitcode.version.clone(),
            triple: internal_bitcode.triple.clone(),
            data_layout: internal_bitcode.data_layout.clone(),
            source_filename: internal_bitcode.source_filename.clone(),
            vstoffset: internal_bitcode.vstoffset.clone(),
            assembler,
            types,
            global_variables,
            functions,
            declared_functions,
            instructions,
            constants,
            metadata,
            named_metadata,
            metadata_by_id,
            comdats,
        }
    }

    /// Resolve `BasicBlockInternalRef`.
    pub fn resolve_basic_block(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: BasicBlockInternalRef,
    ) -> BasicBlockRef {
        if let Some(reference) = self
            .basic_blocks
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_basic_blocks(internal_bitcode, internal_reference);
    }

    /// Resolve `ComdatInternalRef`.
    pub fn resolve_comdat(&mut self, _: &InternalBitcode, index: ComdatIndex) -> ComdatRef {
        if let Some(reference) = self.comdats.get(&index) {
            return reference.clone();
        }

        todo!();
    }

    /// Resolve `ConstantInternalRef`.
    pub fn resolve_constant(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: ConstantIndex,
    ) -> ConstantRef {
        if let Some(reference) = self.constants.get(&index) {
            return reference.clone();
        }

        return self.create_and_resolve_constant(internal_bitcode, index);
    }

    /// Resolve `FunctionInternalRef`.
    pub fn resolve_function(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: FunctionInternalRef,
    ) -> FunctionRef {
        if let Some(reference) = self
            .functions
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_function(internal_bitcode, internal_reference);
    }

    /// Resolve `FunctionInternalRef`.
    pub fn resolve_function_operand(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: FunctionInternalRef,
    ) -> FunctionWeakRef {
        if let Some(reference) = self
            .function_operands
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_function_operand(internal_bitcode, internal_reference);
    }

    /// Resolve `GlobalVariableInternalRef`.
    pub fn resolve_global_variable(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: GlobalVariableIndex,
    ) -> GlobalVariableRef {
        if let Some(reference) = self.global_variables.get(&index) {
            return reference.clone();
        }

        return self.create_and_resolve_global_variable(internal_bitcode, index);
    }

    /// Resolve `InstructionInternalRef`.
    pub fn resolve_instruction(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: InstructionIndex,
    ) -> InstructionRef {
        if let Some(reference) = self.instructions.get(&index) {
            return reference.clone();
        }

        return self.create_and_resolve_instruction(internal_bitcode, index);
    }

    /// Resolve `LocalVariableInternalRef`.
    pub fn resolve_local_variable(
        &mut self,
        internal_reference: LocalVariableInternalRef,
    ) -> LocalVariableRef {
        if let Some(reference) = self
            .local_variables
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_local_variable(internal_reference);
    }

    /// Resolve `MetadataInternalRef`.
    pub fn resolve_metadata(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: MetadataIndex,
    ) -> MetadataRef {
        return self.create_and_resolve_metadata(internal_bitcode, internal_reference);
    }

    /// Resolve `OperandInternalRef`.
    pub fn resolve_operand(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: OperandInternalRef,
    ) -> Operand {
        return self.create_and_resolve_operand(internal_bitcode, internal_reference);
    }

    /// Resolve `SectionNameInternalRef`.
    pub fn resolve_section_name(
        &mut self,
        bitcode: &InternalBitcode,
        index: SectionNameIndex,
    ) -> SectionNameRef {
        if let Some(reference) = self.section_names.get(&index) {
            return reference.clone();
        }

        return self.create_and_resolve_section_name(bitcode, index);
    }

    /// Resolve `TypeInternalRef`.
    pub fn resolve_type(&mut self, internal_reference: TypeInternalRef) -> TypeRef {
        if let Some(reference) = self
            .types
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_type(internal_reference);
    }
}
