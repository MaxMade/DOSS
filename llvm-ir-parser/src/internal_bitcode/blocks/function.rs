//! (Internal) LLVM Representation of a function.

use crate::error;
use crate::internal_bitcode::basic_block;
use crate::internal_bitcode::basic_block::BasicBlock;
use crate::internal_bitcode::bitcode::Bitcode;
use crate::internal_bitcode::blocks::attribute;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::blocks::section_name::SectionNameIndex;
use crate::internal_bitcode::instructions::instruction::Instruction;
use crate::internal_bitcode::local_variable::LocalVariable;
use crate::internal_bitcode::local_variable::LocalVariableIndex;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::storage::Index;
use crate::parser::bitcode_reader;
use crate::parser::codes;

use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;

use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::fmt::Display;
use core::marker::PhantomData;

/// Module Function
///
/// See [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
#[derive(Debug, Clone)]
pub struct FunctionDeclaration {
    /// **Internal** offset within string table.
    pub(crate) strtab_offset: usize,
    /// **Internal** size within string table.
    pub(crate) strtab_size: usize,

    /// Function identifier.
    pub identifier: String,
    /// Parameter list.
    pub parameters: Vec<LocalVariableIndex>,
    /// Variadic flag.
    pub variadic: bool,
    /// Pointer type (function are treated much like opaque pointers)
    pub ty: ty::TypeInternalRef,
    /// Function type.
    pub fn_ty: ty::TypeInternalRef,
    /// Return type.
    pub ret_ty: ty::TypeInternalRef,
    /// Calling convention.
    pub calling_convention: codes::calling_convention::CallingConventionCode,
    /// Function prototype flag.
    pub prototype: bool,
    /// Alignment
    pub alignment: usize,
    /// Linkage.
    pub linkage: codes::linkage_code::LinkageCode,
    /// Visibility.
    pub visibility: codes::visibility_code::VisibilityCode,
    /// Encoding of unnamed address attribute.
    pub unnamed_addr: codes::unnamed_addr_code::UnnamedAddrCode,
    /// DLL storage class.
    pub dll_storage_class: codes::dll_storage_class_clode::DLLStorageClassCode,
    /// Compat encoding.
    pub compat: usize,
    /// preemption specifier.
    pub preemption_specifier: codes::preemption_specifier_code::PreemptionSpecifierCode,
    /// Section Name index.
    pub section: Option<SectionNameIndex>,

    /// Function attributes.
    pub attributes: Vec<attribute::Attribute>,
    /// Return value attributes.
    pub ret_attributes: Vec<attribute::Attribute>,

    /// Optional index to implementation.
    pub implementation: Option<FunctionIndex>,
}

/// Module Function
///
/// See [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
#[derive(Debug, Clone)]
pub struct Function {
    /// List of local variables (excluding parameters).
    pub declaration: FunctionDeclarationIndex,

    /// List of local variables (excluding parameters).
    pub local_variables: VecDeque<LocalVariableIndex>,

    /// Instruction list.
    pub instructions: Vec<Instruction>,

    /// List of basic blocks.
    pub basic_blocks: Vec<basic_block::BasicBlock>,
}

impl FunctionDeclaration {
    /// Set identifier of `Function`.
    ///
    /// * `identifier`: Target identifier
    pub(crate) fn set_identifier(&mut self, identifier: String) {
        self.identifier = identifier;
    }
}

impl Function {
    /// Create a new function.
    pub fn new(declaration: FunctionDeclarationIndex) -> Self {
        Self {
            declaration,
            local_variables: VecDeque::new(),
            instructions: Vec::new(),
            basic_blocks: Vec::new(),
        }
    }

    /// Add instruction to function sequence.
    pub fn add_instruction(&mut self, instruction: Instruction) {
        self.instructions.push(instruction.clone());

        /* Add initial basic block if necessary */
        if self.basic_blocks.len() == 0 {
            let basic_block = basic_block::BasicBlock::new(0);
            self.basic_blocks.push(basic_block);
        }

        let basic_block = self.basic_blocks.last().unwrap();

        /* Append new basic block (if necessary) */
        if let Some(last_instruction) = basic_block.instructions.last() {
            if last_instruction.is_terminator() {
                let basic_block = basic_block::BasicBlock::new(self.basic_blocks.len());
                self.basic_blocks.push(basic_block);
            }
        }

        let basic_block = self.basic_blocks.last_mut().unwrap();
        basic_block.instructions.push(instruction);
    }

    /// Get last added [`Instruction`].
    pub fn last_instruction(&self) -> Option<&Instruction> {
        if let Some(basic_block) = self.basic_blocks.last() {
            return basic_block.instructions.last();
        }
        return None;
    }

    /// Get last added [`Instruction`].
    pub fn last_instruction_mut(&mut self) -> Option<&mut Instruction> {
        if let Some(basic_block) = self.basic_blocks.last_mut() {
            return basic_block.instructions.last_mut();
        }
        return None;
    }

    /// Get predecessors of provided basic block.
    ///
    /// * `basic_block`: Basic block.
    pub fn get_predecessors<'a>(
        &'a self,
        basic_block: &'a BasicBlock,
    ) -> impl Iterator<Item = &'a BasicBlock> + 'a {
        assert!(&basic_block.id < &self.basic_blocks.len());
        let ret = self
            .basic_blocks
            .iter()
            .filter(|bb| basic_block.predecessors.contains(&bb.id));
        ret
    }

    /// Get predecessors of provided basic block.
    ///
    /// * `basic_block`: Basic block.
    pub fn get_successors<'a>(
        &'a self,
        basic_block: &'a BasicBlock,
    ) -> impl Iterator<Item = &'a BasicBlock> + 'a {
        assert!(&basic_block.id < &self.basic_blocks.len());
        let ret = self
            .basic_blocks
            .iter()
            .filter(|bb| basic_block.successors.contains(&bb.id));
        ret
    }
}

impl Display for FunctionDeclaration {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "@{}", self.identifier)
    }
}

impl Display for Function {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "@{}", self.declaration)
    }
}

impl<'a> ProcessRecord<Function> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated record within `MODULE` block.
    ///
    /// * `record`: Unabbreviated record
    ///
    /// # Errors
    ///
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    /// * [UnknownType](crate::error::ParserError::UnknownType)
    /// * [UnknownParameter](crate::error::ParserError::UnknownParameter)
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [InvalidCallingConventionCode](crate::error::ParserError::InvalidCallingConventionCode)
    /// * [InvalidLinkageCode](crate::error::ParserError::InvalidLinkageCode)
    /// * [InvalidVisibilityCode](crate::error::ParserError::InvalidVisibilityCode)
    /// * [InvalidUnnamedAddrCode](crate::error::ParserError::InvalidUnnamedAddrCode)
    /// * [InvalidDLLStorageClassCode](crate::error::ParserError::InvalidDLLStorageClassCode)
    /// * [InvalidPreemptionSpecifierCode](crate::error::ParserError::InvalidPreemptionSpecifierCode)
    fn process_unabbrev_record(
        &mut self,
        bitcode: &mut Bitcode,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Function>, error::ParserError> {
        /* Try to parse strtab_offset */
        let strtab_offset = match record.operands.get(0) {
            Some(strtab_offset) => *strtab_offset,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table offset of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to parse strtab_size */
        let strtab_size = match record.operands.get(1) {
            Some(strtab_size) => *strtab_size,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table size of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to parse type */
        let type_idx = match record.operands.get(2) {
            Some(type_idx) => *type_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read type index of function entry: {}", error);

                return Err(error);
            }
        };

        let ty = match self.get_type(bitcode, type_idx) {
            Some(ty) => ty.clone(),
            None => {
                let error = error::ParserError::UnknownType;
                log::error!("Unable to parse type of function entry: {}", error);

                return Err(error);
            }
        };

        let (ret_ty, param_tys, variadic) = match &*ty.as_ref() {
            ty::Type::Function {
                ret_ty,
                param_tys,
                variadic,
            } => (ret_ty.clone(), param_tys.clone(), variadic.clone()),
            _ => {
                let error = error::ParserError::UnknownType;
                log::error!("Unable to parse type of function parameter: {}", error);

                return Err(error);
            }
        };

        /* Try to parse calling convention */
        let calling_convention = match record.operands.get(3) {
            Some(calling_convention) => *calling_convention,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read calling convention of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        let calling_convention =
            match codes::calling_convention::CallingConventionCode::try_from(calling_convention) {
                Ok(calling_convention) => calling_convention,
                Err(error) => {
                    log::error!(
                        "Unable to parse calling convention of function entry: {}",
                        error
                    );

                    return Err(error);
                }
            };

        /* Try to parse prototype flag */
        let prototype = match record.operands.get(4) {
            Some(prototype) => *prototype != 0,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read prototype flag of function entry: {}", error);

                return Err(error);
            }
        };

        /* Try to parse linkage */
        let linkage = match record.operands.get(5) {
            Some(linkage) => *linkage,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read linkage type of function entry: {}", error);

                return Err(error);
            }
        };
        let linkage = match codes::linkage_code::LinkageCode::try_from(linkage) {
            Ok(linkage) => linkage,
            Err(error) => {
                log::error!("Unable to parse linkage type of function entry: {}", error);

                return Err(error);
            }
        };

        /* Try to parse param_attr */
        let param_attr = match record.operands.get(6) {
            Some(param_attr) => *param_attr,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!(
                    "Unable to read parameter attribute index of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to parse alignment */
        let alignment = match record.operands.get(7) {
            Some(alignment) => 1 << (alignment.saturating_sub(1)),
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!(
                    "Unable to read parameter attribute index of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to parse section */
        let section = match record.operands.get(8) {
            Some(section) => *section,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!("Unable to read section of function entry: {}", error);

                return Err(error);
            }
        };
        let section = match section {
            0 => None,
            idx => unsafe { Some(Index::from_raw(idx - 1)) },
        };

        /* Try to parse visibility */
        let visibility = match record.operands.get(9) {
            Some(visibility) => *visibility,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read visibility type of function entry: {}",
                    error
                );

                return Err(error);
            }
        };
        let visibility = match codes::visibility_code::VisibilityCode::try_from(visibility) {
            Ok(visibility) => visibility,
            Err(error) => {
                log::error!(
                    "Unable to parse visibility type of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to parse garbage collector index (within MODULE_CODE_GCNAME entries) */
        let _ = match record.operands.get(10) {
            Some(gc_idx) => *gc_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read garbage collection index of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to parse unnamed address */
        let unnamed_addr = match record.operands.get(11) {
            Some(unnamed_addr) => *unnamed_addr,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read unnamed address attribute of function entry: {}",
                    error
                );

                return Err(error);
            }
        };
        let unnamed_addr = match codes::unnamed_addr_code::UnnamedAddrCode::try_from(unnamed_addr) {
            Ok(unnamed_addr) => unnamed_addr,
            Err(error) => {
                log::error!(
                    "Unable to parse unnamed address of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to proglogue_data index */
        let _ = match record.operands.get(12) {
            Some(prologue_data_idx) => *prologue_data_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read prologue data index of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to parse dll storage class */
        let dll_storage_class = match record.operands.get(13) {
            Some(dll_storage_class) => *dll_storage_class,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read DLL storage class type of function entry: {}",
                    error
                );

                return Err(error);
            }
        };
        let dll_storage_class = match codes::dll_storage_class_clode::DLLStorageClassCode::try_from(
            dll_storage_class,
        ) {
            Ok(dll_storage_class) => dll_storage_class,
            Err(error) => {
                log::error!(
                    "Unable to parse DLL storage class of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to parse compat */
        let compat = match record.operands.get(14) {
            Some(compat) => *compat,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read compat of function entry: {}", error);

                return Err(error);
            }
        };

        /* Try to prefix_data index */
        let _ = match record.operands.get(15) {
            Some(prefix_data_idx) => *prefix_data_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read prefix data index of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to personality function index */
        let _ = match record.operands.get(16) {
            Some(personality_fn_idx) => *personality_fn_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read personality function index of function entry: {}",
                    error
                );

                return Err(error);
            }
        };

        /* Try to preemption specifier */
        let preemption_specifier = match record.operands.get(17) {
            Some(preemption_specifier) => *preemption_specifier,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read preemption specifier of function entry: {}",
                    error
                );

                return Err(error);
            }
        };
        let preemption_specifier =
            match codes::preemption_specifier_code::PreemptionSpecifierCode::try_from(
                preemption_specifier,
            ) {
                Ok(preemption_specifier) => preemption_specifier,
                Err(error) => {
                    log::error!(
                        "Unable to parse preemption specifier of function entry: {}",
                        error
                    );

                    return Err(error);
                }
            };

        /* Parse parameters */
        let mut params = Vec::new();
        for param_ty in param_tys.iter() {
            let parameter = match LocalVariable::new(params.len(), param_ty.clone()) {
                Ok(parameter) => parameter,
                Err(error) => {
                    log::error!(
                        "Unable to create local variable for function parameter: {}",
                        error
                    );

                    return Err(error);
                }
            };
            let index = bitcode.local_variables.add(parameter);
            params.push(index);
        }

        /* Add attributes */
        let mut attributes = Vec::new();
        let mut ret_attributes = Vec::new();
        if param_attr != 0 {
            if let Some(attrs) = self.attributes.get(param_attr - 1) {
                for attr in attrs.iter() {
                    match attr.target {
                        attribute::AttributeGroupTarget::ReturnValue => {
                            ret_attributes.extend(attr.attributes.iter().cloned());
                        }
                        attribute::AttributeGroupTarget::Function => {
                            attributes.extend(attr.attributes.iter().cloned());
                        }
                        attribute::AttributeGroupTarget::Parameter(idx) => {
                            let parameter = match params.get(idx) {
                                Some(parameter) => bitcode.local_variables.get_mut(*parameter),
                                None => {
                                    let error = error::ParserError::UnknownParameter;
                                    log::error!(
                                        "Unable to assign attribute to function parameter: {}",
                                        error
                                    );
                                    return Err(error);
                                }
                            };

                            parameter.attributes.extend(
                                attr.attributes
                                    .iter()
                                    .filter(|a| {
                                        if **a != attribute::Attribute::StructRet {
                                            /* BUG: The `sret` attribute is currently ignored... */
                                            log::warn!(
                                                "TODO: The sret attribute is currently ignored!"
                                            );
                                            return true;
                                        }
                                        return false;
                                    })
                                    .filter(|a| {
                                        if **a != attribute::Attribute::ByRef {
                                            /* BUG: The `byref` attribute is currently ignored... */
                                            log::warn!(
                                                "TODO: The byref attribute is currently ignored!"
                                            );
                                            return true;
                                        }
                                        return false;
                                    })
                                    .filter(|a| {
                                        if **a != attribute::Attribute::ByVal {
                                            /* BUG: The `byval` attribute is currently ignored... */
                                            log::warn!(
                                                "TODO: The byval attribute is currently ignored!"
                                            );
                                            return true;
                                        }
                                        return false;
                                    })
                                    .cloned(),
                            );
                        }
                        attribute::AttributeGroupTarget::Type(_ty) => {
                            log::warn!("Type Attributes are currently unsupported!")
                        }
                    }
                }
            }
        }
        let mut parameters = Vec::new();
        for param in params {
            parameters.push(param.clone());
        }

        // Create a forward reference to the function
        let function_index = match prototype {
            true => None,
            false => Some(bitcode.functions.add(Function {
                // XXX: Create function with **invalid** Index
                declaration: unsafe { Index::from_raw(0) },
                local_variables: VecDeque::new(),
                instructions: Vec::new(),
                basic_blocks: Vec::new(),
            })),
        };

        let declaration = FunctionDeclaration {
            strtab_offset,
            strtab_size,

            identifier: "?".to_string(),
            parameters,
            variadic,
            ty: ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 }),
            fn_ty: ty,
            ret_ty,
            calling_convention,
            prototype,
            alignment,
            linkage,
            visibility,
            unnamed_addr,
            dll_storage_class,
            compat,
            preemption_specifier,

            attributes,
            ret_attributes,
            section,

            implementation: function_index,
        };
        log::debug!("{}", declaration);

        let declaration = bitcode.function_declarations.add(declaration);

        if let Some(idx) = function_index {
            let function = Function {
                declaration,
                local_variables: VecDeque::new(),
                instructions: Vec::new(),
                basic_blocks: Vec::new(),
            };
            bitcode.functions[idx] = function;
        }

        let operand = operand::Operand::Function(declaration);
        self.add_operand(operand);

        return Ok(PhantomData::default());
    }
}

impl InternalTyped for FunctionDeclaration {
    fn typed(&self, _: &Bitcode) -> ty::TypeInternalRef {
        self.ty.clone()
    }
}

impl InternalTyped for Function {
    fn typed(&self, bitcode: &Bitcode) -> ty::TypeInternalRef {
        let declaration = bitcode.function_declarations.get(self.declaration);
        declaration.ty.clone()
    }
}

/// [`Index`] into [`Storage<FunctionDeclaration>`](crate::internal_bitcode::storage::Storage).
pub type FunctionDeclarationIndex = Index<FunctionDeclaration>;

/// [`Index`] into [`Storage<Function>`](crate::internal_bitcode::storage::Storage).
pub type FunctionIndex = Index<Function>;
