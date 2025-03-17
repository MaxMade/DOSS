//! Metadata values.

use core::cmp::Ordering;
use core::fmt::Display;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::string::String;
use alloc::vec::Vec;

use crate::bitcode::bitcode::DumpIR;
use crate::bitcode::operand;
use crate::bitcode::r#type::Typed;
use crate::bitcode::reference;
use crate::parser::codes;
use crate::parser::codes::debug_info_code::Flag;
use crate::parser::codes::dwarf_code::Tag;

/// Unique identifier for each [`Metadata`] entry.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct MetadataID(usize);

impl Display for MetadataID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "!{}", self.0)
    }
}

impl MetadataID {
    /// Create an new, unique [`MetadataID`].
    pub fn new() -> MetadataID {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        Self(COUNTER.fetch_add(1, AtomicOrdering::Relaxed))
    }
}

/// Metadata value
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Metadata {
    /// [`Metadata`].
    ID(MetadataID),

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
        value: operand::Operand,
    },

    /// Metadata describing a compile unit.
    ///
    /// See [`MetadataLoader.cpp#L2140`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1631).
    CompileUnit {
        /// Unique identifier
        id: MetadataID,
        /// Programming Source Language.
        language: codes::dwarf_code::Language,
        /// File name.
        file: MetadataID,
        /// Producer
        producer: Option<MetadataRef>,
        /// Flag for optimized code.
        optimized: bool,
        /// Compiler flags.
        flags: Option<MetadataRef>,
        /// Rutime Version
        runtime_version: usize,
        /// File name for (optional) split debug information.
        split_debug_filename: Option<MetadataRef>,
        /// Debug symbol emission king.
        emission_kind: codes::debug_emisson_kind::DebugEmissionKind,
        /// Reference for `enum` types.
        enums: Option<MetadataID>,
        /// Reference for retained types.
        retained_types: Option<MetadataID>,
        /// List of subprograms.
        list_subprograms: Option<MetadataRef>,
        /// List of global variables.
        global_variables: Option<MetadataID>,
        /// List of imported entities.
        imported_entries: Option<MetadataRef>,
    },

    /// Metadata describing a file.
    ///
    /// See [`MetadataLoader.cpp#L1607`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1607).
    File {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// File name.
        file: MetadataRef,
        /// Name of directory.
        directory: Option<MetadataRef>,
        /// Used algorithm for checksum.
        checksum_kind: Option<codes::checksum_kind::ChecksumKind>,
        /// Checksum.
        checksum: Option<MetadataRef>,
        /// Source.
        source: Option<MetadataRef>,
    },

    /// Metadata node.
    ///
    /// See [`MetadataLoader.cpp#L1289`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1289).
    Node {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Entries within surrounding node.
        values: Vec<MetadataRef>,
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
        /// Unique identifier
        id: MetadataID,
        /// Values for named node.
        values: Vec<MetadataRef>,
    },

    /// Subprogram node.
    ///
    /// See [`MetadataLoader.cpp#L1660`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1660).
    Subprogram {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Function scope.
        scope: MetadataID,
        /// Function name.
        name: MetadataRef,
        /// Linkage type.
        linkage_name: Option<MetadataRef>,
        /// Associated file name.
        file: Option<MetadataID>,
        /// Associated line number.
        line: usize,
        /// Associated type.
        ty: MetadataID,
    },

    /// Basic type.
    ///
    /// See [`MetadataLoader.cpp#L1406`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1406).
    BasicType {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Basic type tag.
        tag: codes::dwarf_code::Tag,
        /// Type name.
        name: MetadataRef,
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
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Basic type tag.
        tag: codes::dwarf_code::Tag,
        /// Type name.
        name: Option<MetadataRef>,
        /// File name containing definition.
        file: Option<MetadataID>,
        /// Line number containing definition.
        line: usize,
        /// Scope of definition.
        scope: Option<MetadataID>,
        /// Base type.
        base_ty: Option<MetadataID>,
        /// Size of type.
        size: usize,
        /// Alignment of type.
        alignment: usize,
        /// Offset (in bits) of member.
        offset: usize,
        /// Auxiliary information related to type.
        debug_info_flag: Option<codes::debug_info_code::Flag>,
        /// Extra data related to type.
        extra_data: Option<MetadataRef>,
        /// Associated address space.
        address_space: Option<usize>,
        /// Additional annotations.
        annotations: Option<MetadataID>,
    },

    /// Subroutine type.
    ///
    /// See [`MetadataLoader.cpp#L1568`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1568).
    SubroutineType {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Auxiliary information related to type.
        debug_info_flag: Option<codes::debug_info_code::Flag>,
        /// Associated type.
        ty: MetadataID,
        /// Calling convention.
        cc: Option<usize>,
    },

    /// Local variable.
    ///
    /// See [`MetadataLoader.cpp#L1969`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1969).
    LocalVariable {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Definition scope.
        scope: Option<MetadataID>,
        /// Associated scope.
        name: MetadataRef,
        /// If non-zero, parameter number.
        arg_nr: usize,
        /// File name containing definition.
        file: Option<MetadataID>,
        /// Line number containing definition.
        line: usize,
        /// Variable type.
        ty: MetadataID,
        /// Auxiliary information related to type.
        debug_info_flag: codes::debug_info_code::Flag,
        /// Associated alignment.
        alignment: usize,
        /// Additional annotations.
        annotations: Option<MetadataID>,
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
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Definition scope.
        scope: Option<MetadataID>,
        /// File name.
        file: Option<MetadataID>,
        /// Line number.
        line: usize,
        /// Column number.
        column: usize,
    },

    /// Debugging location.
    ///
    /// TODO: Add reference
    DebugLocation {
        /// Unique identifier
        id: MetadataID,
        /// Line number.
        line: usize,
        /// Column number.
        column: usize,
        /// Scope.
        scope: MetadataID,
    },
    /// Subrange.
    ///
    /// See [`MetadataLoader.cpp#L1770`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1338).
    Subrange {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Cound.
        count: MetadataRef,
        /// Lower bound.
        lower_bound: Option<MetadataRef>,
        /// Upper bound.
        upper_bound: Option<MetadataRef>,
        /// Stride.
        stride: Option<MetadataRef>,
    },
    /// Composite type.
    ///
    /// See [`MetadataLoader.cpp#L1471`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1471).
    CompositeType {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// DWARF tag.
        tag: Tag,
        /// Name.
        name: Option<MetadataRef>,
        /// File.
        file: Option<MetadataID>,
        /// Line.
        line: usize,
        /// Scope.
        scope: Option<MetadataID>,
        /// Base type.
        base_ty: Option<MetadataID>,
        /// Size.
        size: usize,
        /// Alignment.
        alignment: usize,
        /// Offset.
        offset: usize,
        /// DWARF flags
        flags: usize,
        /// Elements.
        elements: Option<MetadataID>,
        /// Runtime language.
        runtime_language: Option<MetadataRef>,
        /// VTable holder.
        vtable_holder: Option<MetadataRef>,
        /// Template parameters.
        template_parameters: Option<MetadataRef>,
        /// Identifier.
        identifier: Option<MetadataRef>,
        /// Annotations.
        annotations: Option<MetadataID>,
    },
    /// Location information.
    ///
    /// See [`MetadataLoader.cpp#L1300`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1300).
    Location {
        /// Unique identifier
        id: MetadataID,
        /// Line.
        line: usize,
        /// Column.
        column: usize,
        /// Scope.
        scope: MetadataID,
        /// Scope.
        inlined_at: Option<MetadataRef>,
    },
    /// Global Variable Annotation.
    ///
    /// See [`MetadataLoader.cpp#L1885`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1885).
    GlobalVar {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Scope.
        scope: Option<MetadataID>,
        /// Name.
        name: Option<MetadataRef>,
        /// Linkage name.
        linkage_name: Option<MetadataRef>,
        /// File.
        file: Option<MetadataID>,
        /// Line.
        line: usize,
        /// Type
        ty: MetadataID,
        /// Local flag.
        local: bool,
        /// Definition flag.
        definition: bool,
        /// Declaration.
        declaration: Option<MetadataID>,
        /// Template parameters.
        template_parameters: Option<MetadataRef>,
        /// Alignment.
        alignment: usize,
        /// Annotations.
        annotations: Option<MetadataID>,
    },
    /// Expression targeting Global Variable.
    ///
    /// See [`MetadataLoader.cpp#L2030`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L2030).
    GlobalVarExpr {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Target variable.
        variable: MetadataID,
        /// Expression.
        expression: MetadataRef,
    },
    /// Enum entry.
    ///
    /// See [`MetadataLoader.cpp#L1383`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L1383).
    Enumerator {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Target value.
        value: usize,
        /// Unsigned flag.
        unsigned: bool,
        /// (Optional) associated name.
        name: Option<MetadataRef>,
    },
    /// Label.
    ///
    /// See [`MetadataLoader.cpp#L2000`](https://github.com/llvm/llvm-project/blob/08bd84e8a6358eb412fcef279f8875e2d69a3374/llvm/lib/Bitcode/Reader/MetadataLoader.cpp#L2000).
    Label {
        /// Unique identifier
        id: MetadataID,
        /// Flag for non-unique metadata values.
        distinct: bool,
        /// Scope.
        scope: MetadataID,
        /// Label identifier.
        name: MetadataRef,
        /// File.
        file: MetadataID,
        /// Line number.
        line: usize,
    },
}

impl Metadata {
    /// Try to get [`MetadataRef`] from [`Metadata`].
    pub fn id(&self) -> Option<MetadataID> {
        match self {
            Metadata::ID(id) => Some(*id),
            Metadata::String { .. } => None,
            Metadata::Value { .. } => None,
            Metadata::CompileUnit { id, .. } => Some(*id),
            Metadata::File { id, .. } => Some(*id),
            Metadata::Node { id, .. } => Some(*id),
            Metadata::Name { .. } => None,
            Metadata::NamedNode { id, .. } => Some(*id),
            Metadata::Subprogram { id, .. } => Some(*id),
            Metadata::BasicType { id, .. } => Some(*id),
            Metadata::DerivedType { id, .. } => Some(*id),
            Metadata::SubroutineType { id, .. } => Some(*id),
            Metadata::LocalVariable { id, .. } => Some(*id),
            Metadata::Expression { .. } => None,
            Metadata::LexicalBlock { id, .. } => Some(*id),
            Metadata::DebugLocation { id, .. } => Some(*id),
            Metadata::Subrange { id, .. } => Some(*id),
            Metadata::CompositeType { id, .. } => Some(*id),
            Metadata::Location { id, .. } => Some(*id),
            Metadata::GlobalVar { id, .. } => Some(*id),
            Metadata::GlobalVarExpr { id, .. } => Some(*id),
            Metadata::Enumerator { id, .. } => Some(*id),
            Metadata::Label { id, .. } => Some(*id),
        }
    }
}

impl Ord for Metadata {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.id(), other.id()) {
            (Some(a), Some(b)) => a.cmp(&b),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            _ => Ordering::Equal,
        }
    }
}

impl PartialOrd for Metadata {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        match (self.id(), other.id()) {
            (Some(a), Some(b)) => a.partial_cmp(&b),
            (Some(_), None) => Some(Ordering::Less),
            (None, Some(_)) => Some(Ordering::Greater),
            _ => Some(Ordering::Equal),
        }
    }
}

impl DumpIR for Metadata {
    fn dump_ir(&self, writer: &mut dyn core::fmt::Write) {
        match self.id() {
            Some(id) => write!(writer, "{} = ", id).unwrap(),
            None => return,
        }

        match self {
            Metadata::ID(id) => writeln! {writer, "{}", id}.unwrap(),
            Metadata::String { string } => writeln!(writer, "\"{}\"", string).unwrap(),
            Metadata::Value { value } => writeln!(writer, "{} {}", value.typed(), value).unwrap(),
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
                ..
            } => {
                write!(writer, "distinct !DICompileUnit(").unwrap();
                write!(writer, "language: {}, ", language).unwrap();
                write!(writer, "file: {}, ", file).unwrap();
                if let Some(producer) = producer {
                    write!(writer, "producer: {}, ", producer).unwrap();
                }
                write!(writer, "isOptimized: {}, ", optimized).unwrap();
                if let Some(flags) = flags {
                    write!(writer, "flags: {}, ", flags).unwrap();
                }
                if let Some(split_debug_filename) = split_debug_filename {
                    write!(writer, "splitDebugFilename: {}, ", split_debug_filename).unwrap();
                }
                write!(writer, "emissionKind: {}, ", emission_kind).unwrap();
                if let Some(enum_types) = enum_types {
                    write!(writer, "enums: {}, ", enum_types).unwrap();
                }
                if let Some(retained_types) = retained_types {
                    write!(writer, "retainedTypes: {}, ", retained_types).unwrap();
                }
                if let Some(list_subprograms) = list_subprograms {
                    write!(writer, "listSubprograms: {}, ", list_subprograms).unwrap();
                }
                if let Some(global_variables) = global_variables {
                    write!(writer, "globals: {}, ", global_variables).unwrap();
                }
                if let Some(imported_entries) = imported_entries {
                    write!(writer, "importedEntries: {}, ", imported_entries).unwrap();
                }
                write!(writer, "runtimeVersion: {}", runtime_version).unwrap();
                writeln!(writer, ")").unwrap();
            }
            Metadata::File {
                distinct,
                file,
                directory,
                checksum_kind,
                checksum,
                source,
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DIFile(",).unwrap();
                write!(writer, "filename: {}, ", file).unwrap();
                if let Some(checksum_kind) = checksum_kind {
                    write!(writer, "checksumkind: {}, ", checksum_kind).unwrap();
                };
                if let Some(checksum) = checksum {
                    write!(writer, "checksum: {}, ", checksum).unwrap();
                };
                if let Some(source) = source {
                    write!(writer, "source: {}, ", source).unwrap();
                };
                match directory {
                    Some(directory) => write!(writer, "directory: {}", directory).unwrap(),
                    None => write!(writer, "directory: \"\"").unwrap(),
                };
                writeln!(writer, ")").unwrap();
            }
            Metadata::Node {
                distinct, values, ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!{{").unwrap();
                let num_values = values.len();
                for (i, value) in values.iter().enumerate() {
                    match value.id() {
                        Some(id) => write!(writer, "{}", id).unwrap(),
                        None if matches!(&*value.as_ref(), Metadata::String { .. }) => {
                            write!(writer, "!{}", value).unwrap()
                        }
                        _ => write!(writer, "{}", value).unwrap(),
                    };
                    if i < num_values - 1 {
                        write!(writer, ", ").unwrap();
                    }
                }
                writeln!(writer, "}}").unwrap();
            }
            Metadata::Name { name } => write!(writer, "{}", name).unwrap(),
            Metadata::NamedNode { values, .. } => {
                write!(writer, "!{{").unwrap();
                let num_values = values.len();
                for (i, value) in values.iter().enumerate() {
                    match value.id() {
                        Some(id) => write!(writer, "{}", id).unwrap(),
                        None => write!(writer, "{}", value).unwrap(),
                    };
                    if i < num_values - 1 {
                        write!(writer, ", ").unwrap();
                    }
                }
                writeln!(writer, "}}").unwrap();
            }
            Metadata::Subprogram {
                distinct,
                scope,
                name,
                linkage_name,
                file,
                line,
                ty,
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DISubprogram(name: {}, ", name).unwrap();
                write!(writer, "scope: {}, ", scope).unwrap();
                if let Some(linkage_name) = linkage_name {
                    write!(writer, "linkageName: {}, ", linkage_name).unwrap();
                }
                if let Some(file) = file {
                    write!(writer, "file: {}, ", file).unwrap();
                }
                write!(writer, "line: {}, ", line).unwrap();
                write!(writer, "type: {}", ty).unwrap();
                writeln!(writer, ")").unwrap();
            }
            Metadata::BasicType {
                distinct,
                tag,
                name,
                size,
                alignment,
                encoding,
                debug_info_flag,
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DIBasicType(").unwrap();
                write!(writer, "name: {}, ", name).unwrap();
                match tag {
                    codes::dwarf_code::Tag::Null => { /* Nothing to do here */ }
                    _ => write!(writer, "tag: {}, ", tag).unwrap(),
                };
                write!(writer, "size: {}, ", size).unwrap();
                if *alignment != 0 {
                    write!(writer, "alignment: {}, ", alignment).unwrap();
                }
                if let Some(debug_info_flag) = debug_info_flag {
                    match debug_info_flag {
                        codes::debug_info_code::Flag::Zero => { /* Nothing to do here */ }
                        _ => {
                            write!(writer, "debugInfoFlag: {}, ", debug_info_flag).unwrap();
                        }
                    }
                }
                write!(writer, "encoding: {}", encoding).unwrap();
                writeln!(writer, ")").unwrap();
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
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DIDerivedType(").unwrap();
                if let Some(base_ty) = base_ty {
                    write!(writer, "baseType: {}, ", base_ty).unwrap();
                } else {
                    write!(writer, "baseType: null, ").unwrap();
                }
                if let Some(name) = name {
                    write!(writer, "name: {}, ", name).unwrap();
                }
                if let Some(file) = file {
                    write!(writer, "file: {}, ", file).unwrap();
                }
                if *line != 0 {
                    write!(writer, "line: {}, ", line).unwrap();
                }
                if let Some(scope) = scope {
                    write!(writer, "scope: {}, ", scope).unwrap();
                }
                if *size != 0 {
                    write!(writer, "size: {}, ", size).unwrap();
                }
                if *alignment != 0 {
                    write!(writer, "alignment: {}, ", alignment).unwrap();
                }
                if *offset != 0 {
                    write!(writer, "offset: {}, ", offset).unwrap();
                }
                match debug_info_flag {
                    Some(debug_info_flag) if *debug_info_flag != Flag::Zero => {
                        write!(writer, "debugInfoFlag: {}, ", debug_info_flag).unwrap()
                    }
                    _ => { /* Nothing to do here! */ }
                }
                if let Some(extra_data) = extra_data {
                    write!(writer, "extra_data: {}, ", extra_data).unwrap();
                }
                if let Some(address_space) = address_space {
                    write!(writer, "address_space: {}, ", address_space).unwrap();
                }
                if let Some(annotations) = annotations {
                    log::warn!("Ignore annotations \"{}\"", annotations);
                }
                write!(writer, "tag: {}", tag).unwrap();
                writeln!(writer, ")").unwrap();
            }
            Metadata::SubroutineType {
                distinct,
                debug_info_flag,
                ty,
                cc,
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DISubroutineType(").unwrap();
                write!(writer, "types: {}", ty).unwrap();
                match debug_info_flag {
                    Some(debug_info_flag) if *debug_info_flag != Flag::Zero => {
                        write!(writer, "debugInfoFlag: {}, ", debug_info_flag).unwrap()
                    }
                    _ => { /* Nothing to do here! */ }
                }
                match cc {
                    Some(cc) if *cc != 0 => write!(writer, "callingconvention: {}, ", cc).unwrap(),
                    _ => { /* Nothing to do here! */ }
                }
                writeln!(writer, ")").unwrap();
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
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DILocalVariable(").unwrap();
                write!(writer, "name: {}, ", name).unwrap();
                write!(writer, "arg: {}, ", arg_nr).unwrap();
                write!(writer, "type: {}, ", ty).unwrap();
                if let Some(scope) = scope {
                    write!(writer, "scope: {}, ", scope).unwrap();
                }
                if let Some(file) = file {
                    write!(writer, "file: {}, ", file).unwrap();
                }
                if *debug_info_flag != Flag::Zero {
                    write!(writer, "debugInfoFlag: {}, ", debug_info_flag).unwrap();
                }
                if *alignment != 0 {
                    write!(writer, "alignment: {}, ", alignment).unwrap();
                }
                if let Some(annotations) = annotations {
                    log::warn!("Ignore annotations \"{}\"", annotations);
                }
                write!(writer, "line: {}", line).unwrap();
                writeln!(writer, ")").unwrap();
            }
            Metadata::Expression { distinct } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DIExpression()").unwrap();
            }
            Metadata::LexicalBlock {
                distinct,
                scope,
                file,
                line,
                column,
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DILexicalBlock(").unwrap();
                write!(writer, "line: {}, ", line).unwrap();
                if let Some(scope) = scope {
                    write!(writer, "scope: {}, ", scope).unwrap();
                }
                if let Some(file) = file {
                    write!(writer, "file: {}, ", file).unwrap();
                }
                write!(writer, "column: {}", column).unwrap();
                writeln!(writer, ")").unwrap();
            }
            Metadata::DebugLocation {
                line,
                column,
                scope,
                ..
            } => {
                write!(writer, "!DILocation(").unwrap();
                write!(writer, "line: {}, ", line).unwrap();
                write!(writer, "column: {}, ", column).unwrap();
                write!(writer, "scope: {}", scope).unwrap();
                writeln!(writer, ")").unwrap();
            }
            Metadata::Subrange {
                distinct,
                count,
                lower_bound,
                upper_bound,
                stride,
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }

                write!(writer, "!DISubrange(").unwrap();
                write!(writer, "count: {}", count).unwrap();
                if let Some(_) = lower_bound {
                    todo!();
                }
                if let Some(_) = upper_bound {
                    todo!();
                }
                if let Some(_) = stride {
                    todo!();
                }
                writeln!(writer, ")").unwrap();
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
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }

                write!(writer, "!DICompositeType(").unwrap();
                if let Some(name) = name {
                    write!(writer, "name: {}, ", name).unwrap();
                }
                if let Some(file) = file {
                    write!(writer, "file: {}, ", file).unwrap();
                }
                if *line != 0 {
                    write!(writer, "line: {}, ", line).unwrap();
                }
                if let Some(scope) = scope {
                    write!(writer, "scope: {}, ", scope).unwrap();
                }
                if let Some(base_ty) = base_ty {
                    write!(writer, "baseType: {}, ", base_ty).unwrap();
                }
                if *size != 0 {
                    write!(writer, "size: {}, ", size).unwrap();
                }
                if *alignment != 0 {
                    write!(writer, "alignment: {}, ", alignment).unwrap();
                }
                if *offset != 0 {
                    write!(writer, "offset: {}, ", offset).unwrap();
                }
                if *flags != Flag::Zero as usize {
                    write!(writer, ", flags: {}", Flag::Zero).unwrap();
                    let mut i = 1;
                    while i <= 1 << 32 {
                        if flags & i != 0 {
                            if let Ok(flag) = Flag::try_from(i) {
                                write!(writer, " | {}", flag).unwrap();
                            }
                        }
                        i <<= 1;
                    }
                }
                if let Some(elements) = elements {
                    write!(writer, "elements: {}, ", elements).unwrap();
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
                if let Some(identifier) = identifier {
                    write!(writer, "identifier: {}, ", identifier).unwrap();
                }
                if let Some(annotations) = annotations {
                    log::warn!("Ignore annotations \"{}\"", annotations);
                }
                write!(writer, "tag: {}", tag).unwrap();
                writeln!(writer, ")").unwrap();
            }
            Metadata::Location {
                line,
                column,
                scope,
                inlined_at,
                ..
            } => {
                write!(writer, "!DILocation(").unwrap();

                if *line != 0 {
                    write!(writer, "line: {}, ", line).unwrap();
                }

                if *column != 0 {
                    write!(writer, "column: {}, ", column).unwrap();
                }

                write!(writer, "scope: {}", scope).unwrap();

                if let Some(_) = inlined_at {
                    todo!();
                }

                writeln!(writer, ")").unwrap();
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
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DIGlobalVariable (").unwrap();
                write!(writer, "type: {}, ", ty).unwrap();
                if let Some(name) = name {
                    write!(writer, "name: {}, ", name).unwrap();
                }
                if let Some(scope) = scope {
                    write!(writer, "scope: {}, ", scope).unwrap();
                }
                if let Some(linkage_name) = linkage_name {
                    write!(writer, "linkageName: {}, ", linkage_name).unwrap();
                }
                if let Some(file) = file {
                    write!(writer, "file: {}, ", file).unwrap();
                }
                if *line != 0 {
                    write!(writer, "line: {}, ", line).unwrap();
                }
                if let Some(template_parameters) = template_parameters {
                    write!(writer, ",templateParams: {}", template_parameters).unwrap();
                }
                if let Some(declaration) = declaration {
                    write!(writer, "declaration: {}, ", declaration).unwrap();
                }
                if *alignment != 0 {
                    write!(writer, "align: {}, ", alignment).unwrap();
                }
                if let Some(annotations) = annotations {
                    log::warn!("Ignore annotations \"{}\"", annotations);
                }
                write!(writer, "isLocal: {},", local).unwrap();
                write!(writer, "isDefinition: {}", definition).unwrap();
                writeln!(writer, ")").unwrap();
            }
            Metadata::GlobalVarExpr {
                distinct,
                variable,
                expression,
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                writeln!(
                    writer,
                    "!DIGlobalVariableExpression(var: {}, expr: {})",
                    variable, expression
                )
                .unwrap();
            }
            Metadata::Enumerator {
                distinct,
                value,
                unsigned,
                name,
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DIEnumerator(").unwrap();
                write!(writer, "value: {}", value).unwrap();
                if let Some(name) = name {
                    write!(writer, ", name: {}", name).unwrap();
                }
                write!(writer, ", isUnsigned: {}", unsigned).unwrap();
                writeln!(writer, ")").unwrap();
            }
            Metadata::Label {
                distinct,
                scope,
                name,
                file,
                line,
                ..
            } => {
                if *distinct {
                    write!(writer, "distinct ").unwrap();
                }
                write!(writer, "!DILabel(").unwrap();
                write!(writer, "name: {}", name).unwrap();
                write!(writer, ", file: {}", file).unwrap();
                if *line != 0 {
                    write!(writer, ", line: {}", line).unwrap();
                }
                write!(writer, ", scope: {}", scope).unwrap();
                writeln!(writer, ")").unwrap();
            }
        };
    }
}

impl Display for Metadata {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Metadata::ID(id) => write!(f, "{}", id),
            Metadata::String { string } => write!(f, "\"{}\"", string),
            Metadata::Value { value } => write!(f, "{} {}", value.typed(), value),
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
                ..
            } => {
                write!(f, "distinct !DICompileUnit(")?;
                write!(f, "language: {}, ", language)?;
                write!(f, "file: {}, ", file)?;
                if let Some(producer) = producer {
                    write!(f, "producer: {}, ", producer)?;
                }
                write!(f, "isOptimized: {}, ", optimized)?;
                if let Some(flags) = flags {
                    write!(f, "flags: {}, ", flags)?;
                }
                if let Some(split_debug_filename) = split_debug_filename {
                    write!(f, "splitDebugFilename: {}, ", split_debug_filename)?;
                }
                write!(f, "emissionKind: {}, ", emission_kind)?;
                if let Some(enum_types) = enum_types {
                    write!(f, "enums: {}, ", enum_types)?;
                }
                if let Some(retained_types) = retained_types {
                    write!(f, "retainedTypes: {}, ", retained_types)?;
                }
                if let Some(list_subprograms) = list_subprograms {
                    write!(f, "listSubprograms: {}, ", list_subprograms)?;
                }
                if let Some(global_variables) = global_variables {
                    write!(f, "globals: {}, ", global_variables)?;
                }
                if let Some(imported_entries) = imported_entries {
                    write!(f, "importedEntries: {}, ", imported_entries)?;
                }
                write!(f, "runtimeVersion: {}", runtime_version)?;
                write!(f, ")")
            }
            Metadata::File {
                distinct,
                file,
                directory,
                checksum_kind,
                checksum,
                source,
                ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIFile(",)?;
                write!(f, "filename: {}, ", file)?;
                if let Some(checksum_kind) = checksum_kind {
                    write!(f, "checksumkind: {}, ", checksum_kind)?;
                };
                if let Some(checksum) = checksum {
                    write!(f, "checksum: {}, ", checksum)?;
                };
                if let Some(source) = source {
                    write!(f, "source: {}, ", source)?;
                };
                match directory {
                    Some(directory) => write!(f, "directory: {}", directory)?,
                    None => write!(f, "directory: \"\"")?,
                };
                write!(f, ")")
            }
            Metadata::Node {
                distinct, values, ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }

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
            Metadata::Name { name } => write!(f, "{}", name),
            Metadata::NamedNode { values, .. } => {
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
                scope,
                name,
                linkage_name,
                file,
                line,
                ty,
                ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DISubprogram(name: {}, ", name)?;
                write!(f, "scope: {}, ", scope)?;
                if let Some(linkage_name) = linkage_name {
                    write!(f, "linkageName: {}, ", linkage_name)?;
                }
                if let Some(file) = file {
                    write!(f, "file: {}, ", file).unwrap();
                }
                write!(f, "line: {}, ", line)?;
                write!(f, "type: {}", ty)?;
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
                ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIBasicType(")?;
                write!(f, "name: {}, ", name)?;
                match tag {
                    codes::dwarf_code::Tag::Null => { /* Nothing to do here */ }
                    _ => write!(f, "tag: {}, ", tag)?,
                };
                write!(f, "size: {}, ", size)?;
                if *alignment != 0 {
                    write!(f, "alignment: {}, ", alignment)?;
                }
                if let Some(debug_info_flag) = debug_info_flag {
                    match debug_info_flag {
                        codes::debug_info_code::Flag::Zero => { /* Nothing to do here */ }
                        _ => {
                            write!(f, "debugInfoFlag: {}, ", debug_info_flag)?;
                        }
                    }
                }
                write!(f, "encoding: {}", encoding)?;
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
                ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIDerivedType(")?;
                if let Some(base_ty) = base_ty {
                    write!(f, "baseType: {}, ", base_ty)?;
                } else {
                    write!(f, "baseType: null, ")?;
                }
                if let Some(name) = name {
                    write!(f, "name: {}, ", name)?;
                }
                if let Some(file) = file {
                    write!(f, "file: {}, ", file)?;
                }
                if *line != 0 {
                    write!(f, "line: {}, ", line)?;
                }
                if let Some(scope) = scope {
                    write!(f, "scope: {}, ", scope)?;
                }
                if *size != 0 {
                    write!(f, "size: {}, ", size)?;
                }
                if *alignment != 0 {
                    write!(f, "alignment: {}, ", alignment)?;
                }
                if *offset != 0 {
                    write!(f, "offset: {}, ", offset)?;
                }
                match debug_info_flag {
                    Some(debug_info_flag) if *debug_info_flag != Flag::Zero => {
                        write!(f, "debugInfoFlag: {}, ", debug_info_flag).unwrap()
                    }
                    _ => { /* Nothing to do here! */ }
                }
                if let Some(extra_data) = extra_data {
                    write!(f, "extra_data: {}, ", extra_data)?;
                }
                if let Some(address_space) = address_space {
                    write!(f, "address_space: {}, ", address_space)?;
                }
                if let Some(annotations) = annotations {
                    log::warn!("Ignore annotations \"{}\"", annotations);
                }
                write!(f, "tag: {}", tag)?;
                write!(f, ")")
            }
            Metadata::SubroutineType {
                distinct,
                debug_info_flag,
                ty,
                cc,
                ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DISubroutineType(")?;
                write!(f, "{}", ty)?;
                match debug_info_flag {
                    Some(debug_info_flag) if *debug_info_flag != Flag::Zero => {
                        write!(f, "debugInfoFlag: {}, ", debug_info_flag).unwrap()
                    }
                    _ => { /* Nothing to do here! */ }
                }
                match cc {
                    Some(cc) if *cc != 0 => write!(f, "callingconvention: {}, ", cc).unwrap(),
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
                ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DILocalVariable(")?;
                write!(f, "name: {}, ", name)?;
                write!(f, "argNr: {}, ", arg_nr)?;
                write!(f, "type: {}, ", ty)?;
                if let Some(scope) = scope {
                    write!(f, "scope: {}, ", scope)?;
                }
                if let Some(file) = file {
                    write!(f, "file: {}, ", file)?;
                }
                if *debug_info_flag != Flag::Zero {
                    write!(f, "debugInfoFlag: {}, ", debug_info_flag)?;
                }
                if *alignment != 0 {
                    write!(f, "alignment: {}, ", alignment)?;
                }
                if let Some(annotations) = annotations {
                    log::warn!("Ignore annotations \"{}\"", annotations);
                }
                write!(f, "line: {}", line)?;
                write!(f, ")")
            }
            Metadata::Expression { distinct } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DIExpression()")
            }
            Metadata::LexicalBlock {
                distinct,
                scope,
                file,
                line,
                column,
                ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }
                write!(f, "!DILexicalBlock(")?;
                write!(f, "line: {}, ", line)?;
                if let Some(scope) = scope {
                    write!(f, "scope: {},", scope)?;
                }
                if let Some(file) = file {
                    write!(f, "file: {}, ", file)?;
                }
                write!(f, "column: {}", column)?;
                write!(f, ")")
            }
            Metadata::DebugLocation {
                line,
                column,
                scope,
                ..
            } => {
                write!(f, "!DILocation(")?;
                write!(f, "line: {}, ", line)?;
                write!(f, "column: {}, ", column)?;
                write!(f, "scope: {}", scope)?;
                write!(f, ")")
            }
            Metadata::Subrange {
                distinct,
                count,
                lower_bound,
                upper_bound,
                stride,
                ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }

                write!(f, "!DISubrange(")?;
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
                ..
            } => {
                if *distinct {
                    write!(f, "distinct ")?;
                }

                write!(f, "!DICompositeType(")?;
                if let Some(name) = name {
                    write!(f, "name: {}, ", name)?;
                }
                if let Some(file) = file {
                    write!(f, "file: {}, ", file)?;
                }
                if *line != 0 {
                    write!(f, "line: {}, ", line)?;
                }
                if let Some(scope) = scope {
                    write!(f, "scope: {}, ", scope)?;
                }
                if let Some(base_ty) = base_ty {
                    write!(f, "baseType: {}, ", base_ty)?;
                }
                if *size != 0 {
                    write!(f, "size: {}, ", size)?;
                }
                if *alignment != 0 {
                    write!(f, "alignment: {}, ", alignment)?;
                }
                if *offset != 0 {
                    write!(f, "offset: {}, ", offset)?;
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
                    write!(f, "elements: {}, ", elements)?;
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
                if let Some(identifier) = identifier {
                    write!(f, "identifier: {}, ", identifier)?;
                }
                if let Some(annotations) = annotations {
                    log::warn!("Ignore annotations \"{}\"", annotations);
                }
                write!(f, "tag: {}", tag).unwrap();
                write!(f, ")")
            }
            Metadata::Location {
                line,
                column,
                scope,
                inlined_at,
                ..
            } => {
                write!(f, "!DILocation(")?;
                if *line != 0 {
                    write!(f, "line: {}, ", line)?;
                }
                if *column != 0 {
                    write!(f, "column: {}, ", column)?;
                }
                write!(f, "scope: {}", scope)?;
                if let Some(inlined_at) = inlined_at {
                    write!(f, "inlinedAt: {}, ", inlined_at)?;
                }
                write!(f, ")")
            }
            Metadata::GlobalVar {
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
                ..
            } => {
                write!(f, "!DIGlobalVariable (")?;
                write!(f, "type: {}, ", ty)?;
                if let Some(name) = name {
                    write!(f, "name: {},", name)?;
                }
                if let Some(scope) = scope {
                    write!(f, "scope: {}, ", scope)?;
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
                    log::warn!("Ignore annotations \"{}\"", annotations);
                }
                write!(f, "isLocal: {}, ", local)?;
                write!(f, "isDefinition: {}", definition)?;
                write!(f, ")")
            }
            Metadata::GlobalVarExpr {
                variable,
                expression,
                ..
            } => {
                write!(
                    f,
                    "!DIGlobalVariableExpression(var: {}, expr: {})",
                    variable, expression
                )
            }
            Metadata::Enumerator {
                distinct,
                value,
                unsigned,
                name,
                ..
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
                ..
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

/// Mutable (shared) metadata reference.
pub type MetadataRef = reference::Reference<Metadata>;

/// Trait to receive debugging information.
pub trait DebugInformation {
    /// Receive debug information.
    fn get_debug_info(&self) -> Option<MetadataRef>;

    /// Set debug information.
    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>);
}
