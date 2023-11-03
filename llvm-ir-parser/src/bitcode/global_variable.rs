//! LLVM Global Varible.

use crate::bitcode::bitcode::DumpIR;

use alloc::string::String;

use core::fmt::Display;
use core::hash::Hash;

use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::r#type::Typed;
use crate::bitcode::reference;
use crate::bitcode::section_name;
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
    /// Variable identifier.
    pub identifier: String,
    /// Initializer value.
    pub initializer: Option<operand::OperandRef>,
    /// Variable type (defaults to opaque pointer).
    pub ty: ty::TypeRef,
    /// Explicit variable type (if any).
    pub explicit_ty: ty::TypeRef,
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
    pub section_name: Option<section_name::SectionNameRef>,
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
        ty: ty::TypeRef,
        explicit_ty: ty::TypeRef,
        externally_initialized: Option<bool>,
        initializer: Option<operand::OperandRef>,
        alignment: usize,
        linkage: codes::linkage_code::LinkageCode,
        visibility: Option<codes::visibility_code::VisibilityCode>,
        threadlocal: Option<codes::threadlocal_code::ThreadlocalCode>,
        unnamed_addr: Option<codes::unnamed_addr_code::UnnamedAddrCode>,
        dll_storage_class: Option<codes::dll_storage_class_clode::DLLStorageClassCode>,
        preemption_specifier: Option<codes::preemption_specifier_code::PreemptionSpecifierCode>,
        section_name: Option<section_name::SectionNameRef>,
    ) -> Self {
        Self {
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

impl Typed for GlobalVariable {
    fn typed(&self) -> ty::TypeRef {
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

/// Shared  reference to GlobalVariable
pub type GlobalVariableRef = reference::Reference<GlobalVariable>;
