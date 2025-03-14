//! (Internal) Metadata values.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Display;
use core::marker::PhantomData;

use alloc::string::ToString;

use crate::error;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::internal_bitcode::reference;
use crate::parser::bit_reader;
use crate::parser::bitcode_reader;
use crate::parser::codes;
use crate::parser::codes::debug_info_code::Flag;
use crate::parser::codes::dwarf_code::Tag;

/// Metadata value
#[derive(Debug, PartialEq, Clone)]
pub enum Metadata {
    /// Uninitialized Metadata Value.
    ///
    /// The LLVM specification allows forward-references to (yet) non-existing metadata values. Therefore,
    /// the parser will make use of this special value type to resolve the actual target at some
    /// later point where all values are known.
    Uninitialized,

    /// Single entry of metadata strings list.
    ///
    /// See [`MetadataLoader.cpp#L2140`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L2140).
    String {
        /// Underlying value.
        string: String,
    },

    /// Metadata value.
    ///
    /// See [MetaDataCodes](https://llvm.org/doxygen/namespacellvm_1_1bitc.html#a1439ec3246fdaf3a3b4fb4f4e2683c5c).
    Value {
        /// Underlying value.
        value: operand::OperandInternalRef,
    },

    /// Metadata describing a compile unit.
    ///
    /// See [`MetadataLoader.cpp#L2140`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1631).
    CompileUnit {
        /// Programming Source Language.
        language: codes::dwarf_code::Language,
        /// File name.
        file: MetadataInternalWeakRef,
        /// Producer
        producer: Option<MetadataInternalWeakRef>,
        /// Flag for optimized code.
        optimized: bool,
        /// Compiler flags.
        flags: Option<MetadataInternalWeakRef>,
        /// Rutime Version
        runtime_version: usize,
        /// File name for (optional) split debug information.
        split_debug_filename: Option<MetadataInternalWeakRef>,
        /// Debug symbol emission king.
        emission_kind: codes::debug_emisson_kind::DebugEmissionKind,
        /// Reference for `enum` types.
        enums: Option<MetadataInternalWeakRef>,
        /// Reference for retained types.
        retained_types: Option<MetadataInternalWeakRef>,
        /// List of subprograms.
        list_subprograms: Option<MetadataInternalWeakRef>,
        /// List of global variables.
        global_variables: Option<MetadataInternalWeakRef>,
        /// List of imported entities.
        imported_entries: Option<MetadataInternalWeakRef>,
    },

    /// Metadata describing a file.
    ///
    /// See [`MetadataLoader.cpp#L1607`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1607).
    File {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// File name.
        file: MetadataInternalWeakRef,
        /// Name of directory.
        directory: MetadataInternalWeakRef,
        /// Used algorithm for checksum.
        checksum_kind: Option<codes::checksum_kind::ChecksumKind>,
        /// Checksum.
        checksum: Option<MetadataInternalWeakRef>,
        /// Source.
        source: Option<MetadataInternalWeakRef>,
    },

    /// Metadata node.
    ///
    /// See [`MetadataLoader.cpp#L1289`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1289).
    Node {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Entries within surrounding node.
        values: Vec<MetadataInternalWeakRef>,
    },

    /// Name of metadata node.
    Name {
        /// Name of metata node.
        name: String,
    },

    /// Named metadata node.
    ///
    /// See [`MetadataLoader.cpp#L1289`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1289).
    NamedNode {
        /// Values for named node.
        values: Vec<MetadataInternalWeakRef>,
    },

    /// Subprogram node.
    ///
    /// See [`MetadataLoader.cpp#L1660`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1660).
    ///
    /// # TODO
    ///
    /// - TODO: Add annotations information.
    Subprogram {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Function scope.
        scope: MetadataInternalWeakRef,
        /// Function name.
        name: MetadataInternalWeakRef,
        /// Linkage type.
        linkage_name: Option<MetadataInternalWeakRef>,
        /// Associated file name.
        file: Option<MetadataInternalWeakRef>,
        /// Associated line number.
        line: usize,
        /// Associated type.
        ty: Option<MetadataInternalWeakRef>,
    },

    /// Basic type.
    ///
    /// See [`MetadataLoader.cpp#L1406`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1406).
    BasicType {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Basic type tag.
        tag: codes::dwarf_code::Tag,
        /// Type name.
        name: MetadataInternalWeakRef,
        /// Size of type.
        size: usize,
        /// Alignment of type.
        alignment: usize,
        /// Encoding of type.
        encoding: codes::dwarf_code::AttributeType,
        /// Auxiliary information related to type.
        debug_info_flag: Option<codes::debug_info_code::Flag>,
    },

    /// Derived type.
    ///
    /// See [`MetadataLoader.cpp#L1443`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1443).
    DerivedType {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Basic type tag.
        tag: codes::dwarf_code::Tag,
        /// Type name.
        name: Option<MetadataInternalWeakRef>,
        /// File name containing definition.
        file: Option<MetadataInternalWeakRef>,
        /// Line number containing definition.
        line: usize,
        /// Scope of definition.
        scope: Option<MetadataInternalWeakRef>,
        /// Base type.
        base_ty: Option<MetadataInternalWeakRef>,
        /// Size of type.
        size: usize,
        /// Alignment of type.
        alignment: usize,
        /// Offset (in bits) of member.
        offset: usize,
        /// Auxiliary information related to type.
        debug_info_flag: Option<codes::debug_info_code::Flag>,
        /// Extra data related to type.
        extra_data: Option<MetadataInternalWeakRef>,
        /// Associated address space.
        address_space: Option<usize>,
        /// Additional annotations.
        annotations: Option<MetadataInternalWeakRef>,
    },

    /// Subroutine type.
    ///
    /// See [`MetadataLoader.cpp#L1568`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1568).
    SubroutineType {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Auxiliary information related to type.
        debug_info_flag: Option<codes::debug_info_code::Flag>,
        /// Associated type.
        ty: MetadataInternalWeakRef,
        /// Calling convention.
        cc: Option<usize>,
    },

    /// Local variable.
    ///
    /// See [`MetadataLoader.cpp#L1969`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1969).
    LocalVariable {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Definition scope.
        scope: Option<MetadataInternalWeakRef>,
        /// Associated scope.
        name: MetadataInternalWeakRef,
        /// If non-zero, parameter number.
        arg_nr: usize,
        /// File name containing definition.
        file: Option<MetadataInternalWeakRef>,
        /// Line number containing definition.
        line: usize,
        /// Variable type.
        ty: Option<MetadataInternalWeakRef>,
        /// Auxiliary information related to type.
        debug_info_flag: codes::debug_info_code::Flag,
        /// Associated alignment.
        alignment: usize,
        /// Additional annotations.
        annotations: Option<MetadataInternalWeakRef>,
    },

    /// Expression.
    ///
    /// See [`MetadataLoader.cpp#L2013`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L2013).
    Expression {
        /// Flag for non-unique metadata values.
        distinct: bool,
    },

    /// Debug lexical block.
    ///
    /// See [`MetadataLoader.cpp#L1770`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1770).
    LexicalBlock {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Definition scope.
        scope: Option<MetadataInternalWeakRef>,
        /// File name.
        file: Option<MetadataInternalWeakRef>,
        /// Line number.
        line: usize,
        /// Column number.
        column: usize,
    },

    /// Debugging location.
    ///
    /// TODO: Add reference
    DebugLocation {
        /// Line number.
        line: usize,
        /// Column number.
        column: usize,
        /// Scope.
        scope: MetadataInternalWeakRef,
    },

    /// Subrange.
    ///
    /// See [`MetadataLoader.cpp#L1338`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1338).
    Subrange {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Cound.
        count: MetadataInternalWeakRef,
        /// Lower bound.
        lower_bound: Option<MetadataInternalWeakRef>,
        /// Upper bound.
        upper_bound: Option<MetadataInternalWeakRef>,
        /// Stride.
        stride: Option<MetadataInternalWeakRef>,
    },
    /// Composite type.
    ///
    /// See [`MetadataLoader.cpp#L1471`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1471).
    CompositeType {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// DWARF tag.
        tag: Tag,
        /// Name.
        name: Option<MetadataInternalWeakRef>,
        /// File.
        file: Option<MetadataInternalWeakRef>,
        /// Line.
        line: usize,
        /// Scope.
        scope: Option<MetadataInternalWeakRef>,
        /// Base type.
        base_ty: Option<MetadataInternalWeakRef>,
        /// Size.
        size: usize,
        /// Alignment.
        alignment: usize,
        /// Offset.
        offset: usize,
        /// DWARF flags
        flags: usize,
        /// Elements.
        elements: Option<MetadataInternalWeakRef>,
        /// Runtime language.
        runtime_language: Option<MetadataInternalWeakRef>,
        /// VTable holder.
        vtable_holder: Option<MetadataInternalWeakRef>,
        /// Template parameters.
        template_parameters: Option<MetadataInternalWeakRef>,
        /// Identifier.
        identifier: Option<MetadataInternalWeakRef>,
        /// Additional annotations.
        annotations: Option<MetadataInternalWeakRef>,
    },
    /// Location information.
    ///
    /// See [`MetadataLoader.cpp#L1300`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1300).
    Location {
        /// Line.
        line: usize,
        /// Column.
        column: usize,
        /// Scope.
        scope: MetadataInternalWeakRef,
        /// Scope.
        inlined_at: Option<MetadataInternalWeakRef>,
    },
    /// Global Variable Annotation.
    ///
    /// See [`MetadataLoader.cpp#L1885`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1885).
    GlobalVar {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Scope.
        scope: Option<MetadataInternalWeakRef>,
        /// Name.
        name: Option<MetadataInternalWeakRef>,
        /// Linkage name.
        linkage_name: Option<MetadataInternalWeakRef>,
        /// File.
        file: Option<MetadataInternalWeakRef>,
        /// Line.
        line: usize,
        /// Type
        ty: Option<MetadataInternalWeakRef>,
        /// Local flag.
        local: bool,
        /// Definition flag.
        definition: bool,
        /// Declaration.
        declaration: Option<MetadataInternalWeakRef>,
        /// Template parameters.
        template_parameters: Option<MetadataInternalWeakRef>,
        /// Alignment.
        alignment: usize,
        /// Annotations.
        annotations: Option<MetadataInternalWeakRef>,
    },
    /// Expression targeting Global Variable.
    ///
    /// See [`MetadataLoader.cpp#L2030`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L2030).
    GlobalVarExpr {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Target variable.
        variable: MetadataInternalWeakRef,
        /// Expression.
        expression: MetadataInternalWeakRef,
    },
    /// Enum entry.
    ///
    /// See [`MetadataLoader.cpp#L1383`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1383).
    Enumerator {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Target value.
        value: usize,
        /// Unsigned flag.
        unsigned: bool,
        /// (Optional) associated name.
        name: Option<MetadataInternalWeakRef>,
    },
    /// Label.
    ///
    /// See [`MetadataLoader.cpp#L2000`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L2000).
    Label {
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Scope.
        scope: MetadataInternalWeakRef,
        /// Label identifier.
        name: MetadataInternalWeakRef,
        /// File.
        file: MetadataInternalWeakRef,
        /// Line number.
        line: usize,
    },
}

impl Eq for Metadata {}

impl Display for Metadata {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Metadata::Uninitialized => write!(f, "(uninitialized)"),
            Metadata::String { string } => write!(f, "!\"{}\"", string),
            Metadata::Value { value } => write!(f, "{}", value),
            Metadata::CompileUnit {
                language,
                file,
                producer,
                optimized,
                flags,
                runtime_version,
                split_debug_filename,
                emission_kind,
                enums: enum_types,
                retained_types,
                list_subprograms,
                global_variables,
                imported_entries,
            } => {
                write!(f, "distinct !DICompileUnit(")?;
                write!(f, "language: {}", language)?;
                write!(f, ", file: {}", file)?;
                if let Some(producer) = producer {
                    write!(f, ", producer: {}", producer)?;
                }
                write!(f, ", isOptimized: {}", optimized)?;
                if let Some(flags) = flags {
                    write!(f, ", flags: {}", flags)?;
                }
                write!(f, ", runtimeVersion: {}", runtime_version)?;
                if let Some(split_debug_filename) = split_debug_filename {
                    write!(f, ", splitDebugFilename: {}", split_debug_filename)?;
                }
                write!(f, ", emissionKind: {}", emission_kind)?;
                if let Some(enum_types) = enum_types {
                    write!(f, ", enums: {}", enum_types)?;
                }
                if let Some(retained_types) = retained_types {
                    write!(f, ", retainedTypes: {}", retained_types)?;
                }
                if let Some(list_subprograms) = list_subprograms {
                    write!(f, ", listSubprograms: {}", list_subprograms)?;
                }
                if let Some(global_variables) = global_variables {
                    write!(f, ", globalVariables: {}", global_variables)?;
                }
                if let Some(imported_entries) = imported_entries {
                    write!(f, ", importedEntries: {}", imported_entries)?;
                }
                write!(f, ")")
            }
            Metadata::File {
                distinct,
                file,
                directory,
                checksum_kind,
                checksum,
                source,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIFile(filename: {}, directory: {}", file, directory)?;
                if let Some(checksum_kind) = checksum_kind {
                    write!(f, ", checksumkind: {}", checksum_kind)?;
                };
                if let Some(checksum) = checksum {
                    write!(f, ", checksum: {}", checksum)?;
                };
                if let Some(source) = source {
                    write!(f, ", source: {}", source)?;
                };
                write!(f, ")")
            }
            Metadata::Node { distinct, values } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }

                write!(f, "!{{")?;
                let values_len = values.len();
                for (i, value) in values.iter().enumerate() {
                    // XXX: LLVM IR seems to allow self references... we don't oO
                    if self as *const Metadata == value.as_ptr() as *const _ {
                        write!(f, "self")?;
                    } else {
                        write!(f, "{}", value)?;
                    }
                    if i < values_len - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, "}}")
            }
            Metadata::Name { name } => write!(f, "{}", name),
            Metadata::NamedNode { values } => {
                write!(f, "!{{")?;
                let values_len = values.len();
                for (i, value) in values.iter().enumerate() {
                    write!(f, "{}", value)?;
                    if i < values_len - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, "}}")
            }
            Metadata::Subprogram {
                distinct,
                scope: _,
                name,
                linkage_name,
                file,
                line,
                ty,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DISubprogram(name: {}", name)?;
                // XXX: LLVM IR seems to allow self references... we don't oO
                write!(f, "scope: ..., ")?;
                if let Some(linkage_name) = linkage_name {
                    write!(f, ", linkageName: {}", linkage_name)?;
                }
                if let Some(file) = file {
                    write!(f, ", file: {}", file)?;
                }
                write!(f, ", line: {}", line)?;
                if let Some(ty) = ty {
                    write!(f, ", type: {}", ty)?;
                }
                write!(f, ")")
            }
            Metadata::BasicType {
                distinct,
                tag,
                name,
                size,
                alignment,
                encoding,
                debug_info_flag,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIBasicType(")?;
                write!(f, "name: {}", name)?;
                match tag {
                    codes::dwarf_code::Tag::Null => { /* Nothing to do here */ }
                    _ => write!(f, ", tag: {}", tag)?,
                };
                write!(f, ", size: {}", size)?;
                if *alignment != 0 {
                    write!(f, ", alignment: {}", alignment)?;
                }
                write!(f, ", encoding: {}", encoding)?;
                if let Some(debug_info_flag) = debug_info_flag {
                    match debug_info_flag {
                        codes::debug_info_code::Flag::Zero => { /* Nothing to do here */ }
                        _ => {
                            write!(f, ", debugInfoFlag: {}", debug_info_flag)?;
                        }
                    }
                }
                write!(f, ")")
            }
            Metadata::DerivedType {
                distinct,
                tag,
                name,
                file,
                line,
                scope,
                base_ty,
                size,
                alignment,
                offset,
                debug_info_flag,
                extra_data,
                address_space,
                annotations,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIDerivedType(")?;
                write!(f, "tag: {}", tag)?;
                if let Some(name) = name {
                    write!(f, ", name: {}", name)?;
                }
                if let Some(file) = file {
                    write!(f, ", file: {}", file)?;
                }
                if *line != 0 {
                    write!(f, ", line: {}", line)?;
                }
                // XXX: LLVM IR seems to allow self references... we don't oO
                if let Some(_) = scope {
                    write!(f, ", scope: ...")?;
                }
                // XXX: LLVM IR seems to allow self references... we don't ;-)
                if let Some(_) = base_ty {
                    write!(f, ", baseType: ...")?;
                }
                if *size != 0 {
                    write!(f, ", size: {}", size)?;
                }
                if *alignment != 0 {
                    write!(f, ", alignment: {}", alignment)?;
                }
                if *offset != 0 {
                    write!(f, ", offset: {}", offset)?;
                }
                match debug_info_flag {
                    Some(debug_info_flag) if *debug_info_flag != Flag::Zero => {
                        write!(f, ", debugInfoFlag: {}", debug_info_flag).unwrap()
                    }
                    _ => { /* Nothing to do here! */ }
                }
                if let Some(extra_data) = extra_data {
                    write!(f, ", extra_data: {}", extra_data)?;
                }
                if let Some(address_space) = address_space {
                    write!(f, ", address_space: {}", address_space)?;
                }
                if let Some(annotations) = annotations {
                    write!(f, ", annotations: {}", annotations)?;
                }
                write!(f, ")")
            }
            Metadata::SubroutineType {
                distinct,
                debug_info_flag,
                ty,
                cc,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "DISubroutineType(")?;
                write!(f, "types: {}", ty)?;
                match debug_info_flag {
                    Some(debug_info_flag) if *debug_info_flag != Flag::Zero => {
                        write!(f, ", debugInfoFlag: {}", debug_info_flag).unwrap()
                    }
                    _ => { /* Nothing to do here! */ }
                }
                match cc {
                    Some(cc) if *cc != 0 => write!(f, ", callingconvention: {}", cc).unwrap(),
                    _ => { /* Nothing to do here! */ }
                }
                write!(f, ")")
            }
            Metadata::LocalVariable {
                distinct,
                scope,
                name,
                arg_nr,
                file,
                line,
                ty,
                debug_info_flag,
                alignment,
                annotations,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DILocalVariable(")?;
                write!(f, "name: {}", name)?;
                write!(f, ", argNr: {}", arg_nr)?;
                // XXX: LLVM IR seems to allow self references... we don't oO
                if let Some(_) = scope {
                    write!(f, ", scope: ...")?;
                }
                if let Some(file) = file {
                    write!(f, ", file: {}", file)?;
                }
                write!(f, ", line: {}", line)?;
                if let Some(ty) = ty {
                    write!(f, ", type: {}", ty)?;
                }
                write!(f, ", debugInfoFlag: {}", debug_info_flag)?;
                write!(f, ", alignment: {}", alignment)?;
                if let Some(annotations) = annotations {
                    write!(f, ", annotations: {}", annotations)?;
                }
                write!(f, ")")
            }
            Metadata::Expression { distinct } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIExpression")
            }
            Metadata::LexicalBlock {
                distinct,
                scope,
                file,
                line,
                column,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DILexicalBlock(")?;
                // XXX: LLVM IR seems to allow self references... we don't oO
                if let Some(_) = scope {
                    write!(f, "scope: ..., ")?;
                }
                if let Some(file) = file {
                    write!(f, "file: {}, ", file)?;
                }
                write!(f, "line: {}, ", line)?;
                write!(f, "column: {}", column)?;
                write!(f, ")")
            }
            Metadata::DebugLocation {
                line,
                column,
                scope: _,
            } => {
                write!(f, "!DILocation(")?;
                write!(f, "line: {}, ", line)?;
                write!(f, "column: {}, ", column)?;
                // XXX: LLVM IR seems to allow self references... we don't oO
                write!(f, "scope: ..., ")?;
                write!(f, ")")
            }
            Metadata::Subrange {
                distinct,
                count,
                lower_bound,
                upper_bound,
                stride,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }

                write!(f, "DISubrange(")?;
                write!(f, "count: {}", count)?;
                if let Some(_) = lower_bound {
                    todo!();
                }
                if let Some(_) = upper_bound {
                    todo!();
                }
                if let Some(_) = stride {
                    todo!();
                }
                write!(f, ")")
            }
            Metadata::CompositeType {
                distinct,
                tag,
                name,
                file,
                line,
                scope,
                base_ty,
                size,
                alignment,
                offset,
                flags,
                elements,
                runtime_language,
                vtable_holder,
                template_parameters,
                identifier,
                annotations,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }

                write!(f, "DICompositeType(")?;
                write!(f, "tag: {}", tag)?;
                if let Some(name) = name {
                    write!(f, ", name: {}", name)?;
                }
                if let Some(file) = file {
                    write!(f, ", file: {}", file)?;
                }
                if *line != 0 {
                    write!(f, ", line: {}", line)?;
                }
                // XXX: LLVM IR seems to allow self references... we don't oO
                if let Some(_) = scope {
                    write!(f, ", scope: ...")?;
                }
                // XXX: LLVM IR seems to allow self references... we don't ;-)
                if let Some(_) = base_ty {
                    write!(f, ", baseType: ...")?;
                }
                if *size != 0 {
                    write!(f, ", size: {}", size)?;
                }
                if *alignment != 0 {
                    write!(f, ", alignment: {}", alignment)?;
                }
                if *offset != 0 {
                    write!(f, ", offset: {}", offset)?;
                }
                if *flags != Flag::Zero as usize {
                    write!(f, ", flags: {}", Flag::Zero)?;
                    let mut i = 1;
                    while i <= 1 << 32 {
                        if flags & i != 0 {
                            if let Ok(flag) = Flag::try_from(i) {
                                write!(f, " | {}", flag)?;
                            }
                        }
                        i <<= 1;
                    }
                }
                if let Some(elements) = elements {
                    write!(f, ", elements: {}", elements)?;
                }
                if let Some(_) = runtime_language {
                    todo!();
                }
                if let Some(_) = vtable_holder {
                    todo!();
                }
                if let Some(_) = template_parameters {
                    todo!();
                }
                if let Some(annotations) = annotations {
                    write!(f, ", annotations: {}", annotations)?;
                }
                if let Some(identifier) = identifier {
                    write!(f, ", identifier: {}", identifier)?;
                }
                write!(f, ")")
            }
            Metadata::Location {
                line,
                column,
                scope,
                inlined_at,
            } => {
                write!(f, "!DILocation(")?;
                if *line != 0 {
                    write!(f, "line: {}, ", line)?;
                }
                if *column != 0 {
                    write!(f, "column: {}, ", column)?;
                }
                write!(f, "scope: {}", scope)?;
                if let Some(inline_at) = inlined_at {
                    write!(f, "inlinedAt: {}, ", inline_at)?;
                }
                write!(f, ")")
            }
            Metadata::GlobalVar {
                distinct,
                scope,
                name,
                linkage_name,
                file,
                line,
                ty,
                local,
                definition,
                declaration,
                template_parameters,
                alignment,
                annotations,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIGlobalVariable(")?;
                // XXX: LLVM IR seems to allow self references... we don't oO
                if let Some(_) = scope {
                    write!(f, "scope: ..., ")?;
                }
                if let Some(name) = name {
                    write!(f, "name: {}, ", name)?;
                }
                if let Some(linkage_name) = linkage_name {
                    write!(f, "linkageName: {}, ", linkage_name)?;
                }
                if let Some(file) = file {
                    write!(f, "file: {}, ", file)?;
                }
                if *line != 0 {
                    write!(f, "line: {}, ", line)?;
                }
                if let Some(ty) = ty {
                    write!(f, "type: {}, ", ty)?;
                }
                write!(f, "isLocal: {}, ", local)?;
                write!(f, "isDefinition: {}, ", definition)?;
                if let Some(template_parameters) = template_parameters {
                    write!(f, "templateParams: {}, ", template_parameters)?;
                }
                if let Some(declaration) = declaration {
                    write!(f, "declaration: {}, ", declaration)?;
                }
                if *alignment != 0 {
                    write!(f, "align: {}", alignment)?;
                }
                if let Some(annotations) = annotations {
                    write!(f, "{}", annotations)?;
                }
                write!(f, ")")
            }
            Metadata::GlobalVarExpr {
                distinct,
                variable,
                expression,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(
                    f,
                    "!DIGlobalVariable(var: {}, expr: {})",
                    variable, expression
                )
            }
            Metadata::Enumerator {
                distinct,
                value,
                unsigned,
                name,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIEnumerator(")?;
                write!(f, "value: {}", value)?;
                if let Some(name) = name {
                    write!(f, ", name: {}", name)?;
                }
                write!(f, ", isUnsigned: {}", unsigned)?;
                write!(f, ")")
            }
            Metadata::Label {
                distinct,
                scope,
                name,
                file,
                line,
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DILabel(")?;
                write!(f, "name: {}", name)?;
                write!(f, ", file: {}", file)?;
                if *line != 0 {
                    write!(f, ", line: {}", line)?;
                }
                write!(f, ", scope: {}", scope)?;
                write!(f, ")")
            }
        }
    }
}

impl<'a> ProcessRecord<Metadata> for bitcode_reader::BitcodeReader<'a> {
    fn process_record(
        &mut self,
        record: record::Record,
    ) -> Result<PhantomData<Metadata>, error::ParserError> {
        match record {
            record::Record::AbbreviatedRecord(record) => self.process_abbrev_record(record),
            record::Record::UnabbreviatedRecord(record) => self.process_unabbrev_record(record),
        }
    }

    /// Process abbreviated record within `Metadata` block.
    ///
    /// * `record`: Abbreviated record
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Metadata>, error::ParserError> {
        /* Parse record code */
        let code = match record.values.get(0) {
            Some(code) => code,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to parse code of metadata entry: {}", error);
                return Err(error);
            }
        };
        let code = match code {
            record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to parse code of {}: {}", code, error);
                return Err(error);
            }
        };
        let code = match codes::metadata_code::MetadataCode::try_from(code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of {}: {}", code, error);
                return Err(error);
            }
        };

        match code {
            codes::metadata_code::MetadataCode::Value => todo!(),
            codes::metadata_code::MetadataCode::Node => todo!(),
            codes::metadata_code::MetadataCode::Name => {
                /* Read name */
                let mut name = String::new();
                let operand = match record.values.get(1) {
                    Some(operand) => operand,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse metadata name entry: {}", error);
                        return Err(error);
                    }
                };
                match operand {
                    record::AbbreviatedRecordOperand::ArrayOperand { values } => {
                        for value in values {
                            match value {
                                record::AbbreviatedRecordOperand::FixedWidthOperand { value }
                                | record::AbbreviatedRecordOperand::VariableWidthOperand {
                                    value,
                                } => {
                                    name.push(char::from_u32(*value as u32).unwrap_or('�'));
                                }
                                _ => {
                                    let error = error::ParserError::InvalidRecordOperandType;
                                    log::error!("Unable to parse character of {}: {}", code, error);
                                }
                            }
                        }
                    }
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse metadata name entry: {}", error);
                        return Err(error);
                    }
                };

                let metadata = Metadata::Name { name: name.clone() };
                log::debug!("{}", metadata);
                self.current_metadata_name = Some(name);
            }
            codes::metadata_code::MetadataCode::DistinctNode => todo!(),
            codes::metadata_code::MetadataCode::Kind => todo!(),
            codes::metadata_code::MetadataCode::Location => {
                /* Operand 0: Parse line */
                let line = match record.values.get(2) {
                    Some(line) => line,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse line of {}: {}", code, error);
                        return Err(error);
                    }
                };
                let line = match line {
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse line of {}: {}", code, error);
                        return Err(error);
                    }
                };

                /* Operand 1: Read column */
                let column = match record.values.get(3) {
                    Some(column) => column,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse column of {}: {}", code, error);
                        return Err(error);
                    }
                };
                let column = match column {
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse column of {}: {}", code, error);
                        return Err(error);
                    }
                };

                /* Operand 2: Read scope */
                let scope = match record.values.get(4) {
                    Some(scope) => scope,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        return Err(error);
                    }
                };
                let scope = match scope {
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        return Err(error);
                    }
                };
                let scope = match self.get_or_create_metadata(scope + 1) {
                    Some(scope) => scope,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        return Err(error);
                    }
                };

                /* Operand 3: Read inlining information */
                let inlined_at = match record.values.get(5) {
                    Some(inlined_at) => inlined_at,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse \"inlined-at\" of {}: {}", code, error);
                        return Err(error);
                    }
                };
                let inlined_at = match inlined_at {
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    record::AbbreviatedRecordOperand::LiteralOperand { value } => *value,
                    record::AbbreviatedRecordOperand::FixedWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse \"inlined-at\" of {}: {}", code, error);
                        return Err(error);
                    }
                };
                let inlined_at = self.get_or_create_metadata(inlined_at);

                let metadata = Metadata::Location {
                    line,
                    column,
                    scope,
                    inlined_at,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::NamedNode => todo!(),
            codes::metadata_code::MetadataCode::Attachment => todo!(),
            codes::metadata_code::MetadataCode::GenericDebug => todo!(),
            codes::metadata_code::MetadataCode::Subrange => todo!(),
            codes::metadata_code::MetadataCode::Enumerator => todo!(),
            codes::metadata_code::MetadataCode::BasicType => todo!(),
            codes::metadata_code::MetadataCode::File => todo!(),
            codes::metadata_code::MetadataCode::DerivedType => todo!(),
            codes::metadata_code::MetadataCode::CompositeType => todo!(),
            codes::metadata_code::MetadataCode::SubroutineType => todo!(),
            codes::metadata_code::MetadataCode::CompileUnit => todo!(),
            codes::metadata_code::MetadataCode::Subprogram => todo!(),
            codes::metadata_code::MetadataCode::LexicalBlock => todo!(),
            codes::metadata_code::MetadataCode::LexicalBlockFile => todo!(),
            codes::metadata_code::MetadataCode::Namespace => todo!(),
            codes::metadata_code::MetadataCode::TemplateType => todo!(),
            codes::metadata_code::MetadataCode::TemplateValue => todo!(),
            codes::metadata_code::MetadataCode::GlobalVar => todo!(),
            codes::metadata_code::MetadataCode::LocalVar => todo!(),
            codes::metadata_code::MetadataCode::Expression => todo!(),
            codes::metadata_code::MetadataCode::ObjcProperty => todo!(),
            codes::metadata_code::MetadataCode::ImportedEntity => todo!(),
            codes::metadata_code::MetadataCode::Module => todo!(),
            codes::metadata_code::MetadataCode::Macro => todo!(),
            codes::metadata_code::MetadataCode::MacroFile => todo!(),
            codes::metadata_code::MetadataCode::Strings => {
                /* Read number of strings */
                let number = match record.values.get(1) {
                    Some(number) => number,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse number of {}: {}", code, error);
                        return Err(error);
                    }
                };
                let number = match number {
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse number of {}: {}", code, error);
                        return Err(error);
                    }
                };

                /* Read offset of strings */
                let offset = match record.values.get(2) {
                    Some(offset) => offset,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse offset of {}: {}", code, error);
                        return Err(error);
                    }
                };
                let offset = match offset {
                    record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse offset of {}: {}", code, error);
                        return Err(error);
                    }
                };

                /* Read strings */
                let strings = match record.values.get(3) {
                    Some(offset) => offset,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse  metadata strings: {}", error);
                        return Err(error);
                    }
                };
                let strings: Vec<u8> = match strings {
                    record::AbbreviatedRecordOperand::BlobOperand { values } => {
                        values.iter().map(|e| *e as u8).collect()
                    }
                    _ => {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!("Unable to parse  metadata strings: {}", error);
                        return Err(error);
                    }
                };

                /* Sanity check */
                if strings.len() < offset {
                    let error = error::ParserError::InvalidRecordOperandType;
                    log::error!("Unable to parse blob of {}: {}", code, error);
                    return Err(error);
                }

                /* Parse strings */
                let mut drag = offset;
                let mut bitreader = bit_reader::BitReader::new(&strings[0..offset]);
                for _i in 0..number {
                    let length = match bitreader.get_variable_width_integer(6) {
                        Ok(length) => length,
                        Err(error) => {
                            log::error!("Unable to parse length of {}: {}", code, error);
                            return Err(error);
                        }
                    };

                    /* Sanity check */
                    if drag + length > strings.len() {
                        let error = error::ParserError::InvalidRecordOperandType;
                        log::error!(
                            "Unable to parse next string from blob of {}: {}",
                            code,
                            error
                        );
                        return Err(error);
                    }

                    let string = String::from_utf8(
                        strings[drag..drag + length]
                            .iter()
                            .map(|e| *e as u8)
                            .collect(),
                    )
                    .unwrap();

                    let metadata = Metadata::String { string };
                    log::debug!("{}", metadata);
                    self.update_metadata(metadata);

                    drag += length;
                }
            }
            codes::metadata_code::MetadataCode::GlobalDeclAttachment => {
                log::warn!("{} are currently unssupported!", code);
            }
            codes::metadata_code::MetadataCode::GlobalVarExpr => todo!(),
            codes::metadata_code::MetadataCode::IndexOffset => {
                /* Nothing to do here! */
                log::trace!("Ignoring {}", code);
            }
            codes::metadata_code::MetadataCode::Index => {
                /* Nothing to do here! */
                log::trace!("Ignoring {}", code);
            }
            codes::metadata_code::MetadataCode::Label => todo!(),
            codes::metadata_code::MetadataCode::StringType => todo!(),
            codes::metadata_code::MetadataCode::CommonBlock => todo!(),
            codes::metadata_code::MetadataCode::GenericSubrange => todo!(),
            codes::metadata_code::MetadataCode::ArgList => todo!(),
        }

        return Ok(PhantomData::default());
    }

    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Metadata>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        let code = match codes::metadata_code::MetadataCode::try_from(record.code) {
            Ok(code) => code,
            Err(error) => {
                log::error!("Unable to parse code of metadata entry: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        match code {
            codes::metadata_code::MetadataCode::Value => {
                /* Parse type of value */
                let type_idx = match record.operands.get(0) {
                    Some(type_idx) => *type_idx,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse type of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let _ty = match self.get_type(&mut bitcode, type_idx) {
                    Some(ty) => ty.clone(),
                    None => {
                        let error = error::ParserError::UnknownType;
                        log::error!("Unable to parse type of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Parse value */
                let value_idx = match record.operands.get(1) {
                    Some(value_idx) => *value_idx,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse value metadata entry: {}", error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let value = self.get_or_create_operand(value_idx);
                let metadata = Metadata::Value { value };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::Node => {
                let mut values = Vec::new();
                for (i, operand) in record.operands.iter().enumerate() {
                    if *operand == 0 {
                        continue;
                    }
                    let metadata = match self.get_or_create_metadata(*operand) {
                        Some(metadata) => metadata,
                        None => {
                            let error = error::ParserError::UnknownMetadata;
                            log::error!(
                                "Unable to parse value {} ({}/{}) of {}: {}",
                                operand,
                                i,
                                record.operands.len(),
                                code,
                                error
                            );
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };

                    values.push(metadata);
                }

                let metadata = Metadata::Node {
                    distinct: false,
                    values,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::Name => todo!(),
            codes::metadata_code::MetadataCode::DistinctNode => {
                let mut values = Vec::new();
                for operand in &record.operands {
                    let metadata = match self.get_or_create_metadata(*operand) {
                        Some(metadata) => metadata,
                        None => {
                            let error = error::ParserError::UnknownMetadata;
                            log::error!("Unable to parse value of {}: {}", code, error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };

                    values.push(metadata);
                }

                let metadata = Metadata::Node {
                    distinct: true,
                    values,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::Kind => todo!(),
            codes::metadata_code::MetadataCode::Location => todo!(),
            codes::metadata_code::MetadataCode::NamedNode => {
                let mut values = Vec::new();
                for operand in &record.operands {
                    let metadata = match self.get_or_create_metadata(*operand + 1) {
                        Some(metadata) => metadata,
                        None => {
                            let error = error::ParserError::UnknownMetadata;
                            log::error!("Unable to parse value of {}: {}", code, error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };

                    values.push(metadata.clone());
                }

                let metadata = Metadata::NamedNode { values };
                log::debug!("{}", metadata);

                let name = self
                    .current_metadata_name
                    .as_ref()
                    .unwrap_or(&"�".to_string())
                    .clone();
                bitcode
                    .named_metadata
                    .insert(name, MetadataInternalRef::new(metadata));
            }
            codes::metadata_code::MetadataCode::Attachment => todo!(),
            codes::metadata_code::MetadataCode::GenericDebug => todo!(),
            codes::metadata_code::MetadataCode::Subrange => {
                let (version, distinct) = match record.operands.get(0) {
                    Some(operand) => (operand >> 1, operand & 1 != 0),
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                match version {
                    0 => todo!(),
                    1 => todo!(),
                    2 => {
                        /* Operand 1: Count */
                        let value_idx = match record.operands.get(1) {
                            Some(value_idx) => *value_idx,
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse value metadata entry: {}", error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        let count = match self.get_or_create_metadata(value_idx) {
                            Some(count) => count,
                            None => {
                                let error = error::ParserError::UnknownMetadata;
                                log::error!("Unable to parse count of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 2: Lower bound */
                        let value_idx = match record.operands.get(2) {
                            Some(value_idx) => *value_idx,
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse value metadata entry: {}", error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        let lower_bound = self.get_or_create_metadata(value_idx);

                        /* Operand 3: Upper bound */
                        let value_idx = match record.operands.get(3) {
                            Some(value_idx) => *value_idx,
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse value metadata entry: {}", error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        let upper_bound = self.get_or_create_metadata(value_idx);

                        /* Operand 4: Stride */
                        let value_idx = match record.operands.get(4) {
                            Some(value_idx) => *value_idx,
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse value metadata entry: {}", error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        let stride = self.get_or_create_metadata(value_idx);

                        let metadata = Metadata::Subrange {
                            distinct,
                            count,
                            lower_bound,
                            upper_bound,
                            stride,
                        };
                        log::debug!("{}", metadata);
                        self.update_metadata(metadata);
                    }
                    _ => panic!("Unsupported version of {}: {}", code, version),
                }
            }
            codes::metadata_code::MetadataCode::Enumerator => {
                /* Operand 0: Parse distinct, unsigned/big integer flag */
                let (distinct, unsigned, big) = match record.operands.get(0) {
                    Some(operand) => (
                        operand & 0b1 != 0,
                        operand & 0b10 != 0,
                        operand & 0b100 != 0,
                    ),
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to parse distinct, unsigned and big-integer flag of {}: {}",
                            code,
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse value */
                let value = match big {
                    true => {
                        let bits = match record.operands.get(1) {
                            Some(bits) => bits,
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!(
                                    "Unable to parse number of bits of {}: {}",
                                    code,
                                    error
                                );
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        let words = record.operands.len() - 3;

                        let mut value: u64 = 0;
                        for i in 0..words {
                            let mut tmp = match record.operands.get(3 + i) {
                                Some(tmp) => *tmp as u64,
                                None => {
                                    let error = error::ParserError::InvalidRecordOperandNumber;
                                    log::error!("Unable to parse value of {}: {}", code, error);
                                    self.bitcode = Some(bitcode);
                                    return Err(error);
                                }
                            };

                            tmp = match (tmp & 1) == 0 {
                                true => tmp >> 1,
                                false => (!(tmp >> 1)) + 1,
                            };
                            value |= tmp << (bits * i);
                        }

                        value as usize
                    }
                    false => todo!(),
                };

                /* Operand 2: Parse name */
                let name = match record.operands.get(2) {
                    Some(idx) => self.get_or_create_metadata(*idx),
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse number of bits of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let metadata = Metadata::Enumerator {
                    distinct,
                    value,
                    unsigned,
                    name,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::BasicType => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => *distinct != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse tag */
                let tag = match record.operands.get(1) {
                    Some(tag) => *tag,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse tag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let tag = match codes::dwarf_code::Tag::try_from(tag) {
                    Ok(tag) => tag,
                    Err(error) => {
                        log::error!("Unable to parse tag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 2: Parse name */
                let name = match record.operands.get(2) {
                    Some(name) => *name,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let name = match self.get_or_create_metadata(name) {
                    Some(name) => name,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 3: Parse size */
                let size = match record.operands.get(3) {
                    Some(size) => *size,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse size of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 4: Parse alignment */
                let alignment = match record.operands.get(4) {
                    Some(alignment) => *alignment,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse alignment of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 5: Parse encoding */
                let encoding = match record.operands.get(5) {
                    Some(encoding) => *encoding,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse encoding of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let encoding = match codes::dwarf_code::AttributeType::try_from(encoding) {
                    Ok(encoding) => encoding,
                    Err(error) => {
                        log::error!("Unable to parse encoding of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* (Optional) operand 6: Parse debug info flag */
                let debug_info_flag = match record.operands.get(6) {
                    Some(debug_info_flag) => {
                        match codes::debug_info_code::Flag::try_from(*debug_info_flag) {
                            Ok(debug_info_flag) => Some(debug_info_flag),
                            Err(error) => {
                                log::error!(
                                    "Unable to parse debug info flag of {}: {}",
                                    code,
                                    error
                                );
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        }
                    }
                    None => None,
                };

                let metadata = Metadata::BasicType {
                    distinct,
                    tag,
                    name,
                    size,
                    alignment,
                    encoding,
                    debug_info_flag,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::File => {
                /* Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => *distinct != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Parse filename */
                let file = match record.operands.get(1) {
                    Some(file) => *file,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse filename of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let file = match self.get_or_create_metadata(file) {
                    Some(file) => file,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse filename of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Parse directory */
                let directory = match record.operands.get(2) {
                    Some(directory) => *directory,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse directory of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let directory = match self.get_or_create_metadata(directory) {
                    Some(directory) => directory,
                    None => {
                        log::warn!("Unknown directory, assuming \"\"");
                        bitcode
                            .metadata
                            .push(MetadataInternalRef::new(Metadata::String {
                                string: "".to_string(),
                            }));
                        bitcode.metadata.last().unwrap().downgrade()
                    }
                };

                /* Parse checksum (if necessary) */
                let mut checksum_kind = None;
                let mut checksum = None;
                if record.operands.len() >= 5 {
                    let cs_kind = match record.operands.get(3) {
                        Some(cs_kind) => *cs_kind,
                        None => {
                            let error = error::ParserError::InvalidRecordOperandNumber;
                            log::error!("Unable to parse checksum kind of {}: {}", code, error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };

                    let cs = match record.operands.get(4) {
                        Some(cs) => *cs,
                        None => {
                            let error = error::ParserError::InvalidRecordOperandNumber;
                            log::error!("Unable to parse checksum of {}: {}", code, error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };

                    if cs_kind != 0 && cs != 0 {
                        checksum_kind = match codes::checksum_kind::ChecksumKind::try_from(cs_kind)
                        {
                            Ok(checksum_kind) => Some(checksum_kind),
                            Err(error) => {
                                log::error!("Unable to parse checksum kind of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };
                    }

                    checksum = self.get_or_create_metadata(cs);
                }

                /* Parse source */
                let mut source = None;
                if record.operands.len() == 6 {
                    let src = match record.operands.get(5) {
                        Some(src) => *src,
                        None => {
                            let error = error::ParserError::InvalidRecordOperandNumber;
                            log::error!("Unable to parse source of {}: {}", code, error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };
                    source = match self.get_or_create_metadata(src) {
                        Some(src) => Some(src),
                        None => {
                            let error = error::ParserError::UnknownMetadata;
                            log::error!("Unable to parse source of {}: {}", code, error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };
                }

                let metadata = Metadata::File {
                    distinct,
                    file,
                    directory,
                    checksum_kind,
                    checksum,
                    source,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::DerivedType => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => *distinct != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse tag */
                let tag = match record.operands.get(1) {
                    Some(tag) => *tag,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse tag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let tag = match codes::dwarf_code::Tag::try_from(tag) {
                    Ok(tag) => tag,
                    Err(error) => {
                        log::error!("Unable to parse tag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 2: Parse name */
                let name = match record.operands.get(2) {
                    Some(name) => *name,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let name = self.get_or_create_metadata(name);

                /* Operand 3: Parse file */
                let file = match record.operands.get(3) {
                    Some(file) => *file,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse file of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let file = self.get_or_create_metadata(file);

                /* Operand 4: Parse line */
                let line = match record.operands.get(4) {
                    Some(line) => *line,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse line of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 5: Parse scope */
                let scope = match record.operands.get(5) {
                    Some(scope) => *scope,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let scope = self.get_or_create_metadata(scope);

                /* Operand 6: Parse base type */
                let base_type = match record.operands.get(6) {
                    Some(base_type) => *base_type,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse base type of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let base_type = self.get_or_create_metadata(base_type);

                /* Operand 7: Parse size */
                let size = match record.operands.get(7) {
                    Some(size) => *size,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse size of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 8: Parse alignment */
                let alignment = match record.operands.get(8) {
                    Some(alignment) => *alignment,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse alignment of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 9: Parse offset */
                let offset = match record.operands.get(9) {
                    Some(offset) => *offset,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse offset of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /*  Operand 10: Parse debug info flag */
                let debug_info_flag = match record.operands.get(10) {
                    Some(debug_info_flag) => {
                        match codes::debug_info_code::Flag::try_from(*debug_info_flag) {
                            Ok(debug_info_flag) => Some(debug_info_flag),
                            Err(error) => {
                                log::error!(
                                    "Unable to parse debug info flag of {}: {}",
                                    code,
                                    error
                                );
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        }
                    }
                    None => None,
                };

                /* Operand 11: Parse extra data */
                let extra_data = match record.operands.get(11) {
                    Some(extra_data) => *extra_data,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse extra data of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let extra_data = self.get_or_create_metadata(extra_data);

                /* Operand 12: Parse address space */
                let address_space = match record.operands.get(12) {
                    Some(address_space) => match address_space {
                        0 => None,
                        x => Some(x - 1),
                    },
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse address space of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 13: Parse annotations */
                let annotations = match record.operands.get(13) {
                    Some(annotations) => *annotations,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse annotations of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let annotations = self.get_or_create_metadata(annotations);

                let metadata = Metadata::DerivedType {
                    distinct,
                    tag,
                    name,
                    file,
                    line,
                    scope,
                    base_ty: base_type,
                    size,
                    alignment,
                    offset,
                    debug_info_flag,
                    extra_data,
                    address_space,
                    annotations,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::CompositeType => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => *distinct != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse tag */
                let tag = match record.operands.get(1) {
                    Some(tag) => *tag,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse tag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let tag = match codes::dwarf_code::Tag::try_from(tag) {
                    Ok(tag) => tag,
                    Err(error) => {
                        log::error!("Unable to parse tag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 2: Parse name */
                let name = match record.operands.get(2) {
                    Some(name) => *name,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let name = self.get_or_create_metadata(name);

                /* Operand 3: Parse file */
                let file = match record.operands.get(3) {
                    Some(file) => *file,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse file of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let file = self.get_or_create_metadata(file);

                /* Operand 4: Parse line */
                let line = match record.operands.get(4) {
                    Some(line) => *line,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse line of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 5: Parse scope */
                let scope = match record.operands.get(5) {
                    Some(scope) => *scope,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let scope = self.get_or_create_metadata(scope);

                /* Operand 6: Parse base type */
                let base_ty = match record.operands.get(6) {
                    Some(base_ty) => *base_ty,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse base type of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let base_ty = self.get_or_create_metadata(base_ty);

                /* Operand 7: Parse size */
                let size = match record.operands.get(7) {
                    Some(size) => *size,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse size of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 8: Parse alignment */
                let alignment = match record.operands.get(8) {
                    Some(alignment) => *alignment,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse alignment of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 9: Parse offset */
                let offset = match record.operands.get(9) {
                    Some(offset) => *offset,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse offset of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /*  Operand 10: Parse debug info flags */
                let flags = match record.operands.get(10) {
                    Some(flags) => *flags,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse offset of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 11: Parse elements */
                let elements = match record.operands.get(11) {
                    Some(elements) => *elements,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse elements of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let elements = self.get_or_create_metadata(elements);

                /* Operand 12: Parse runtime language */
                let runtime_language = match record.operands.get(12) {
                    Some(runtime_language) => *runtime_language,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse runtime language of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let runtime_language = self.get_or_create_metadata(runtime_language);

                /* Operand 13: Parse vtable holder */
                let vtable_holder = match record.operands.get(13) {
                    Some(vtable_holder) => *vtable_holder,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse vtable holder of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let vtable_holder = self.get_or_create_metadata(vtable_holder);

                /* Operand 14: Parse tempalte parameters */
                let template_parameters = match record.operands.get(14) {
                    Some(template_parameters) => *template_parameters,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse template parameters of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let template_parameters = self.get_or_create_metadata(template_parameters);

                /* Operand 15: Parse identifier */
                let identifier = match record.operands.get(15) {
                    Some(identifier) => *identifier,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse identifier of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let identifier = self.get_or_create_metadata(identifier);

                /* Operands: Unknown operands */
                for i in 16..21 {
                    if let Some(value) = record.operands.get(i) {
                        log::warn!("Ignoring {}th operand of {}: {}!", i, code, value);
                    }
                }

                /* Operand 21: Parse annotations */
                let annotations = match record.operands.get(21) {
                    Some(annotations) => self.get_or_create_metadata(*annotations),
                    None => None,
                };

                let metadata = Metadata::CompositeType {
                    distinct,
                    tag,
                    name,
                    file,
                    line,
                    scope,
                    base_ty,
                    size,
                    alignment,
                    offset,
                    flags,
                    elements,
                    runtime_language,
                    vtable_holder,
                    template_parameters,
                    identifier,
                    annotations,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::SubroutineType => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => *distinct != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /*  Operand 1: Parse debug info flag */
                let debug_info_flag = match record.operands.get(1) {
                    Some(debug_info_flag) => {
                        match codes::debug_info_code::Flag::try_from(*debug_info_flag) {
                            Ok(debug_info_flag) => Some(debug_info_flag),
                            Err(error) => {
                                log::error!(
                                    "Unable to parse debug info flag of {}: {}",
                                    code,
                                    error
                                );
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        }
                    }
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 2: Parse type */
                let ty = match record.operands.get(2) {
                    Some(ty) => *ty,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse type of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let ty = match self.get_or_create_metadata(ty) {
                    Some(ty) => ty,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse type of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 3: Parse CC */
                let cc = match record.operands.get(3) {
                    Some(cc) => Some(*cc),
                    None => None,
                };

                let metadata = Metadata::SubroutineType {
                    distinct,
                    debug_info_flag,
                    ty,
                    cc,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::CompileUnit => {
                /* Skip operand 0: CompileUnit is *always* distinct. */

                /* Operand 1: Parse source language */
                let source_language = match record.operands.get(1) {
                    Some(source_language) => *source_language,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse source language of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let source_language = match codes::dwarf_code::Language::try_from(source_language) {
                    Ok(source_language) => source_language,
                    Err(error) => {
                        log::error!("Unable to parse source language of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 2: Parse file name */
                let file = match record.operands.get(2) {
                    Some(file_idx) => *file_idx,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse file name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let file = match self.get_or_create_metadata(file) {
                    Some(file) => file,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse file name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 3: Parse producer */
                let producer = match record.operands.get(3) {
                    Some(producer) => self.get_or_create_metadata(*producer),
                    None => None,
                };

                /* Operand 4: Optimization flag */
                let optimized = match record.operands.get(4) {
                    Some(optimized) => *optimized != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse optimization flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 5: Parse flags */
                let flags = match record.operands.get(5) {
                    Some(flags) => *flags,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse flags of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let flags = self.get_or_create_metadata(flags);

                /* Operand 6: Parse runtime version */
                let runtime_version = match record.operands.get(6) {
                    Some(runtime_version) => *runtime_version,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse runtime version of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 7: Parse split debug filename */
                let split_debug_filename = match record.operands.get(7) {
                    Some(split_debug_filename) => *split_debug_filename,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to split split debug filename of {}: {}",
                            code,
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let split_debug_filename = self.get_or_create_metadata(split_debug_filename);

                /* Operand 8: Parse emission kind */
                let emission_kind = match record.operands.get(8) {
                    Some(emission_kind) => *emission_kind,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse emisson kind of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let emission_kind =
                    match codes::debug_emisson_kind::DebugEmissionKind::try_from(emission_kind) {
                        Ok(emission_kind) => emission_kind,
                        Err(error) => {
                            log::error!("Unable to parse emisson kind of {}: {}", code, error);
                            self.bitcode = Some(bitcode);
                            return Err(error);
                        }
                    };

                /* Operand 9: Parse enum types */
                let enum_types = match record.operands.get(9) {
                    Some(enum_types) => *enum_types,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to split split debug filename of {}: {}",
                            code,
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let enum_types = self.get_or_create_metadata(enum_types);

                /* Operand 10: Parse retained types */
                let retained_types = match record.operands.get(10) {
                    Some(retained_types) => *retained_types,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to split split debug filename of {}: {}",
                            code,
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let retained_types = self.get_or_create_metadata(retained_types);

                /* Operand 11: Parse list of subprograms */
                let list_subprograms = match record.operands.get(11) {
                    Some(list_subprograms) => *list_subprograms,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse list subprograms of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let list_subprograms = self.get_or_create_metadata(list_subprograms);

                /* Operand 12: Parse global variables */
                let global_variables = match record.operands.get(12) {
                    Some(global_variables) => *global_variables,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to split split debug filename of {}: {}",
                            code,
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let global_variables = self.get_or_create_metadata(global_variables);

                /* Operand 13: Parse imported entries */
                let imported_entries = match record.operands.get(13) {
                    Some(imported_entries) => *imported_entries,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!(
                            "Unable to split split debug filename of {}: {}",
                            code,
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let imported_entries = self.get_or_create_metadata(imported_entries);

                for (i, operand) in record.operands[14..].iter().enumerate() {
                    log::warn!(
                        "Ignoring operand {} (\"{}\") of metadata compile unit entry",
                        14 + i,
                        operand
                    );
                }

                let metadata = Metadata::CompileUnit {
                    language: source_language,
                    file,
                    producer,
                    optimized,
                    flags,
                    runtime_version,
                    split_debug_filename,
                    emission_kind,
                    enums: enum_types,
                    retained_types,
                    list_subprograms,
                    global_variables,
                    imported_entries,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::Subprogram => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => *distinct != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse scope */
                let scope = match record.operands.get(1) {
                    Some(scope) => *scope,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let scope = match self.get_or_create_metadata(scope) {
                    Some(scope) => scope,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 2: Parse name */
                let name = match record.operands.get(2) {
                    Some(name) => *name,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let name = match self.get_or_create_metadata(name) {
                    Some(name) => name,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 3: Parse linkage name */
                let linkage_name = match record.operands.get(3) {
                    Some(linkage_name) => *linkage_name,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse linkage name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let linkage_name = self.get_or_create_metadata(linkage_name);

                /* Operand 4: Parse file */
                let file = match record.operands.get(4) {
                    Some(file) => *file,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse file of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let file = self.get_or_create_metadata(file);

                /* Operand 5: Parse line */
                let line = match record.operands.get(5) {
                    Some(line) => *line,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse line of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 6: Parse type */
                let ty = match record.operands.get(6) {
                    Some(ty) => *ty,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse ty of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let ty = self.get_or_create_metadata(ty);

                for (i, operand) in record.operands[7..].iter().enumerate() {
                    log::warn!(
                        "Ignoring operand {} (\"{}\") of metadata subprogram entry",
                        7 + i,
                        operand
                    );
                }

                let metadata = Metadata::Subprogram {
                    distinct,
                    scope,
                    name,
                    linkage_name,
                    file,
                    line,
                    ty,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::LexicalBlock => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => (*distinct & 0b1) != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse scope */
                let scope = match record.operands.get(1) {
                    Some(scope) => *scope,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let scope = self.get_or_create_metadata(scope);

                /* Operand 2: Parse file */
                let file = match record.operands.get(2) {
                    Some(file) => *file,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse file of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let file = self.get_or_create_metadata(file);

                /* Operand 3: Parse line */
                let line = match record.operands.get(3) {
                    Some(line) => *line,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse line of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 4: Parse column */
                let column = match record.operands.get(4) {
                    Some(column) => *column,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse column of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let metadata = Metadata::LexicalBlock {
                    distinct,
                    scope,
                    file,
                    line,
                    column,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::LexicalBlockFile => todo!(),
            codes::metadata_code::MetadataCode::Namespace => todo!(),
            codes::metadata_code::MetadataCode::TemplateType => todo!(),
            codes::metadata_code::MetadataCode::TemplateValue => todo!(),
            codes::metadata_code::MetadataCode::GlobalVar => {
                let (version, distinct) = match record.operands.get(0) {
                    Some(operand) => (operand >> 1, operand & 1 != 0),
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                match version {
                    0 => todo!(),
                    1 => todo!(),
                    2 => {
                        /* Operand 1: Parse scope */
                        let scope = match record.operands.get(1) {
                            Some(scope) => self.get_or_create_metadata(*scope),
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse scope of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 2: Parse name */
                        let name = match record.operands.get(2) {
                            Some(name) => self.get_or_create_metadata(*name),
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse name of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 3: Parse linkage name */
                        let linkage_name = match record.operands.get(3) {
                            Some(linkage_name) => self.get_or_create_metadata(*linkage_name),
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse linkage name of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 4: Parse file */
                        let file = match record.operands.get(4) {
                            Some(file) => self.get_or_create_metadata(*file),
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse file of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 5: Parse line */
                        let line = match record.operands.get(5) {
                            Some(line) => *line,
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse line of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 6: Parse  type */
                        let ty = match record.operands.get(6) {
                            Some(ty) => self.get_or_create_metadata(*ty),
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse type of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 7: Parse local */
                        let local = match record.operands.get(7) {
                            Some(local) => *local != 0,
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse local of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 8: Parse definition */
                        let definition = match record.operands.get(8) {
                            Some(definition) => *definition != 0,
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse definition of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 9: Parse declaration */
                        let declaration = match record.operands.get(9) {
                            Some(declaration) => self.get_or_create_metadata(*declaration),
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse declaration of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 10: Parse template parameters */
                        let template_parameters = match record.operands.get(10) {
                            Some(template_parameters) => {
                                self.get_or_create_metadata(*template_parameters)
                            }
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!(
                                    "Unable to parse template parameters of {}: {}",
                                    code,
                                    error
                                );
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 11: Parse alignment */
                        let alignment = match record.operands.get(11) {
                            Some(alignment) => *alignment,
                            None => {
                                let error = error::ParserError::InvalidRecordOperandNumber;
                                log::error!("Unable to parse alignment of {}: {}", code, error);
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        };

                        /* Operand 12: Parse annotations */
                        let annotations = match record.operands.get(12) {
                            Some(annotations) => self.get_or_create_metadata(*annotations),
                            None => None,
                        };

                        let metadata = Metadata::GlobalVar {
                            distinct,
                            scope,
                            name,
                            linkage_name,
                            file,
                            line,
                            ty,
                            local,
                            definition,
                            declaration,
                            template_parameters,
                            alignment,
                            annotations,
                        };
                        log::debug!("{}", metadata);
                        self.update_metadata(metadata);
                    }
                    _ => panic!("Unsupported version of {}: {}", code, version),
                }
            }
            codes::metadata_code::MetadataCode::LocalVar => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => (*distinct & 0b1) != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse scope */
                let scope = match record.operands.get(1) {
                    Some(scope) => *scope,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let scope = self.get_or_create_metadata(scope);

                /* Operand 2: Parse name */
                let name = match record.operands.get(2) {
                    Some(name) => *name,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let name = match self.get_or_create_metadata(name) {
                    Some(name) => name,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 3: Parse file */
                let file = match record.operands.get(3) {
                    Some(file) => *file,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse file of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let file = self.get_or_create_metadata(file);

                /* Operand 4: Parse line */
                let line = match record.operands.get(4) {
                    Some(line) => *line,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse line of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 5: Parse type */
                let ty = match record.operands.get(5) {
                    Some(ty) => *ty,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse ty of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let ty = self.get_or_create_metadata(ty);

                /* Operand 6: Parse argument number */
                let arg_nr = match record.operands.get(6) {
                    Some(arg_nr) => *arg_nr,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse arg_nr of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 7: Parse debug info flag */
                let debug_info_flag = match record.operands.get(7) {
                    Some(debug_info_flag) => {
                        match codes::debug_info_code::Flag::try_from(*debug_info_flag) {
                            Ok(debug_info_flag) => debug_info_flag,
                            Err(error) => {
                                log::error!(
                                    "Unable to parse debug info flag of {}: {}",
                                    code,
                                    error
                                );
                                self.bitcode = Some(bitcode);
                                return Err(error);
                            }
                        }
                    }
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse debug info flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 8: Parse alignment */
                let alignment = match record.operands.get(8) {
                    Some(alignment) => *alignment,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse alignment of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 9: Parse annotations */
                let annotations = match record.operands.get(9) {
                    Some(annotations) => *annotations,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse annotations of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let annotations = self.get_or_create_metadata(annotations);

                let metadata = Metadata::LocalVariable {
                    distinct,
                    scope,
                    name,
                    arg_nr,
                    file,
                    line,
                    ty,
                    debug_info_flag,
                    alignment,
                    annotations,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::Expression => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => (*distinct & 0b1) != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let metadata = Metadata::Expression { distinct };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::ObjcProperty => todo!(),
            codes::metadata_code::MetadataCode::ImportedEntity => todo!(),
            codes::metadata_code::MetadataCode::Module => todo!(),
            codes::metadata_code::MetadataCode::Macro => todo!(),
            codes::metadata_code::MetadataCode::MacroFile => todo!(),
            codes::metadata_code::MetadataCode::Strings => todo!(),
            codes::metadata_code::MetadataCode::GlobalDeclAttachment => {
                log::warn!("{} are currently unsupported!", code);
            }
            codes::metadata_code::MetadataCode::GlobalVarExpr => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => (*distinct & 0b1) != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse variable */
                let variable = match record.operands.get(1) {
                    Some(variable) => variable,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse variable of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let variable = match self.get_or_create_metadata(*variable) {
                    Some(variable) => variable,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse variable of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 2: Parse Expression */
                let expression = match record.operands.get(2) {
                    Some(expression) => expression,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse expression of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };
                let expression = match self.get_or_create_metadata(*expression) {
                    Some(expression) => expression,
                    None => {
                        let error = error::ParserError::UnknownMetadata;
                        log::error!("Unable to parse expression of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let metadata = Metadata::GlobalVarExpr {
                    distinct,
                    variable,
                    expression,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::IndexOffset => todo!(),
            codes::metadata_code::MetadataCode::Index => todo!(),
            codes::metadata_code::MetadataCode::Label => {
                /* Operand 0: Parse distinct */
                let distinct = match record.operands.get(0) {
                    Some(distinct) => (*distinct & 0b1) != 0,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse distinct flag of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 1: Parse scope */
                let scope = match record.operands.get(1) {
                    Some(scope) => self.get_or_create_metadata(*scope).unwrap(),
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse scope of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 2: Parse name */
                let name = match record.operands.get(2) {
                    Some(name) => self.get_or_create_metadata(*name).unwrap(),
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse name of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 3: Parse file */
                let file = match record.operands.get(3) {
                    Some(file) => self.get_or_create_metadata(*file).unwrap(),
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse file of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                /* Operand 4: Parse line */
                let line = match record.operands.get(4) {
                    Some(line) => *line,
                    None => {
                        let error = error::ParserError::InvalidRecordOperandNumber;
                        log::error!("Unable to parse line of {}: {}", code, error);
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                };

                let metadata = Metadata::Label {
                    distinct,
                    scope,
                    name,
                    file,
                    line,
                };
                log::debug!("{}", metadata);
                self.update_metadata(metadata);
            }
            codes::metadata_code::MetadataCode::StringType => todo!(),
            codes::metadata_code::MetadataCode::CommonBlock => todo!(),
            codes::metadata_code::MetadataCode::GenericSubrange => todo!(),
            codes::metadata_code::MetadataCode::ArgList => todo!(),
        }

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}

/// Mutable (shared) metadata reference.
pub type MetadataInternalRef = reference::InternalReference<Metadata>;

/// Weak but mutable (shared) metadata reference.
pub type MetadataInternalWeakRef = reference::InternalWeakReference<Metadata>;

/// Trait to receive debugging information.
pub trait DebugInformation {
    /// Receive debug information.
    fn get_debug_info(&self) -> Option<MetadataInternalRef>;

    /// Set debug information.
    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>);
}

impl<'a> bitcode_reader::BitcodeReader<'a> {
    pub(crate) fn parse_llvm_dbg_declare(
        &self,
        idx_operand: usize,
        idx_local_var: usize,
        idx_expression: usize,
    ) -> (
        MetadataInternalRef,
        MetadataInternalRef,
        MetadataInternalRef,
    ) {
        let idx_operand = isize::try_from(idx_operand as i32).unwrap();
        let idx_local_var = isize::try_from(idx_local_var as i32).unwrap();
        let idx_expression = isize::try_from(idx_expression as i32).unwrap();

        let offset_operand = idx_operand - idx_expression;
        let offset_local_var = idx_local_var - idx_expression;
        let offset_expression = idx_expression - idx_expression;

        let idx_base = self
            .current_metadata
            .iter()
            .position(|metadata| matches!(&*metadata.as_ref(), Metadata::Expression { .. }))
            .unwrap() as isize;

        let operand =
            self.current_metadata[usize::try_from(idx_base - offset_operand).unwrap()].clone();
        let local_var =
            self.current_metadata[usize::try_from(idx_base - offset_local_var).unwrap()].clone();
        let expression =
            self.current_metadata[usize::try_from(idx_base - offset_expression).unwrap()].clone();

        (operand, local_var, expression)
    }

    /// Get raw metadata for provided index. If no entry with the respective index exists, create
    /// an uninitialized one and return it.
    ///
    /// * `idx`: 1-based index to metadata table.
    pub(crate) fn get_or_create_metadata(&mut self, idx: usize) -> Option<MetadataInternalWeakRef> {
        if idx == 0 {
            return None;
        }
        let idx = idx - 1;

        // Create additional entries
        while idx >= self.current_metadata.len() {
            self.current_metadata
                .push(MetadataInternalRef::new(Metadata::Uninitialized));
        }

        // Return reference to entry
        let metadata = self.current_metadata[idx].clone();
        log::trace!(
            "Reading {} from metadata array (position: {})",
            metadata,
            idx + 1
        );
        return Some(metadata.downgrade());
    }

    /// Update entries of metadata tables.
    ///
    /// * `metadata`: Source metadata.
    pub(crate) fn update_metadata(&mut self, metadata: Metadata) {
        // Add new default entry (if necessary)
        while self.current_metadata_idx >= self.current_metadata.len() {
            self.current_metadata
                .push(MetadataInternalRef::new(Metadata::Uninitialized));
        }

        // Update entry
        assert!(
            *self.current_metadata[self.current_metadata_idx].as_ref() == Metadata::Uninitialized
        );
        log::trace!(
            "Updating metadata array: {} => {} (position: {})",
            self.current_metadata[self.current_metadata_idx],
            metadata,
            self.current_metadata_idx + 1
        );
        *self.current_metadata[self.current_metadata_idx].as_mut() = metadata;

        // Increment metadata index
        self.current_metadata_idx += 1;
    }
}
