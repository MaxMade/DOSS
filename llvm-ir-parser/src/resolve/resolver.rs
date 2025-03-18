//! Resolve whole bitcode module.

use alloc::collections::btree_map::IntoValues;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::bitcode::asm::Asm;
use crate::bitcode::bitcode::Bitcode;
use crate::bitcode::function::FunctionWeakRef;
use crate::bitcode::operand::Operand;
use crate::internal_bitcode::basic_block::BasicBlock as InternalBasicBlock;
use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::blocks::comdat::ComdatIndex;
use crate::internal_bitcode::blocks::constant::Constant as InternalConstant;
use crate::internal_bitcode::blocks::constant::ConstantIndex;
use crate::internal_bitcode::blocks::function::FunctionDeclarationIndex;
use crate::internal_bitcode::blocks::global_variable::GlobalVariableIndex;
use crate::internal_bitcode::blocks::metadata::MetadataIndex;
use crate::internal_bitcode::blocks::r#type::Type as InternalType;
use crate::internal_bitcode::blocks::r#type::TypeInternalRef;
use crate::internal_bitcode::blocks::section_name::SectionNameIndex;
use crate::internal_bitcode::instructions::instruction::Instruction as InternalInstruction;
use crate::internal_bitcode::local_variable::LocalVariableIndex;
use crate::internal_bitcode::operand::OperandInternalRef;

use crate::internal_bitcode::reference::InternalReference;

use crate::bitcode::basic_block::BasicBlockRef;
use crate::bitcode::comdat::ComdatRef;
use crate::bitcode::constant::ConstantRef;
use crate::bitcode::function::FunctionRef;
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
    pub(in crate::resolve) comdats: BTreeMap<ComdatIndex, ComdatRef>,

    pub(in crate::resolve) constants: BTreeMap<ConstantIndex, ConstantRef>,

    pub(in crate::resolve) functions: BTreeMap<FunctionDeclarationIndex, FunctionRef>,

    pub(in crate::resolve) function_operands: BTreeMap<FunctionDeclarationIndex, FunctionWeakRef>,

    pub(in crate::resolve) global_variables: BTreeMap<GlobalVariableIndex, GlobalVariableRef>,

    pub(in crate::resolve) local_variables: BTreeMap<LocalVariableIndex, LocalVariableRef>,

    pub(in crate::resolve) metadata: BTreeMap<MetadataIndex, MetadataRef>,
    pub(in crate::resolve) named_metadata: BTreeMap<String, MetadataRef>,
    pub(in crate::resolve) metadata_ids: BTreeMap<MetadataIndex, MetadataRef>,

    pub(in crate::resolve) section_names: BTreeMap<SectionNameIndex, SectionNameRef>,

    pub(in crate::resolve) types: BTreeMap<LookupWrapper<InternalType>, TypeRef>,
}

impl BitcodeResolver {
    /// Create a new `BitcodeResolver` instance
    pub const fn new() -> Self {
        Self {
            comdats: BTreeMap::new(),
            constants: BTreeMap::new(),
            functions: BTreeMap::new(),
            function_operands: BTreeMap::new(),
            global_variables: BTreeMap::new(),
            local_variables: BTreeMap::new(),
            metadata: BTreeMap::new(),
            named_metadata: BTreeMap::new(),
            metadata_ids: BTreeMap::new(),
            section_names: BTreeMap::new(),
            types: BTreeMap::new(),
        }
    }

    fn take_btreemap<K, V>(map: &mut BTreeMap<K, V>) -> BTreeMap<K, V> {
        let mut tmp = BTreeMap::new();
        core::mem::swap(&mut tmp, map);
        tmp
    }

    fn take_values<K, V>(map: &mut BTreeMap<K, V>) -> IntoValues<K, V> {
        let mut tmp = BTreeMap::new();
        core::mem::swap(&mut tmp, map);

        tmp.into_values()
    }

    /// Resolve (internal) `Bitcode`.
    pub fn resolve_bitcode(&mut self, internal_bitcode: InternalBitcode) -> Bitcode {
        /* Step 1: resolve Metadata */
        let mut internal_bitcode = internal_bitcode;

        internal_bitcode.metadata.for_each(|index, _| {
            self.resolve_metadata(&internal_bitcode, index);
        });
        internal_bitcode.metadata.clear();

        for (name, index) in &internal_bitcode.named_metadata {
            let reference = self.resolve_metadata(&internal_bitcode, *index);
            self.named_metadata.insert(name.clone(), reference);
        }
        internal_bitcode.named_metadata.clear();

        let mut metadata_by_id = BTreeMap::new();
        for metadata in self.metadata.values().chain(self.named_metadata.values()) {
            if let Some(id) = metadata.id() {
                metadata_by_id.insert(id, metadata.clone());
            }
        }

        /* Step 2: resolve Functions */
        for function in internal_bitcode.functions.iter() {
            self.resolve_function_operand(&internal_bitcode, function.declaration);
        }

        internal_bitcode.functions.for_each(|_, internal_function| {
            self.resolve_function(&internal_bitcode, internal_function.declaration);
        });

        internal_bitcode.function_declarations.for_each(|index, _| {
            self.resolve_function(&internal_bitcode, index);
        });

        internal_bitcode.functions.clear();
        internal_bitcode.function_declarations.clear();

        /* Step 3: resolve assembler */
        let assembler: Vec<_> = internal_bitcode
            .assembler
            .iter()
            .map(|asm| Asm {
                assembler: asm.assembler.clone(),
            })
            .collect();
        internal_bitcode.assembler.clear();

        /* Step 4: resolve types */
        for internal_ty in internal_bitcode.types.iter() {
            self.resolve_type(internal_ty.clone());
        }
        internal_bitcode.types.clear();

        /* Step 5: resolve global variables */
        internal_bitcode.global_variables.for_each(|index, _| {
            self.resolve_global_variable(&internal_bitcode, index);
        });
        internal_bitcode.global_variables.clear();

        /* Step 6: resolve constants */
        internal_bitcode.constants.for_each(|index, constant| {
            if !matches!(constant, InternalConstant::SetType { .. }) {
                self.resolve_constant(&internal_bitcode, index);
            }
        });
        internal_bitcode.constants.clear();

        /* Step 7: resolve comdats */
        internal_bitcode.comdats.for_each(|index, _| {
            self.resolve_comdat(&internal_bitcode, index);
        });
        internal_bitcode.comdats.clear();

        /* Step 8: split function and declarations */
        let mut functions = Vec::new();
        let mut declared_functions = Vec::new();
        for function in Self::take_values(&mut self.functions) {
            if !function.as_ref().prototype {
                functions.push(function.clone());
            }
            declared_functions.push(function);
        }

        Bitcode {
            producer: internal_bitcode.producer.clone(),
            epoch: internal_bitcode.epoch.clone(),
            version: internal_bitcode.version.clone(),
            triple: internal_bitcode.triple.clone(),
            data_layout: internal_bitcode.data_layout.clone(),
            source_filename: internal_bitcode.source_filename.clone(),
            vstoffset: internal_bitcode.vstoffset.clone(),
            assembler,
            types: Self::take_values(&mut self.types).collect(),
            global_variables: Self::take_values(&mut self.global_variables).collect(),
            functions,
            declared_functions,
            constants: Self::take_values(&mut self.constants).collect(),
            metadata: Self::take_values(&mut self.metadata).collect(),
            named_metadata: Self::take_btreemap(&mut self.named_metadata),
            metadata_by_id,
            comdats: Self::take_values(&mut self.comdats).collect(),
        }
    }

    /// Resolve `BasicBlockInternalRef`.
    pub fn resolve_basic_block(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_basicblock: &InternalBasicBlock,
    ) -> BasicBlockRef {
        return self.create_and_resolve_basic_blocks(internal_bitcode, internal_basicblock);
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
    pub fn resolve_function_operand(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: FunctionDeclarationIndex,
    ) -> FunctionWeakRef {
        if let Some(reference) = self.function_operands.get(&index) {
            return reference.clone();
        }

        return self.create_and_resolve_function_operand(internal_bitcode, index);
    }

    /// Resolve `FunctionDeclaraion`.
    pub fn resolve_function(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: FunctionDeclarationIndex,
    ) -> FunctionRef {
        if let Some(reference) = self.functions.get(&index) {
            return reference.clone();
        }

        return self.create_and_resolve_function(internal_bitcode, index);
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
        internal_instruction: &InternalInstruction,
    ) -> InstructionRef {
        return self.create_and_resolve_instruction(internal_bitcode, internal_instruction);
    }

    /// Resolve `LocalVariableInternalRef`.
    pub fn resolve_local_variable(
        &mut self,
        internal_bitcode: &InternalBitcode,
        index: LocalVariableIndex,
    ) -> LocalVariableRef {
        if let Some(reference) = self.local_variables.get(&index) {
            return reference.clone();
        }

        return self.create_and_resolve_local_variable(internal_bitcode, index);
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
