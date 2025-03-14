//! (Internal) LLVM Global Varible.

use crate::internal_bitcode::bitcode::DumpIR;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::blocks::section_name;
use crate::internal_bitcode::operand;

use alloc::string::String;
use alloc::string::ToString;

use core::fmt::Display;
use core::hash::Hash;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::reference;
use crate::parser::bitcode_reader;
use crate::parser::codes;

/// (Global) Variable Definition.
///
/// The `GLOBALVAR` allows the declaration or definition of a global variable.  Regarding LLVM,
/// global variables are (almost) always treated as pointer to the associated value. Therefore, the
/// bitcode parser will declare them as such. Only during the `--dump-ir` pass, the 'real' type is
/// printed.
///
/// Encoding: `[GLOBALVAR, strtab offset, strtab size, pointer type, isconst, initid, linkage,
/// alignment, section, visibility, threadlocal, unnamed_addr, externally_initialized,
/// dllstorageclass, comdat, attributes, preemptionspecifier]`
///
/// See [MODULE_CODE_GLOBALVAR Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-globalvar-record).
#[derive(Debug)]
pub struct GlobalVariable {
    /// **Internal** offset within string table.
    #[allow(dead_code)]
    pub(crate) strtab_offset: usize,
    /// **Internal** size within string table.
    #[allow(dead_code)]
    pub(crate) strtab_size: usize,

    /// Variable identifier.
    pub identifier: String,
    /// Initializer value.
    pub initializer: Option<operand::OperandInternalRef>,
    /// Variable type (defaults to opaque pointer).
    pub ty: ty::TypeInternalRef,
    /// Explicit variable type (if any).
    pub explicit_ty: ty::TypeInternalRef,
    /// Required alignment of variable.
    pub alignment: usize,
    /// Linkage.
    pub linkage: codes::linkage_code::LinkageCode,
    /// Constant flag.
    pub constant: bool,
    /// Visibility.
    pub visibility: Option<codes::visibility_code::VisibilityCode>,
    /// Locality regrading multi-threading.
    pub threadlocal: Option<codes::threadlocal_code::ThreadlocalCode>,
    /// Encoding of the `unnamed_addr` attribute.
    pub unnamed_addr: Option<codes::unnamed_addr_code::UnnamedAddrCode>,
    /// Externally initialized flag.
    pub externally_initialized: Option<bool>,
    /// DLL storage class.
    pub dll_storage_class: Option<codes::dll_storage_class_clode::DLLStorageClassCode>,
    /// Comdat ID.
    pub comdat_id: Option<usize>,
    /// Preemption specifier.
    pub preemption_specifier: Option<codes::preemption_specifier_code::PreemptionSpecifierCode>,
    /// Name of assocaited section.
    pub section_name: Option<section_name::SectionNameInternalRef>,
}

impl DumpIR for GlobalVariable {
    fn dump_ir(&self, writer: &mut dyn core::fmt::Write) {
        let ty = self.explicit_ty.clone();

        write!(writer, "{} =", self).unwrap();

        if !self.constant {
            /* XXX */
            if self.initializer.is_none() {
                write!(writer, " {}", self.linkage).unwrap();
            }

            if let Some(preemption_specifier) = &self.preemption_specifier {
                write!(writer, " {}", preemption_specifier).unwrap();
            }

            write!(writer, " global").unwrap();
        } else {
            /* XXX */
            if self.initializer.is_none() {
                write!(writer, " {}", self.linkage).unwrap();
            }

            write!(writer, " constant").unwrap();
        }

        if let Some(initializer) = &self.initializer {
            write!(writer, " {} {}", ty, initializer).unwrap();
        } else {
            write!(writer, " {}", ty).unwrap();
        }

        write!(
            writer,
            ", align {}",
            usize::max(self.alignment, ty.as_ref().alignment())
        )
        .unwrap();

        if let Some(section_name) = &self.section_name {
            write!(writer, ", section \"{}\"", section_name).unwrap();
        }

        writeln!(writer, "").unwrap();
    }
}

impl GlobalVariable {
    /// Create a new global variable.
    pub fn new(
        identifier: String,
        constant: bool,
        ty: ty::TypeInternalRef,
        explicit_ty: ty::TypeInternalRef,
        externally_initialized: Option<bool>,
        initializer: Option<operand::OperandInternalRef>,
        alignment: usize,
        linkage: codes::linkage_code::LinkageCode,
        visibility: Option<codes::visibility_code::VisibilityCode>,
        threadlocal: Option<codes::threadlocal_code::ThreadlocalCode>,
        unnamed_addr: Option<codes::unnamed_addr_code::UnnamedAddrCode>,
        dll_storage_class: Option<codes::dll_storage_class_clode::DLLStorageClassCode>,
        preemption_specifier: Option<codes::preemption_specifier_code::PreemptionSpecifierCode>,
        section_name: Option<section_name::SectionNameInternalRef>,
    ) -> Self {
        Self {
            strtab_offset: 0,
            strtab_size: 0,
            explicit_ty,
            identifier,
            initializer,
            ty,
            alignment,
            linkage,
            constant,
            visibility,
            threadlocal,
            unnamed_addr,
            externally_initialized,
            dll_storage_class,
            comdat_id: None,
            preemption_specifier,
            section_name,
        }
    }

    /// Set identifier of `GlobalVariable`.
    ///
    /// * `identifier`: Target identifier
    pub(crate) fn set_identifier(&mut self, identifier: String) {
        self.identifier = identifier;
    }

    /// Determine size of `GlobalVariable`.
    ///
    /// # Panics
    /// This function will invoke `Type::size()` to determine the size of the global variable which
    /// may panics.
    /// For more details, see [Type::size](crate::internal_bitcode::blocks::type::Type::size)).
    pub fn size(&self) -> usize {
        return self.ty.as_ref().size();
    }

    /// Determine alignment of `GlobalVariable`.
    pub fn alignment(&self) -> usize {
        return self.alignment;
    }
}

impl Hash for GlobalVariable {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state)
    }
}

impl Display for GlobalVariable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "@{}", self.identifier)
    }
}

impl<'a> ProcessRecord<GlobalVariable> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `GLOBALVAR` record within `MODULE` block.
    ///
    /// * `record`: Unabbreviated record
    ///
    /// # Errors
    ///
    /// * [UnknownType](crate::error::ParserError::UnknownType)
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [InvalidThreadlocalCode](crate::error::ParserError::InvalidThreadlocalCode)
    /// * [InvalidLinkageCode](crate::error::ParserError::InvalidLinkageCode)
    /// * [InvalidVisibilityCode](crate::error::ParserError::InvalidVisibilityCode)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<GlobalVariable>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Try to parse strtab_offset */
        let strtab_offset = match record.operands.get(0) {
            Some(strtab_offset) => *strtab_offset,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table offset of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse strtab_size */
        let strtab_size = match record.operands.get(1) {
            Some(strtab_size) => *strtab_size,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table size of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse type */
        let type_idx = match record.operands.get(2) {
            Some(type_idx) => *type_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read type index of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let explicit_ty = match self.get_type(&mut bitcode, type_idx) {
            Some(explicit_ty) => explicit_ty.clone(),
            None => {
                let error = error::ParserError::UnknownType;
                log::error!("Unable to parse type of global variable entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse constant flag */
        let constant = match record.operands.get(3) {
            Some(type_idx) => (*type_idx & 0b1) != 0,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read constant flag of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse initializer */
        let initializer = match record.operands.get(4) {
            Some(initializer) => *initializer,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read initializer of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let initializer = match initializer {
            0 => None,
            n => Some(self.get_or_create_operand(n - 1)),
        };

        /* Try to parse linkage */
        let linkage = match record.operands.get(5) {
            Some(linkage) => *linkage,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read linkage type of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let linkage = match codes::linkage_code::LinkageCode::try_from(linkage) {
            Ok(linkage) => linkage,
            Err(error) => {
                log::error!(
                    "Unable to parse linkage type of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse alignment */
        let alignment = match record.operands.get(6) {
            Some(alignment) => *alignment,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!(
                    "Unable to read alignment of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse section_idx */
        let section_idx = match record.operands.get(7) {
            Some(section_idx) => *section_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!("Unable to read section of global variable entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let section_name = match section_idx {
            0 => None,
            _ => Some(bitcode.section_names.get(section_idx - 1).unwrap().clone()),
        };

        /* Try to parse visibility */
        let visibility = match record.operands.get(8) {
            Some(visibility) => {
                match codes::visibility_code::VisibilityCode::try_from(*visibility) {
                    Ok(visibility) => Some(visibility),
                    Err(error) => {
                        log::error!(
                            "Unable to parse visibility type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        /* Try to parse threadlocal */
        let threadlocal = match record.operands.get(9) {
            Some(threadlocal) => {
                match codes::threadlocal_code::ThreadlocalCode::try_from(*threadlocal) {
                    Ok(threadlocal) => Some(threadlocal),
                    Err(error) => {
                        log::error!(
                            "Unable to parse threadlocal type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        /* Try to parse unamed_addr */
        let unnamed_addr = match record.operands.get(10) {
            Some(unnamed_addr) => {
                match codes::unnamed_addr_code::UnnamedAddrCode::try_from(*unnamed_addr) {
                    Ok(unnamed_addr) => Some(unnamed_addr),
                    Err(error) => {
                        log::error!(
                            "Unable to parse `unnamed_addr` type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        /* Try to parse externally_initialized */
        let externally_initialized = match record.operands.get(11) {
            Some(externally_initialized) => Some((externally_initialized & 0b1) != 0),
            None => None,
        };

        /* Try to parse dllstorageclass */
        let dllstorageclass = match record.operands.get(12) {
            Some(dllstorageclass) => {
                match codes::dll_storage_class_clode::DLLStorageClassCode::try_from(
                    *dllstorageclass,
                ) {
                    Ok(dllstorageclass) => Some(dllstorageclass),
                    Err(error) => {
                        log::error!(
                            "Unable to parse DLL storage class type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        /* Try to parse comdat_id */
        let comdat_id = record.operands.get(12).cloned();

        /* XXX: Ignore attributes */
        log::warn!("Potentially ignoring `attributes` field of global variable!");

        /* Try to parse preemptionspecifier */
        let preemptionspecifier = match record.operands.get(15) {
            Some(preemptionspecifier) => {
                match codes::preemption_specifier_code::PreemptionSpecifierCode::try_from(
                    *preemptionspecifier,
                ) {
                    Ok(preemptionspecifier) => Some(preemptionspecifier),
                    Err(error) => {
                        log::error!(
                            "Unable to parse preemption specifier type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        let global_variable = GlobalVariable {
            strtab_offset,
            strtab_size,
            explicit_ty,
            identifier: "?".to_string(),
            initializer,
            alignment: 1 << (alignment - 1),
            ty: ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 }),
            linkage,
            constant,
            visibility,
            threadlocal,
            unnamed_addr,
            externally_initialized,
            dll_storage_class: dllstorageclass,
            comdat_id,
            preemption_specifier: preemptionspecifier,
            section_name,
        };

        log::debug!(
            "Global Variable: {} = {} {}, align {}",
            global_variable,
            global_variable.linkage,
            global_variable.ty,
            global_variable.alignment
        );

        let global_variable = GlobalVariableInternalRef::new(global_variable);
        bitcode.global_variables.push(global_variable.clone());
        let global_variable = operand::Operand::GlobalVariable(global_variable);
        self.add_operand(global_variable);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }

    /// Process abbreviated `GLOBALVAR` record within `MODULE` block.
    ///
    /// * `record`: abbreviated record
    ///
    /// # Errors
    ///
    /// * [UnknownType](crate::error::ParserError::UnknownType)
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [InvalidThreadlocalCode](crate::error::ParserError::InvalidThreadlocalCode)
    /// * [InvalidLinkageCode](crate::error::ParserError::InvalidLinkageCode)
    /// * [InvalidVisibilityCode](crate::error::ParserError::InvalidVisibilityCode)
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<GlobalVariable>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Try to parse strtab_offset */
        let strtab_offset = match record.values.get(1) {
            Some(strtab_offset) => strtab_offset,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table offset of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let strtab_offset = match strtab_offset {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to read strtab offset of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse strtab_size */
        let strtab_size = match record.values.get(2) {
            Some(strtab_size) => strtab_size,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table size of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let strtab_size = match strtab_size {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to read strtab size of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse type */
        let type_idx = match record.values.get(3) {
            Some(type_idx) => type_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read type index of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let type_idx = match type_idx {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to read type index of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let explicit_ty = match self.get_type(&mut bitcode, type_idx) {
            Some(explicit_ty) => explicit_ty.clone(),
            None => {
                let error = error::ParserError::UnknownType;
                log::error!("Unable to parse type of global variable entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse constant flag */
        let constant = match record.values.get(4) {
            Some(constant) => constant,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read constant flag of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let constant = match constant {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => (*value & 0b1) != 0,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => (*value & 0b1) != 0,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => (*value & 0b1) != 0,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to read constant flag of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse initializer */
        let initializer = match record.values.get(5) {
            Some(initializer) => initializer,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read initializer of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let initializer = match initializer {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to read initializer of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let initializer = match initializer {
            0 => None,
            n => Some(self.get_or_create_operand(n - 1)),
        };

        /* Try to parse linkage */
        let linkage = match record.values.get(6) {
            Some(linkage) => linkage,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read linkage type of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let linkage = match linkage {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to read linkage type of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let linkage = match codes::linkage_code::LinkageCode::try_from(linkage) {
            Ok(linkage) => linkage,
            Err(error) => {
                log::error!(
                    "Unable to parse linkage type of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Try to parse alignment */
        let alignment = match record.values.get(7) {
            Some(alignment) => alignment,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!(
                    "Unable to read alignment of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let mut alignment = match alignment {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to read alignment of global variable entry: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* XXX: External variables may no predetermined alignment, use 1 as default. */
        if linkage == codes::linkage_code::LinkageCode::External && alignment == 0 {
            alignment = 1;
        }

        /* Try to parse section */
        let section_idx = match record.values.get(8) {
            Some(section_idx) => section_idx,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!("Unable to read section of global variable entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let section_idx = match section_idx {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
            record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to read section of global variable entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let section_name = match section_idx {
            0 => None,
            _ => match bitcode.section_names.get(section_idx) {
                Some(section_name) => Some(section_name.clone()),
                None => {
                    log::warn!("Unable to determine section name!");
                    None
                }
            },
        };

        /* Try to parse visibility */
        let visibility = match record.values.get(9) {
            Some(visibility) => {
                let visibility = match visibility {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read visibility type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                match codes::visibility_code::VisibilityCode::try_from(visibility) {
                    Ok(visibility) => Some(visibility),
                    Err(error) => {
                        log::error!(
                            "Unable to parse visibility type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        /* Try to parse threadlocal */
        let threadlocal = match record.values.get(10) {
            Some(threadlocal) => {
                let threadlocal = match threadlocal {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read threadlocal type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                match codes::threadlocal_code::ThreadlocalCode::try_from(threadlocal) {
                    Ok(threadlocal) => Some(threadlocal),
                    Err(error) => {
                        log::error!(
                            "Unable to parse threadlocal type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        /* Try to parse unamed_addr */
        let unnamed_addr = match record.values.get(11) {
            Some(unnamed_addr) => {
                let unnamed_addr = match unnamed_addr {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read `unnamed_addr` type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                match codes::unnamed_addr_code::UnnamedAddrCode::try_from(unnamed_addr) {
                    Ok(unnamed_addr) => Some(unnamed_addr),
                    Err(error) => {
                        log::error!(
                            "Unable to parse `unnamed_addr` type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        /* Try to parse externally_initialized */
        let externally_initialized = match record.values.get(12) {
            Some(externally_initialized) => {
                let externally_initialized = match externally_initialized {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read externally initialized flag of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                Some((externally_initialized & 0b1) != 0)
            }
            None => None,
        };

        /* Try to parse dllstorageclass */
        let dllstorageclass = match record.values.get(13) {
            Some(dllstorageclass) => {
                let dllstorageclass = match dllstorageclass {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read DLL storage class type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                match codes::dll_storage_class_clode::DLLStorageClassCode::try_from(dllstorageclass)
                {
                    Ok(dllstorageclass) => Some(dllstorageclass),
                    Err(error) => {
                        log::error!(
                            "Unable to parse DLL storage class type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        /* Try to parse comdat_id */
        let comdat_id = match record.values.get(14) {
            Some(comdat_id) => {
                let comdat_id = match comdat_id {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read comdat type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                Some(comdat_id)
            }
            None => None,
        };

        /* XXX: Ignore attributes */
        log::warn!("Potentially ignoring `attributes` field of global variable!");

        /* Try to parse preemptionspecifier */
        let preemptionspecifier = match record.values.get(16) {
            Some(preemptionspecifier) => {
                let preemptionspecifier = match preemptionspecifier {
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to read preemption specifier type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                match codes::preemption_specifier_code::PreemptionSpecifierCode::try_from(
                    preemptionspecifier,
                ) {
                    Ok(preemptionspecifier) => Some(preemptionspecifier),
                    Err(error) => {
                        log::error!(
                            "Unable to parse preemption specifier type of global variable entry: {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }
            }
            None => None,
        };

        let global_variable = GlobalVariable {
            strtab_offset,
            strtab_size,
            explicit_ty,
            identifier: "?".to_string(),
            initializer,
            alignment: 1 << (alignment.saturating_sub(1)),
            ty: ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 }),
            linkage,
            constant,
            visibility,
            threadlocal,
            unnamed_addr,
            externally_initialized,
            dll_storage_class: dllstorageclass,
            comdat_id,
            preemption_specifier: preemptionspecifier,
            section_name,
        };

        log::debug!(
            "Global Variable: {} = {} {}, align {}",
            global_variable,
            global_variable.linkage,
            global_variable.ty,
            global_variable.alignment
        );

        let global_variable = GlobalVariableInternalRef::new(global_variable);
        bitcode.global_variables.push(global_variable.clone());
        let global_variable = operand::Operand::GlobalVariable(global_variable);
        self.add_operand(global_variable);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}

impl InternalTyped for GlobalVariable {
    fn typed(&self) -> ty::TypeInternalRef {
        self.ty.clone()
    }
}

impl PartialEq for GlobalVariable {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Eq for GlobalVariable {}

impl PartialOrd for GlobalVariable {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Ord for GlobalVariable {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

/// Shared (mutable) reference to GlobalVariable
pub type GlobalVariableInternalRef = reference::InternalReference<GlobalVariable>;
