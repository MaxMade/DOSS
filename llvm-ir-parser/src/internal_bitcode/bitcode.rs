//! (Internal) Abstraction of LLVM bitcode.

use alloc::collections::btree_map::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::internal_bitcode::blocks::asm;
use crate::internal_bitcode::blocks::comdat::Comdat;
use crate::internal_bitcode::blocks::constant::Constant;
use crate::internal_bitcode::blocks::function::Function;
use crate::internal_bitcode::blocks::function::FunctionDeclaration;
use crate::internal_bitcode::blocks::function::FunctionIndex;
use crate::internal_bitcode::blocks::global_variable::GlobalVariable;
use crate::internal_bitcode::blocks::metadata::Metadata;
use crate::internal_bitcode::blocks::metadata::MetadataIndex;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::blocks::r#type::TypeInternalRef;
use crate::internal_bitcode::blocks::section_name::SectionName;
use crate::internal_bitcode::local_variable::LocalVariable;
use crate::internal_bitcode::local_variable::LocalVariableIndex;
use crate::internal_bitcode::storage::Storage;

/// 'Rusty' Abstraction of LLVM bitcode.
#[derive(Debug)]
pub struct Bitcode {
    /// Producer of bitcode file.
    ///
    /// See [IdentificationCode](crate::parser::codes::identification_code::IdentificationCode).
    pub producer: String,
    /// Epoch.
    ///
    /// See [IdentificationCode](crate::parser::codes::identification_code::IdentificationCode).
    pub epoch: Option<usize>,
    /// Format version.
    ///
    /// See [ModuleCode](crate::parser::codes::module_code::ModuleCode) and [MODULE_CODE_VERSION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-version-record).
    pub version: Option<usize>,
    /// Target triple specification string.
    ///
    /// See [ModuleCode](crate::parser::codes::module_code::ModuleCode) and [MODULE_CODE_TRIPLE Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-triple-record).
    pub triple: Option<String>,
    /// Target datalayout specification string.
    ///
    /// See [ModuleCode](crate::parser::codes::module_code::ModuleCode) and [MODULE_CODE_TRIPLE Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-triple-record).
    pub data_layout: Option<String>,
    /// Source filename.
    ///
    /// See [ModuleCode](crate::parser::codes::module_code::ModuleCode).
    pub source_filename: Option<String>,
    #[allow(missing_docs)] // TODO: Add documentation for Bitcode::vstoffset.
    pub vstoffset: Option<usize>,
    /// List of module assmbler statements.
    ///
    /// See [Asm](crate::internal_bitcode::blocks::asm::Asm)
    pub assembler: Vec<asm::Asm>,
    /// Type table.
    ///
    /// See [TypeCode](crate::parser::codes::type_code::TypeCode) and [TYPE_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#type-block-contents).
    pub types: Vec<ty::TypeInternalRef>,
    /// List of global variables.
    ///
    /// See [GlobalVariable] and [MODULE_CODE_GLOBALVAR Record](https://www.llvm.org/docs/BitCodeFormat.html#id43).
    pub global_variables: Storage<GlobalVariable>,
    /// List of local variables.
    ///
    /// See [LocalVariable].
    pub local_variables: Storage<LocalVariable>,
    /// List of functions.
    ///
    /// See [Function](crate::internal_bitcode::blocks::function::Function) and
    /// [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
    pub functions: Storage<Function>,
    /// List of functions declarations.
    ///
    /// See [FunctionDeclaration](crate::internal_bitcode::blocks::function::FunctionDeclaration).
    pub function_declarations: Storage<FunctionDeclaration>,
    /// List of constants.
    pub constants: Storage<Constant>,
    /// Metadata Table.
    ///
    /// See [Metadata].
    pub metadata: Storage<Metadata>,
    /// Named Metadata Table.
    ///
    /// See [Metadata].
    pub named_metadata: BTreeMap<String, MetadataIndex>,
    /// Comdat Entries.
    ///
    /// See [Comdats](https://llvm.org/docs/LangRef.html#comdats).
    pub comdats: Storage<Comdat>,
    /// Section names.
    ///
    /// See [SectionName].
    pub section_names: Storage<SectionName>,
}

impl Bitcode {
    /// Create empty [`Bitcode`] instance.
    pub const fn new() -> Self {
        Self {
            producer: String::new(),
            epoch: None,
            version: None,
            triple: None,
            data_layout: None,
            source_filename: None,
            vstoffset: None,
            assembler: Vec::new(),
            types: Vec::new(),
            global_variables: Storage::new(),
            local_variables: Storage::new(),
            functions: Storage::new(),
            function_declarations: Storage::new(),
            constants: Storage::new(),
            metadata: Storage::new(),
            named_metadata: BTreeMap::new(),
            comdats: Storage::new(),
            section_names: Storage::new(),
        }
    }

    pub(crate) fn alloc_local_variable(
        &mut self,
        function: FunctionIndex,
        ty: TypeInternalRef,
    ) -> LocalVariableIndex {
        let function = self.functions.get_mut(function);
        let declaration = self.function_declarations.get(function.declaration);

        let local_variable = LocalVariable {
            identifier: declaration.parameters.len() + function.local_variables.len(),
            ty,
            attributes: Vec::new(),
        };
        let index = self.local_variables.add(local_variable);

        function.local_variables.push_front(index);
        index
    }
}
