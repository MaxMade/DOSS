//! Resolve whole bitcode module.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::internal_bitcode::basic_block::BasicBlockInternalRef;
use crate::internal_bitcode::blocks::comdat::ComdatInternalRef;
use crate::internal_bitcode::blocks::constant::ConstantInternalRef;
use crate::internal_bitcode::blocks::function::FunctionInternalRef;
use crate::internal_bitcode::blocks::global_variable::GlobalVariableInternalRef;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::TypeInternalRef;
use crate::internal_bitcode::blocks::section_name::SectionNameInternalRef;
use crate::internal_bitcode::instructions::instruction::InstructionInternalRef;
use crate::internal_bitcode::local_variable::LocalVariableInternalRef;
use crate::internal_bitcode::operand::OperandInternalRef;
use crate::internal_bitcode::reference::InternalReference;
use crate::{bitcode, internal_bitcode};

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
    pub(in crate::resolve) basic_blocks:
        BTreeMap<LookupWrapper<internal_bitcode::basic_block::BasicBlock>, BasicBlockRef>,

    pub(in crate::resolve) comdats:
        BTreeMap<LookupWrapper<internal_bitcode::blocks::comdat::Comdat>, ComdatRef>,

    pub(in crate::resolve) constants:
        BTreeMap<LookupWrapper<internal_bitcode::blocks::constant::Constant>, ConstantRef>,

    pub(in crate::resolve) functions:
        BTreeMap<LookupWrapper<internal_bitcode::blocks::function::Function>, FunctionRef>,

    pub(in crate::resolve) function_operands:
        BTreeMap<LookupWrapper<internal_bitcode::blocks::function::Function>, FunctionWeakRef>,

    pub(in crate::resolve) global_variables: BTreeMap<
        LookupWrapper<internal_bitcode::blocks::global_variable::GlobalVariable>,
        GlobalVariableRef,
    >,

    pub(in crate::resolve) instructions: BTreeMap<
        LookupWrapper<internal_bitcode::instructions::instruction::Instruction>,
        InstructionRef,
    >,

    pub(in crate::resolve) local_variables:
        BTreeMap<LookupWrapper<internal_bitcode::local_variable::LocalVariable>, LocalVariableRef>,

    pub(in crate::resolve) metadata:
        BTreeMap<LookupWrapper<internal_bitcode::blocks::metadata::Metadata>, MetadataRef>,
    pub(in crate::resolve) metadata_ids:
        BTreeMap<LookupWrapper<internal_bitcode::blocks::metadata::Metadata>, MetadataRef>,

    pub(in crate::resolve) section_names: BTreeMap<
        LookupWrapper<internal_bitcode::blocks::section_name::SectionName>,
        SectionNameRef,
    >,

    pub(in crate::resolve) types:
        BTreeMap<LookupWrapper<internal_bitcode::blocks::r#type::Type>, TypeRef>,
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
    pub fn resolve_bitcode(
        &mut self,
        internal_bitcode: internal_bitcode::bitcode::Bitcode,
    ) -> bitcode::bitcode::Bitcode {
        // XXX: Reslove functions operands first
        for function in internal_bitcode.functions.iter() {
            self.resolve_function_operand(function.clone());
        }

        let instructions: Vec<_> = internal_bitcode
            .instructions
            .iter()
            .map(|instr| self.resolve_instruction(instr.clone()))
            .collect();

        let assembler: Vec<_> = internal_bitcode
            .assembler
            .iter()
            .map(|asm| bitcode::asm::Asm {
                assembler: asm.assembler.clone(),
            })
            .collect();

        let types: Vec<_> = internal_bitcode
            .types
            .iter()
            .map(|ty| self.resolve_type(ty.clone()))
            .collect();

        let global_variables: Vec<_> = internal_bitcode
            .global_variables
            .iter()
            .map(|global_var| self.resolve_global_variable(global_var.clone()))
            .collect();

        let functions: Vec<_> = internal_bitcode
            .functions
            .iter()
            .map(|func| self.resolve_function(func.clone()))
            .collect();

        let declared_functions: Vec<_> = internal_bitcode
            .declared_functions
            .iter()
            .map(|func| self.resolve_function(func.clone()))
            .collect();

        let constants: Vec<_> = internal_bitcode
            .constants
            .iter()
            .filter(|constant| {
                if let internal_bitcode::blocks::constant::Constant::SetType { .. } =
                    &*constant.as_ref()
                {
                    return false;
                }
                return true;
            })
            .map(|constant| self.resolve_constant(constant.clone()))
            .collect();

        let mut metadata: Vec<_> = internal_bitcode
            .metadata
            .iter()
            .map(|metadata| self.resolve_metadata(metadata.clone()))
            .collect();
        metadata.sort_by(|a, b| a.cmp(b));

        let named_metadata: BTreeMap<_, _> = internal_bitcode
            .named_metadata
            .iter()
            .map(|(name, metadata)| (name.clone(), self.resolve_metadata(metadata.clone())))
            .collect();

        let mut metadata_by_id = BTreeMap::new();
        for metadata in metadata.iter().chain(named_metadata.values()) {
            if let Some(id) = metadata.id() {
                metadata_by_id.insert(id, metadata.clone());
            }
        }

        let comdats: Vec<_> = internal_bitcode
            .comdats
            .iter()
            .map(|comdat| self.resolve_comdat(comdat.clone()))
            .collect();

        bitcode::bitcode::Bitcode {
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
        internal_reference: BasicBlockInternalRef,
    ) -> BasicBlockRef {
        if let Some(reference) = self
            .basic_blocks
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_basic_blocks(internal_reference);
    }

    /// Resolve `ComdatInternalRef`.
    pub fn resolve_comdat(&mut self, internal_reference: ComdatInternalRef) -> ComdatRef {
        if let Some(reference) = self
            .comdats
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        todo!();
    }

    /// Resolve `ConstantInternalRef`.
    pub fn resolve_constant(&mut self, internal_reference: ConstantInternalRef) -> ConstantRef {
        if let Some(reference) = self
            .constants
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_constant(internal_reference);
    }

    /// Resolve `FunctionInternalRef`.
    pub fn resolve_function(&mut self, internal_reference: FunctionInternalRef) -> FunctionRef {
        if let Some(reference) = self
            .functions
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_function(internal_reference);
    }

    /// Resolve `FunctionInternalRef`.
    pub fn resolve_function_operand(
        &mut self,
        internal_reference: FunctionInternalRef,
    ) -> FunctionWeakRef {
        if let Some(reference) = self
            .function_operands
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_function_operand(internal_reference);
    }

    /// Resolve `GlobalVariableInternalRef`.
    pub fn resolve_global_variable(
        &mut self,
        internal_reference: GlobalVariableInternalRef,
    ) -> GlobalVariableRef {
        if let Some(reference) = self
            .global_variables
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_global_variable(internal_reference);
    }

    /// Resolve `InstructionInternalRef`.
    pub fn resolve_instruction(
        &mut self,
        internal_reference: InstructionInternalRef,
    ) -> InstructionRef {
        if let Some(reference) = self
            .instructions
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_instruction(internal_reference);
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
    pub fn resolve_metadata(&mut self, internal_reference: MetadataInternalRef) -> MetadataRef {
        return self.create_and_resolve_metadata(internal_reference);
    }

    /// Resolve `OperandInternalRef`.
    pub fn resolve_operand(
        &mut self,
        internal_reference: OperandInternalRef,
    ) -> bitcode::operand::Operand {
        return self.create_and_resolve_operand(internal_reference);
    }

    /// Resolve `SectionNameInternalRef`.
    pub fn resolve_section_name(
        &mut self,
        internal_reference: SectionNameInternalRef,
    ) -> SectionNameRef {
        if let Some(reference) = self
            .section_names
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        return self.create_and_resolve_section_name(internal_reference);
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
