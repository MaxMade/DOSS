//! LLVM Representation of a function.

use crate::internal_bitcode::bitcode::DumpIR;

use alloc::string::ToString;

use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Display;
use core::hash::Hash;

use crate::bitcode::attribute;
// use crate::bitcode::instructions::instruction;
use crate::bitcode::local_variable;
use crate::bitcode::r#type as ty;
use crate::bitcode::r#type::Typed;
use crate::bitcode::reference;
use crate::parser::codes;

/// Module Function
///
/// See [MODULE_CODE_FUNCTION Record](https://www.llvm.org/docs/BitCodeFormat.html#module-code-function-record).
#[derive(Debug, Clone)]
pub struct Function {
    /// Function identifier.
    pub identifier: String,
    /// Parameter list.
    pub parameters: Vec<local_variable::LocalVariableRef>,
    /// Variadic flag.
    pub variadic: bool,
    /// List of local variables (excluding parameters).
    pub local_variables: VecDeque<local_variable::LocalVariableRef>,
    /// Pointer type (function are treated much like opaque pointers)
    pub ty: ty::TypeRef,
    /// Function type.
    pub fn_ty: ty::TypeRef,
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
    // /// Instruction list.
    // pub instructions: Vec<instruction::InstructionRef>,
    // /// List of basic blocks.
    // pub basic_blocks: Vec<basic_block::BasicBlockRef>,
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
            // for basic_block in self.basic_blocks.iter() {
            //     match basic_block.as_ref().get_id() {
            //         0 => { /* Nothing to do here */ }
            //         x => {
            //             writer.write_fmt(format_args!("  {}:\n", x)).unwrap();
            //         }
            //     }
            //     for instruction in basic_block.as_ref().instructions.iter().map(|e| e.as_ref()) {
            //         writer
            //             .write_fmt(format_args!("    {}\n", instruction))
            //             .unwrap();
            //     }
            // }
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
                variadic, ret_ty, ..
            } => (*variadic, ret_ty.clone()),
            _ => panic!("Unable to create a function of type '{}'", ty),
        };

        Self {
            identifier,
            parameters,
            variadic,
            local_variables: VecDeque::new(),
            ty: ty::TypeRef::new(ty::Type::OpaquePointer { addr_space: 0 }),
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
            // instructions: Vec::new(),
            // basic_blocks: Vec::new(),
            attributes,
            ret_attributes,
        }
    }

    ///// Get predecessors of provided basic block.
    /////
    ///// * `basic_block`: Basic block.
    //pub fn get_predecessors(
    //    &self,
    //    basic_block: basic_block::BasicBlockRef,
    //) -> impl Iterator<Item = basic_block::BasicBlockRef> + '_ {
    //    assert!(&basic_block.as_ref().id < &self.basic_blocks.len());
    //    let ret = self
    //        .basic_blocks
    //        .iter()
    //        .cloned()
    //        .filter(move |bb| basic_block.as_ref().predecessors.contains(&bb.as_ref().id));
    //    ret
    //}

    ///// Get predecessors of provided basic block.
    /////
    ///// * `basic_block`: Basic block.
    //pub fn get_successors(
    //    &self,
    //    basic_block: basic_block::BasicBlockRef,
    //) -> impl Iterator<Item = basic_block::BasicBlockRef> + '_ {
    //    assert!(&basic_block.as_ref().id < &self.basic_blocks.len());
    //    let ret = self
    //        .basic_blocks
    //        .iter()
    //        .cloned()
    //        .filter(move |bb| basic_block.as_ref().successors.contains(&bb.as_ref().id));
    //    ret
    //}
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

impl Typed for Function {
    fn typed(&self) -> ty::TypeRef {
        self.ty.clone()
    }
}

/// Mutable (shared) reference for functions.
pub type FunctionRef = reference::Reference<Function>;
