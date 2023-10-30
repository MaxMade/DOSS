//! LLVM Representation of a function.

use crate::internal_bitcode::bitcode::DumpIR;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::health_check::CheckHealth;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::program_counter::ProgramCounter;

use alloc::string::ToString;

use alloc::collections::btree_set::BTreeSet;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Display;
use core::hash::Hash;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::basic_block;
use crate::internal_bitcode::blocks::attribute;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::local_variable;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::reference;
use crate::parser::bitcode_reader;
use crate::parser::codes;

use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;

/// Module Function
///
/// See [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
#[derive(Debug, Clone)]
pub struct Function {
    /// **Internal** offset within string table.
    #[allow(dead_code)]
    pub(crate) strtab_offset: usize,
    /// **Internal** size within string table.
    #[allow(dead_code)]
    pub(crate) strtab_size: usize,
    /// **Internal** section index within `MODULE_CODE_SECTIONNAME` entries (if non-zero).
    #[allow(dead_code)]
    pub(crate) section_idx: usize,
    /// **Internal** garbage collection index within `MODULE_CODE_GCNAME` entries (if non-zero).
    #[allow(dead_code)]
    pub(crate) gc_idx: usize,
    /// **Internal** prologue data index (if non-zero).
    #[allow(dead_code)]
    pub(crate) prologue_data_idx: usize,
    /// **Internal** prefix data index (if non-zero).
    #[allow(dead_code)]
    pub(crate) prefix_data_idx: usize,
    /// **Internal** personality function (in non-zero).
    #[allow(dead_code)]
    pub(crate) personality_fn_idx: usize,

    /// Function identifier.
    pub identifier: String,
    /// Parameter list.
    pub parameters: Vec<local_variable::LocalVariableInternalRef>,
    /// Variadic flag.
    pub variadic: bool,
    /// List of local variables (excluding parameters).
    pub local_variables: VecDeque<local_variable::LocalVariableInternalRef>,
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
    /// Instruction list.
    pub instructions: Vec<instruction::InstructionInternalRef>,
    /// List of basic blocks.
    pub basic_blocks: Vec<basic_block::BasicBlockInternalRef>,

    /// Function attributes.
    pub attributes: Vec<attribute::Attribute>,
    /// Return value attributes.
    pub ret_attributes: Vec<attribute::Attribute>,
}

impl DumpIR for Function {
    fn dump_ir(&self, writer: &mut dyn core::fmt::Write) {
        /* Dump Function Attributes */
        let attributes: Vec<String> = self.attributes.iter().map(|e| e.to_string()).collect();
        writer
            .write_fmt(format_args!("; Function Attrs: {}", attributes.join(", ")))
            .unwrap();

        writer.write_char('\n').unwrap();

        /* Dump Function Signature */
        let parameters: Vec<String> = self
            .parameters
            .iter()
            .map(|e| {
                let e = e.as_ref();
                let parameter_attributes: Vec<String> =
                    e.attributes.iter().map(|e| e.clone().to_string()).collect();
                alloc::fmt::format(core::format_args!(
                    "{} {} {}",
                    e.ty,
                    parameter_attributes.join(" "),
                    e
                ))
            })
            .collect();

        if self.prototype {
            writer.write_str("declare ").unwrap();
        } else {
            writer.write_str("define ").unwrap();
        }
        writer
            .write_fmt(format_args!(
                "{} {} {}({}",
                self.preemption_specifier,
                self.ret_ty,
                self,
                parameters.join(", ")
            ))
            .unwrap();

        if self.variadic {
            if self.parameters.len() > 0 {
                writer.write_str(", ").unwrap();
            }
            writer.write_str("...").unwrap();
        }

        writer.write_char(')').unwrap();

        /* Dump IR Code (if possible) */
        if self.prototype {
            writer.write_str(";\n").unwrap();
        } else {
            writer.write_str(" {\n").unwrap();
            for basic_block in self.basic_blocks.iter() {
                match basic_block.as_ref().get_id() {
                    0 => { /* Nothing to do here */ }
                    x => {
                        writer.write_fmt(format_args!("  {}:\n", x)).unwrap();
                    }
                }
                for instruction in basic_block.as_ref().instructions.iter().map(|e| e.as_ref()) {
                    writer
                        .write_fmt(format_args!("    {}\n", instruction))
                        .unwrap();
                }
            }
            writer.write_str("}\n").unwrap();
        }

        writer.write_char('\n').unwrap();
    }
}

impl Function {
    /// Create a new function.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::blocks::function::Function;
    /// use llvm_ir_parser::bitcode::blocks::r#type::{Type,TypeRef};
    /// use llvm_ir_parser::parser::codes::calling_convention::CallingConventionCode;
    /// use llvm_ir_parser::parser::codes::linkage_code::LinkageCode;
    /// use llvm_ir_parser::parser::codes::visibility_code::VisibilityCode;
    /// use llvm_ir_parser::parser::codes::unnamed_addr_code::UnnamedAddrCode;
    /// use llvm_ir_parser::parser::codes::dll_storage_class_clode::DLLStorageClassCode;
    /// use llvm_ir_parser::parser::codes::preemption_specifier_code::PreemptionSpecifierCode;
    ///
    /// let fn_ty = TypeRef::new(Type::Function {
    ///     variadic: false,
    ///     ret_ty: TypeRef::new(Type::Integer { width: 32 }),
    ///     param_tys: vec![]
    /// });
    ///
    /// // Create a function prototype
    /// let function = Function::new(
    ///     "foo".to_string(),
    ///     vec![],
    ///     fn_ty,
    ///     CallingConventionCode::CCC,
    ///     true,
    ///     LinkageCode::External,
    ///     VisibilityCode::Default,
    ///     UnnamedAddrCode::UnnamedAddr,
    ///     DLLStorageClassCode::Default,
    ///     0,
    ///     PreemptionSpecifierCode::DSOPreemptable,
    ///     vec![],
    ///     vec![],
    /// );
    /// ```
    ///
    /// # Panics
    ///
    /// Most of the internal members will be initialized based on the provided type. Hereby, a
    /// function type must be passed. Otherwise, this function will panic.
    pub fn new(
        identifier: String,
        parameters: Vec<local_variable::LocalVariableInternalRef>,
        ty: ty::TypeInternalRef,
        calling_convention: codes::calling_convention::CallingConventionCode,
        prototype: bool,
        linkage: codes::linkage_code::LinkageCode,
        visibility: codes::visibility_code::VisibilityCode,
        unnamed_addr: codes::unnamed_addr_code::UnnamedAddrCode,
        dll_storage_class: codes::dll_storage_class_clode::DLLStorageClassCode,
        compat: usize,
        preemption_specifier: codes::preemption_specifier_code::PreemptionSpecifierCode,
        attributes: Vec<attribute::Attribute>,
        ret_attributes: Vec<attribute::Attribute>,
    ) -> Self {
        let (variadic, ret_ty) = match &*ty.as_ref() {
            ty::Type::Function {
                variadic, ret_ty, ..
            } => (*variadic, ret_ty.clone()),
            _ => panic!("Unable to create a function of type '{}'", ty),
        };

        Self {
            strtab_offset: 0,
            strtab_size: 0,
            section_idx: 0,
            gc_idx: 0,
            prologue_data_idx: 0,
            prefix_data_idx: 0,
            personality_fn_idx: 0,
            identifier,
            parameters,
            variadic,
            local_variables: VecDeque::new(),
            ty: ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 }),
            fn_ty: ty,
            ret_ty,
            calling_convention,
            prototype,
            linkage,
            visibility,
            unnamed_addr,
            dll_storage_class,
            compat,
            preemption_specifier,
            instructions: Vec::new(),
            basic_blocks: Vec::new(),
            attributes,
            ret_attributes,
        }
    }

    /// Set identifier of `Function`.
    ///
    /// * `identifier`: Target identifier
    pub(crate) fn set_identifier(&mut self, identifier: String) {
        self.identifier = identifier;
    }

    /// Add a new local variable to `Function`
    ///
    /// * `ty`: Type of local variable
    pub fn alloc_local_variable(
        &mut self,
        ty: ty::TypeInternalRef,
    ) -> Result<local_variable::LocalVariableInternalRef, error::ParserError> {
        let local_variable = local_variable::LocalVariable {
            identifier: self.parameters.len() + self.local_variables.len(),
            ty,
            attributes: vec![],
        };
        let local_variable = local_variable::LocalVariableInternalRef::new(local_variable);

        self.local_variables.push_front(local_variable.clone());
        Ok(local_variable)
    }

    /// Add instruction to function sequence.
    pub fn add_instruction(&mut self, instruction: instruction::InstructionInternalRef) {
        self.instructions.push(instruction.clone());

        /* Add initial basic block if necessary */
        if self.basic_blocks.len() == 0 {
            let basic_block =
                basic_block::BasicBlockInternalRef::new(basic_block::BasicBlock::new(0));
            self.basic_blocks.push(basic_block);
        }

        let basic_block = self.basic_blocks.last().unwrap().clone();

        /* Get last instruction (if possible) */
        let last_instruction = basic_block.as_ref().instructions.last().map(|e| e.clone());

        /* Append new basic block (if necessary) */
        if let Some(last_instruction) = last_instruction {
            if last_instruction.as_ref().is_terminator() {
                /* XXX: The debugLoc instruction *always* belongs to the previous basic block. */
                match &*instruction.as_ref() {
                    instruction::Instruction::DebugLoc(_) => {
                        basic_block.as_mut().instructions.push(instruction.clone());

                        let basic_block = basic_block::BasicBlockInternalRef::new(
                            basic_block::BasicBlock::new(self.basic_blocks.len()),
                        );
                        self.basic_blocks.push(basic_block);

                        return;
                    }
                    _ => {
                        let basic_block = basic_block::BasicBlockInternalRef::new(
                            basic_block::BasicBlock::new(self.basic_blocks.len()),
                        );
                        self.basic_blocks.push(basic_block.clone());
                    }
                };
            }
        }

        let basic_block = self.basic_blocks.last().unwrap().clone();
        basic_block.as_mut().instructions.push(instruction);
    }

    /// Get predecessors of provided basic block.
    ///
    /// * `basic_block`: Basic block.
    pub fn get_predecessors(
        &self,
        basic_block: basic_block::BasicBlockInternalRef,
    ) -> impl Iterator<Item = basic_block::BasicBlockInternalRef> + '_ {
        assert!(&basic_block.as_ref().id < &self.basic_blocks.len());
        let ret = self
            .basic_blocks
            .iter()
            .cloned()
            .filter(move |bb| basic_block.as_ref().predecessors.contains(&bb.as_ref().id));
        ret
    }

    /// Get predecessors of provided basic block.
    ///
    /// * `basic_block`: Basic block.
    pub fn get_successors(
        &self,
        basic_block: basic_block::BasicBlockInternalRef,
    ) -> impl Iterator<Item = basic_block::BasicBlockInternalRef> + '_ {
        assert!(&basic_block.as_ref().id < &self.basic_blocks.len());
        let ret = self
            .basic_blocks
            .iter()
            .cloned()
            .filter(move |bb| basic_block.as_ref().successors.contains(&bb.as_ref().id));
        ret
    }
}

impl Display for Function {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "@{}", self.identifier)
    }
}

impl Hash for Function {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state);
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

        let ty = match self.get_type(type_idx) {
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

        /* Try to parse section */
        let section = match record.operands.get(7) {
            Some(section) => *section,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!("Unable to read section of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse visibility */
        let visibility = match record.operands.get(8) {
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
        let gc_idx = match record.operands.get(9) {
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
        let unnamed_addr = match record.operands.get(10) {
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
        let prologue_data_idx = match record.operands.get(11) {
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
        let dll_storage_class = match record.operands.get(12) {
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
        let compat = match record.operands.get(13) {
            Some(compat) => *compat,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read compat of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to prefix_data index */
        let prefix_data_idx = match record.operands.get(14) {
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
        let personality_fn_idx = match record.operands.get(15) {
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
        let preemption_specifier = match record.operands.get(16) {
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
            let parameter = match local_variable::LocalVariable::new(params.len(), param_ty.clone())
            {
                Ok(parameter) => parameter,
                Err(error) => {
                    log::error!(
                        "Unable to create local variable for function parameter: {}",
                        error
                    );
                    return Err(error);
                }
            };
            let parameter = local_variable::LocalVariableInternalRef::new(parameter);
            params.push(parameter);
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
                            let parameter = match params.get_mut(idx) {
                                Some(parameter) => parameter,
                                None => {
                                    let error = error::ParserError::UnknownParameter;
                                    log::error!(
                                        "Unable to assign attribute to function parameter: {}",
                                        error
                                    );
                                    return Err(error);
                                }
                            };

                            parameter.as_mut().attributes.extend(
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

        if log::log_enabled!(log::Level::Info) {
            let mut parameter_list: Vec<String> = Vec::new();
            for parameter in parameters.iter().cloned() {
                let mut parameter_list_entry = String::new();
                parameter_list_entry
                    .push_str(parameter.as_ref().internal_typed().to_string().as_str());
                parameter_list_entry.push(' ');
                parameter_list_entry.push_str(parameter.to_string().as_str());
                parameter_list.push(parameter_list_entry);
            }

            log::info!("{} @?({}{})", ret_ty, parameter_list.join(", "), variadic);
        }

        let function = Function {
            strtab_offset,
            strtab_size,
            section_idx: section,
            gc_idx,
            prologue_data_idx,
            prefix_data_idx,
            personality_fn_idx,

            identifier: "?".to_string(),
            parameters,
            variadic,
            local_variables: VecDeque::new(),
            ty: ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 }),
            fn_ty: ty,
            ret_ty,
            calling_convention,
            prototype,
            linkage,
            visibility,
            unnamed_addr,
            dll_storage_class,
            compat,
            preemption_specifier,

            attributes,
            ret_attributes,

            instructions: Vec::new(),
            basic_blocks: Vec::new(),
        };

        let function = FunctionInternalRef::new(function);
        if !prototype {
            self.functions.push(function.clone());
        }
        self.declared_functions.push(function.clone());
        let operand = operand::Operand::Function(function);
        self.add_operand(operand);

        return Ok(PhantomData::default());
    }
}

impl InternalTyped for Function {
    fn internal_typed(&self) -> ty::TypeInternalRef {
        self.ty.clone()
    }
}

impl CheckHealth for Function {
    fn check_health(&self) -> Result<(), error::ParserError> {
        /* Step 0: Check identifier */
        if self.identifier.is_empty() {
            let error = error::ParserError::InvalidIdentifier;
            log::error!("Health check of function identifier failed: {}", error);
            return Err(error);
        }

        /* Parse type */
        let (variadic, ret_ty, param_tys) = match &*self.fn_ty.as_ref() {
            ty::Type::Function {
                variadic,
                ret_ty,
                param_tys,
            } => (
                *variadic,
                ret_ty.clone(),
                param_tys
                    .iter()
                    .cloned()
                    .collect::<Vec<ty::TypeInternalRef>>(),
            ),
            _ => {
                let error = error::ParserError::NonCompatibleType;
                log::error!("Health check of function type failed: {}", error);
                return Err(error);
            }
        };

        /* Step 1: Check parameters */
        log::warn!("TODO: Run CheckHealth for parameters of function!");
        for (i, param_ty) in param_tys.iter().enumerate() {
            let param = match self.parameters.get(i) {
                Some(param) => param,
                None => {
                    let error = error::ParserError::NonCompatibleType;
                    log::error!("Health check of function parameters failed: {}", error);
                    return Err(error);
                }
            };

            if &param.internal_typed() != param_ty {
                let error = error::ParserError::NonCompatibleType;
                log::error!("Health check of function parameters failed: {}", error);
                return Err(error);
            }
        }

        /* Check if number of parameters match */
        if self.parameters.len() > param_tys.len() {
            if !self.variadic {
                let error = error::ParserError::NonCompatibleType;
                log::error!("Health check of function parameters failed: {}", error);
                return Err(error);
            }
        }

        /* Step 2: Check variadic */
        if self.variadic != variadic {
            let error = error::ParserError::NonCompatibleType;
            log::error!("Health check of function variadic flag failed: {}", error);
            return Err(error);
        }

        /* Step 3: Check local_variables */
        log::warn!("TODO: Run CheckHealth for local variables of function!");
        let mut local_variable_name_set = BTreeSet::new();
        for local_variable in self.local_variables.iter().chain(self.parameters.iter()) {
            if !local_variable_name_set.insert(local_variable.as_ref().identifier.clone()) {
                let error = error::ParserError::InvalidIdentifier;
                log::error!(
                    "Health check of unique local-variable identifier failed: {}",
                    error
                );
                return Err(error);
            }
        }

        /* Step 4: Check ret_ty */
        if self.ret_ty != ret_ty {
            let error = error::ParserError::NonCompatibleType;
            log::error!("Health check of function return type failed: {}", error);
            return Err(error);
        }
        match &*self.ret_ty.as_ref() {
            ty::Type::Void => { /* Nothing to do here! */ }
            ty::Type::Float => { /* Nothing to do here! */ }
            ty::Type::Double => { /* Nothing to do here! */ }
            ty::Type::Integer { .. } => { /* Nothing to do here! */ }
            ty::Type::Pointer { .. } => { /* Nothing to do here! */ }
            ty::Type::Array { .. } => { /* Nothing to do here! */ }
            ty::Type::Struct { .. } => { /* Nothing to do here! */ }
            _ => {
                let error = error::ParserError::NonCompatibleType;
                log::error!("Health check of function return type failed: {}", error);
                return Err(error);
            }
        };

        /* Step 5: Check prototype */
        if !self.prototype {
            if self.instructions.len() == 0 {
                let error = error::ParserError::UnknownFunction;
                log::error!("Health check of of function prototype failed: {}", error);
                return Err(error);
            }
        }

        /* TODO: Step 6: Check instructions */
        log::warn!("TODO: Run CheckHealth for instructons of function!");

        /* TODO: Check referenced operands
         * This check requires an abstraction to conveniently access source/destination operands */
        log::warn!("TODO: Check referenced operands of instructions within function!");

        /* Check program counter */
        let mut pc = None;
        for instruction in &self.instructions {
            if let Some(prev_pc) = pc {
                if prev_pc >= instruction.get_pc() {
                    let error = error::ParserError::NonCompatibleType;
                    log::error!(
                        "Health check of program counter in function failed: {}",
                        error
                    );
                    return Err(error);
                }
            }

            pc = Some(instruction.as_ref().get_pc());
        }

        /* TODO: Step 7: Check basic blocks */
        log::warn!("TODO: Run CheckHealth for basic blocks of function!");

        /* Step 8: Check compatibility of instructions and basic blocks */
        let mut instruction_iter = self.instructions.iter();
        for basic_block in self.basic_blocks.iter() {
            for bb_instruction in basic_block.as_ref().instructions.iter() {
                let in_instruction = match instruction_iter.next() {
                    Some(in_instruction) => in_instruction,
                    None => {
                        todo!("TODO: Add suitable error abstracton!");
                    }
                };

                if bb_instruction != in_instruction {
                    todo!("TODO: Add suitable error abstracton!");
                }
            }
        }

        Ok(())
    }
}

impl PartialEq for Function {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Eq for Function {}

impl PartialOrd for Function {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Ord for Function {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

/// Mutable (shared) reference for functions.
pub type FunctionInternalRef = reference::InternalReference<Function>;

/// Shared reference for functions.
pub type FunctionRef = reference::Reference<Function>;
