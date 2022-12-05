use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::operand;
use core::convert::TryFrom;
use core::fmt::Display;
use core::hash::Hash;
use core::marker::PhantomData;
use std::collections::VecDeque;

use crate::bitcode::basic_block;
use crate::bitcode::bitcode;
use crate::bitcode::blocks::attribute;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::instructions::instruction;
use crate::bitcode::local_variable;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::bitcode::reference;
use crate::codes;
use crate::error;

use crate::bitcode::instructions::instruction::TerminatorInstructionCheck;

/// Module Function
///
/// See [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Function {
    /// **Internal** offset within string table.
    pub(in crate::bitcode) strtab_offset: usize,
    /// **Internal** size within string table.
    pub(in crate::bitcode) strtab_size: usize,
    /// **Internal** section index within `MODULE_CODE_SECTIONNAME` entries (if non-zero).
    pub(in crate::bitcode) section: usize,
    /// **Internal** garbage collection index within `MODULE_CODE_GCNAME` entries (if non-zero).
    pub(in crate::bitcode) gc_idx: usize,
    /// **Internal** prologue data index (if non-zero).
    pub(in crate::bitcode) prologue_data_idx: usize,
    /// **Internal** prefix data index (if non-zero).
    pub(in crate::bitcode) prefix_data_idx: usize,
    /// **Internal** personality function (in non-zero).
    pub(in crate::bitcode) personality_fn_idx: usize,

    /// Function identifier.
    pub identifier: String,
    /// Parameter list.
    pub parameters: Vec<local_variable::LocalVariableRef>,
    /// Variadic flag.
    pub variadic: bool,
    /// List of local variables (excluding parameters).
    pub local_variables: VecDeque<local_variable::LocalVariableRef>,
    /// Function type.
    pub ty: ty::TypeRef,
    /// Return type.
    pub ret_ty: ty::TypeRef,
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
    pub instructions: Vec<instruction::InstructionRef>,
    /// List of basic blocks.
    pub basic_blocks: Vec<basic_block::BasicBlockRef>,

    /// Function attributes.
    pub attributes: Vec<attribute::Attribute>,
    /// Return value attributes.
    pub ret_attributes: Vec<attribute::Attribute>,
}

impl Function {
    pub fn new(
        identifier: String,
        parameters: Vec<local_variable::LocalVariableRef>,
        ty: ty::TypeRef,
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
                variadic,
                ret_ty,
                param_tys: _,
            } => (*variadic, ret_ty.clone()),
            _ => panic!("Unable to create function from non-function type!"),
        };

        Self {
            strtab_offset: 0,
            strtab_size: 0,
            section: 0,
            gc_idx: 0,
            prologue_data_idx: 0,
            prefix_data_idx: 0,
            personality_fn_idx: 0,
            identifier,
            parameters,
            variadic,
            local_variables: VecDeque::new(),
            ty,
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
    pub(in crate::bitcode) fn set_identifier(&mut self, identifier: String) {
        self.identifier = identifier;
    }

    /// Add a new local variable to `Function`
    ///
    /// * `ty`: Type of local variable
    pub fn alloc_local_variable(
        &mut self,
        ty: ty::TypeRef,
    ) -> Result<local_variable::LocalVariableRef, error::JitError> {
        let local_variable = local_variable::LocalVariable {
            identifier: self.parameters.len() + self.local_variables.len() + 1,
            ty,
            attributes: vec![],
        };
        let local_variable = local_variable::LocalVariableRef::new(local_variable);

        self.local_variables.push_front(local_variable.clone());
        Ok(local_variable)
    }

    pub(crate) fn add_instruction(&mut self, instruction: instruction::InstructionRef) {
        self.instructions.push(instruction.clone());

        /* Add initial basic block if necessary */
        if self.basic_blocks.len() == 0 {
            let basic_block = basic_block::BasicBlockRef::new(basic_block::BasicBlock::new(0));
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

                        let basic_block = basic_block::BasicBlockRef::new(
                            basic_block::BasicBlock::new(self.basic_blocks.len()),
                        );
                        self.basic_blocks.push(basic_block);

                        return;
                    }
                    _ => {
                        let basic_block = basic_block::BasicBlockRef::new(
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
        basic_block: basic_block::BasicBlockRef,
    ) -> impl Iterator<Item = basic_block::BasicBlockRef> + '_ {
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
        basic_block: basic_block::BasicBlockRef,
    ) -> impl Iterator<Item = basic_block::BasicBlockRef> + '_ {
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
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "@{}", self.identifier)
    }
}

impl Hash for Function {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state);
    }
}

impl ProcessRecord<Function> for bitcode::Bitcode {
    /// Process unabbreviated record within `MODULE` block.
    ///
    /// * `record`: Unabbreviated record
    ///
    /// # Errors
    ///
    /// * [UnknownFunction](crate::error::JitError::UnknownFunction)
    /// * [UnknownType](crate::error::JitError::UnknownType)
    /// * [UnknownParameter](crate::error::JitError::UnknownParameter)
    /// * [InvalidRecordOperandNumber](crate::error::JitError::InvalidRecordOperandNumber)
    /// * [InvalidCallingConventionCode](crate::error::JitError::InvalidCallingConventionCode)
    /// * [InvalidLinkageCode](crate::error::JitError::InvalidLinkageCode)
    /// * [InvalidVisibilityCode](crate::error::JitError::InvalidVisibilityCode)
    /// * [InvalidUnnamedAddrCode](crate::error::JitError::InvalidUnnamedAddrCode)
    /// * [InvalidDLLStorageClassCode](crate::error::JitError::InvalidDLLStorageClassCode)
    /// * [InvalidPreemptionSpecifierCode](crate::error::JitError::InvalidPreemptionSpecifierCode)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Function>, error::JitError> {
        /* Try to parse strtab_offset */
        let strtab_offset = match record.operands.get(0) {
            Some(strtab_offset) => *strtab_offset,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to read type index of function entry: {}", error);
                return Err(error);
            }
        };

        let ty = match self.types.get(type_idx) {
            Some(ty) => ty.clone(),
            None => {
                let error = error::JitError::UnknownType;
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
                let error = error::JitError::UnknownType;
                log::error!("Unable to parse type of function parameter: {}", error);
                return Err(error);
            }
        };

        /* Try to parse calling convention */
        let calling_convention = match record.operands.get(3) {
            Some(calling_convention) => *calling_convention,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to read prototype flag of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse linkage */
        let linkage = match record.operands.get(5) {
            Some(linkage) => *linkage,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
                log::warn!("Unable to read section of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse visibility */
        let visibility = match record.operands.get(8) {
            Some(visibility) => *visibility,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to read compat of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to prefix_data index */
        let prefix_data_idx = match record.operands.get(14) {
            Some(prefix_data_idx) => *prefix_data_idx,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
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
                let error = error::JitError::InvalidRecordOperandNumber;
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
            let parameter = local_variable::LocalVariableRef::new(parameter);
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
                                    let error = error::JitError::UnknownParameter;
                                    log::error!(
                                        "Unable to assign attribute to function parameter: {}",
                                        error
                                    );
                                    return Err(error);
                                }
                            };

                            parameter
                                .as_mut()
                                .attributes
                                .extend(attr.attributes.iter().cloned());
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
                parameter_list_entry.push_str(parameter.as_ref().typed().to_string().as_str());
                parameter_list_entry.push(' ');
                parameter_list_entry.push_str(parameter.to_string().as_str());
                parameter_list.push(parameter_list_entry);
            }

            log::info!("{} @?({}{})", ret_ty, parameter_list.join(", "), variadic);
        }

        let function = Function {
            strtab_offset,
            strtab_size,
            section,
            gc_idx,
            prologue_data_idx,
            prefix_data_idx,
            personality_fn_idx,

            identifier: "?".to_string(),
            parameters,
            variadic,
            local_variables: VecDeque::new(),
            ty,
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

        let function = FunctionRef::new(function);
        if !prototype {
            self.functions.push(function.clone());
        }
        self.declared_functions.push(function.clone());
        self.operands
            .push_front(operand::Operand::Function(function));

        return Ok(PhantomData::default());
    }
}

impl Typed for Function {
    fn typed(&self) -> ty::TypeRef {
        self.ty.clone()
    }
}

pub type FunctionRef = reference::Reference<Function>;

impl Hash for FunctionRef {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.as_ref().hash(state);
    }
}

impl Typed for FunctionRef {
    fn typed(&self) -> ty::TypeRef {
        self.as_ref().typed()
    }
}
