//! Executable and Linking Format (ELF) support.

use core::cmp::Ordering;
use core::fmt::Display;
use core::{ffi::c_void, mem};

use alloc::collections::btree_map::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use crate::compiler::symbol::Symbol;
use crate::utils::buffer::Buffer;

/// 64-bit ELF Header
#[repr(C)]
#[derive(Debug, Clone)]
pub struct ELF64Header {
    /* Magic number and other info */
    e_ident: [u8; 16],
    /// Object file type.
    e_type: u16,
    /// Architecture.
    e_machine: u16,
    /// Object file version.
    e_version: u32,
    /// Entry point virtual address.
    e_entry: u64,
    /// Program header table file offset.
    e_phoff: u64,
    /// Section header table file offset.
    e_shoff: u64,
    /// Processor-specific flags.
    e_flags: u32,
    /// ELF header size in bytes.
    e_ehsize: u16,
    /// Program header table entry size.
    e_phentsize: u16,
    /// Program header table entry count.
    e_phnum: u16,
    /// Section header table entry size.
    e_shentsize: u16,
    /// Section header table entry count.
    e_shnum: u16,
    /// Section header string table index.
    e_shstrndx: u16,
}
const ELF64_E_IDENT: [u8; 16] = [
    0x7f,      // EI_MAG0 (ELFMAG0)
    'E' as u8, // EI_MAG1 (ELFMAG1)
    'L' as u8, // EI_MAG2 (ELFMAG2)
    'F' as u8, // EI_MAG3 (ELFMAG3)
    0x02,      // EI_CLASS (ELFCLASS64: 64-bit objects)
    0x01,      // EI_DATA (ELFDATA2LSB: 2's complement, little endian)
    0x01,      // EI_VERSION (EV_CURRENT)
    0x00,      // EI_OSABI (ELFOSABI_SYSV)
    0x00,      // EI_ABIVERSION
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // EI_PAD
];
const ELF64_E_TYPE: u16 = 0x01; // ET_REL
const ELF64_E_MACHINE: u16 = 0x3e; // EM_X86_64
const ELF64_E_VERION: u32 = 0x01; // EV_CURRENT

/// 64-bit ELF Section Header
#[repr(C)]
#[derive(Debug, Clone)]
pub struct ELF64SectionHeader {
    /// Section name (string tbl index).
    sh_name: u32,
    /// Section type.
    sh_type: u32,
    /// Section flags.
    sh_flags: u64,
    /// Section virtual addr at execution.
    sh_addr: u64,
    /// Section file offset.
    sh_offset: u64,
    /// Section size in bytes.
    sh_size: u64,
    /// Link to another section.
    sh_link: u32,
    /// Additional section information.
    sh_info: u32,
    /// Section alignment.
    sh_addralign: u64,
    /// Entry size if section holds table.
    sh_entsize: u64,
}
const ELF64_SHT_PROGBITS: u32 = 0x01;
const ELF64_SHT_NOBITS: u32 = 0x08;
const ELF64_SHT_RELA: u32 = 0x04;
const ELF64_SHF_RODATA: u64 = 0x02; // SHF_ALLOC
const ELF64_SHF_DATA: u64 = 0x03; // SHF_WRITE | SHF_ALLOC
const ELF64_SHF_TEXT: u64 = 0x06; // SHF_EXECINSTR | SHF_ALLOC
const ELF64_SHF_RELA: u64 = 0x40; // SHF_INFO_LINK
const ELF64_SHT_SYMTAB: u32 = 0x02;
const ELF64_SHT_STRTAB: u32 = 0x03;
const ELF64_SHT_NULL: ELF64SectionHeader = ELF64SectionHeader {
    sh_name: 0,
    sh_type: 0,
    sh_flags: 0,
    sh_addr: 0,
    sh_offset: 0,
    sh_size: 0,
    sh_link: 0,
    sh_info: 0,
    sh_addralign: 0,
    sh_entsize: 0,
};

/// 64-bit ELF Symbol
#[repr(C)]
#[derive(Debug, Clone)]
pub struct ELF64Sym {
    /// Symbol name (string tbl index).
    st_name: u32,
    /// Symbol type and binding
    st_info: u8,
    /// Symbol visibility
    st_other: u8,
    /// Section index.
    st_shndx: u16,
    /// Symbol value.
    st_value: u64,
    /// Symbol size.
    st_size: u64,
}
const ELF64_STB_LOCAL: u8 = 0x00; // Local symbol
const ELF64_STB_GLOBAL: u8 = 0x01; // Global symbol
                                   //
const ELF64_STT_OBJECT: u8 = 0x01; // Symbol is a data object
const ELF64_STT_FUNC: u8 = 0x02; // Symbol is a code object
                                 //
const ELF64_STI_LOCAL_OBJECT: u8 = (ELF64_STB_LOCAL << 4) | ELF64_STT_OBJECT;
const ELF64_STI_GLOBAL_OBJECT: u8 = (ELF64_STB_GLOBAL << 4) | ELF64_STT_OBJECT;

const ELF64_STI_LOCAL_FUNC: u8 = (ELF64_STB_LOCAL << 4) | ELF64_STT_FUNC;
const ELF64_STI_GLOBAL_FUNC: u8 = (ELF64_STB_GLOBAL << 4) | ELF64_STT_FUNC;

const ELF64_SYM_NULL: ELF64Sym = ELF64Sym {
    st_name: 0,
    st_info: 0,
    st_other: 0,
    st_shndx: 0,
    st_value: 0,
    st_size: 0,
};

/// 64-bit ELF Relocation (with adend)
#[repr(C)]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ELF64Rela {
    /// Offset.
    pub r_offset: u64,
    /// Relocation type and symbol index.
    pub r_info: u64,
    /// Addend
    pub r_addend: i64,
}

impl ELF64Rela {
    /// 64-bit absolute relocation.
    pub const R_X86_64_64: u64 = 0x1;

    /// 32-bit pc-relative relocation.
    pub const R_X86_64_PC32: u64 = 0x2;

    /// 32-bit PLT relocation.
    pub const R_X86_64_PLT32: u64 = 0x4;

    const IDX_SHIFT: u64 = 32;
}

/// Rust Abstraction of a section.
#[derive(Debug, PartialEq, Eq)]
pub enum Section {
    /// `.text` section
    TEXT,
    /// `.data` section
    DATA,
    /// `.bss` section
    BSS,
    /// `.rodata` section
    RODATA,
}

impl Display for Section {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Section::TEXT => write!(f, ".text"),
            Section::DATA => write!(f, ".data"),
            Section::BSS => write!(f, ".bss"),
            Section::RODATA => write!(f, ".rodata"),
        }
    }
}

/// Rust Abstraction of ELF
#[derive(Debug)]
pub struct ELF {
    /// Manditory ELF Header
    header: ELF64Header,
    section_header_table: Vec<ELF64SectionHeader>,
    symbol_table: Vec<ELF64Sym>,
    string_table: Vec<u8>,
    text: Vec<u8>,
    data: Vec<u8>,
    bss: Vec<u8>,
    rodata: Vec<u8>,
    rela_text: Vec<ELF64Rela>,
    rela_data: Vec<ELF64Rela>,
    rela_bss: Vec<ELF64Rela>,
    rela_rodata: Vec<ELF64Rela>,
}
const ELF_SECTION_HEADER_TABLE_SYMTAB_IDX: u32 = 1;
const ELF_SECTION_HEADER_TABLE_STRTAB_IDX: u32 = 2;
const ELF_SECTION_HEADER_TABLE_TEXT_IDX: u32 = 3;
const ELF_SECTION_HEADER_TABLE_DATA_IDX: u32 = 4;
const ELF_SECTION_HEADER_TABLE_BSS_IDX: u32 = 5;
const ELF_SECTION_HEADER_TABLE_RODATA_IDX: u32 = 6;

impl ELF {
    /// Create a new, empty [`ELF`].
    pub fn new() -> Self {
        // Create ELF header
        let header = ELF64Header {
            e_ident: ELF64_E_IDENT,
            e_type: ELF64_E_TYPE,
            e_machine: ELF64_E_MACHINE,
            e_version: ELF64_E_VERION,
            e_entry: 0,                                  // No entry point
            e_phoff: 0,                                  // No program header
            e_shoff: mem::size_of::<ELF64Header>() as _, // Always right behind header!
            e_flags: 0,
            e_ehsize: mem::size_of::<ELF64Header>() as _,
            e_phentsize: 0,
            e_phnum: 0,
            e_shentsize: mem::size_of::<ELF64SectionHeader>() as _,
            e_shnum: 0, // XXX: Will be added during serialization
            e_shstrndx: ELF_SECTION_HEADER_TABLE_STRTAB_IDX as _,
        };

        // Create minimal Section Header Table
        let mut section_header_table = vec![ELF64_SHT_NULL.clone()];

        // Create minimal Symbol Table
        let symbol_table = vec![ELF64_SYM_NULL.clone()];

        // Create minimal String Table
        let mut string_table = Vec::new();
        string_table.push('\0' as u8);

        // Add Symbol Table entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_SYMTAB,
            sh_flags: 0,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialization
            sh_size: 0,   // XXX: Will be added during serialization
            sh_link: ELF_SECTION_HEADER_TABLE_STRTAB_IDX,
            sh_info: 1, // XXX: .sh_info for SYMTAB section is supposed to contain "one greater than the symbol table index of the last local symbol (binding STB_LOCAL)."
            sh_addralign: 8,
            sh_entsize: mem::size_of::<ELF64Sym>() as _,
        });
        string_table.extend(c".symtab".to_bytes());
        string_table.push('\0' as u8);

        // Add String Table entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_STRTAB,
            sh_flags: 0,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialization
            sh_size: 0,   // XXX: Will be added during serialization
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 1,
            sh_entsize: 0,
        });
        string_table.extend(c".strtab".to_bytes());
        string_table.push('\0' as u8);

        // Add .text entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_PROGBITS,
            sh_flags: ELF64_SHF_TEXT,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialize()
            sh_size: 0,   // XXX: Will be added during serialize()
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 1,
            sh_entsize: 0,
        });
        string_table.extend(c".text".to_bytes());
        string_table.push('\0' as u8);

        // Add .data entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_PROGBITS,
            sh_flags: ELF64_SHF_DATA,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialize()
            sh_size: 0,   // XXX: Will be added during serialize()
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 1,
            sh_entsize: 0,
        });
        string_table.extend(c".data".to_bytes());
        string_table.push('\0' as u8);

        // Add .bss entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_NOBITS,
            sh_flags: ELF64_SHF_DATA,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialize()
            sh_size: 0,   // XXX: Will be added during serialize()
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 1,
            sh_entsize: 0,
        });
        string_table.extend(c".bss".to_bytes());
        string_table.push('\0' as u8);

        // Add .rodata entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_PROGBITS,
            sh_flags: ELF64_SHF_RODATA,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialize()
            sh_size: 0,   // XXX: Will be added during serialize()
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 1,
            sh_entsize: 0,
        });
        string_table.extend(c".rodata".to_bytes());
        string_table.push('\0' as u8);

        // Add .rela.text entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_RELA,
            sh_flags: ELF64_SHF_RELA,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialize()
            sh_size: 0,   // XXX: Will be added during serialize()
            sh_link: ELF_SECTION_HEADER_TABLE_SYMTAB_IDX,
            sh_info: ELF_SECTION_HEADER_TABLE_TEXT_IDX,
            sh_addralign: 1,
            sh_entsize: mem::size_of::<ELF64Rela>() as _,
        });
        string_table.extend(c".rela.text".to_bytes());
        string_table.push('\0' as u8);

        // Add .rela.data entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_RELA,
            sh_flags: ELF64_SHF_RELA,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialize()
            sh_size: 0,   // XXX: Will be added during serialize()
            sh_link: ELF_SECTION_HEADER_TABLE_SYMTAB_IDX,
            sh_info: ELF_SECTION_HEADER_TABLE_DATA_IDX,
            sh_addralign: 1,
            sh_entsize: mem::size_of::<ELF64Rela>() as _,
        });
        string_table.extend(c".rela.data".to_bytes());
        string_table.push('\0' as u8);

        // Add .rela.bss entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_RELA,
            sh_flags: ELF64_SHF_RELA,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialize()
            sh_size: 0,   // XXX: Will be added during serialize()
            sh_link: ELF_SECTION_HEADER_TABLE_SYMTAB_IDX,
            sh_info: ELF_SECTION_HEADER_TABLE_BSS_IDX,
            sh_addralign: 1,
            sh_entsize: mem::size_of::<ELF64Rela>() as _,
        });
        string_table.extend(c".rela.bss".to_bytes());
        string_table.push('\0' as u8);

        // Add .rela.rodata entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_RELA,
            sh_flags: ELF64_SHF_RELA,
            sh_addr: 0,
            sh_offset: 0, // XXX: Will be added during serialize()
            sh_size: 0,   // XXX: Will be added during serialize()
            sh_link: ELF_SECTION_HEADER_TABLE_SYMTAB_IDX,
            sh_info: ELF_SECTION_HEADER_TABLE_RODATA_IDX,
            sh_addralign: 1,
            sh_entsize: mem::size_of::<ELF64Rela>() as _,
        });
        string_table.extend(c".rela.rodata".to_bytes());
        string_table.push('\0' as u8);

        ELF {
            header,
            section_header_table,
            symbol_table,
            string_table,
            text: Vec::new(),
            data: Vec::new(),
            bss: Vec::new(),
            rodata: Vec::new(),
            rela_text: Vec::new(),
            rela_data: Vec::new(),
            rela_bss: Vec::new(),
            rela_rodata: Vec::new(),
        }
    }

    fn get_symbol_idx_by_name(&self, identifier: &str) -> Option<usize> {
        let name = identifier.as_bytes();
        let name_len = name.len();
        for (i, symbol) in self.symbol_table.iter().enumerate() {
            let name_idx = symbol.st_name as usize;
            if let Some(symbol_name) = self.string_table.get(name_idx..name_idx + name_len) {
                if name == symbol_name {
                    if matches!(self.string_table.get(name_idx + name_len), Some(byte) if *byte == 0)
                    {
                        return Some(i);
                    }
                }
            }
        }

        None
    }

    /// Add global symbol to [`ELF`].
    pub fn add_global_symbol(
        &mut self,
        identifier: &str,
        is_global: bool,
        section: Section,
        addr: *const c_void,
        size: usize,
    ) {
        match self.get_symbol_idx_by_name(identifier) {
            Some(idx) => {
                let old = &self.symbol_table[idx];
                let symbol = ELF64Sym {
                    st_name: old.st_name,
                    st_info: if is_global {
                        ELF64_STI_GLOBAL_OBJECT
                    } else {
                        ELF64_STI_LOCAL_OBJECT
                    },
                    st_other: 0,
                    st_shndx: match section {
                        Section::DATA => ELF_SECTION_HEADER_TABLE_DATA_IDX,
                        Section::BSS => ELF_SECTION_HEADER_TABLE_BSS_IDX,
                        Section::RODATA => ELF_SECTION_HEADER_TABLE_RODATA_IDX,
                        Section::TEXT => panic!("Unable to place global symbol in .text section"),
                    } as _,
                    st_value: addr as _, // XXX: Will be converted to offset during serialization
                    st_size: size as _,
                };

                // Overwrite symbol
                self.symbol_table[idx] = symbol;
            }
            None => {
                let symbol = ELF64Sym {
                    st_name: self.string_table.len() as _,
                    st_info: if is_global {
                        ELF64_STI_GLOBAL_OBJECT
                    } else {
                        ELF64_STI_LOCAL_OBJECT
                    },
                    st_other: 0,
                    st_shndx: match section {
                        Section::DATA => ELF_SECTION_HEADER_TABLE_DATA_IDX,
                        Section::BSS => ELF_SECTION_HEADER_TABLE_BSS_IDX,
                        Section::RODATA => ELF_SECTION_HEADER_TABLE_RODATA_IDX,
                        Section::TEXT => panic!("Unable to place global symbol in .text section"),
                    } as _,
                    st_value: addr as _, // XXX: Will be converted to offset during serialization
                    st_size: size as _,
                };

                // Add entry to Symbol table.
                self.symbol_table.push(symbol);
                self.string_table.extend(identifier.as_bytes());
                self.string_table.push('\0' as u8);
            }
        };
    }

    /// Add function to [`ELF`].
    pub fn add_function(
        &mut self,
        identifier: &str,
        is_global: bool,
        addr: *const c_void,
        size: usize,
    ) {
        match self.get_symbol_idx_by_name(identifier) {
            Some(idx) => {
                let old = &self.symbol_table[idx];
                let symbol = ELF64Sym {
                    st_name: old.st_name,
                    st_info: if is_global {
                        ELF64_STI_GLOBAL_FUNC
                    } else {
                        ELF64_STI_LOCAL_FUNC
                    },
                    st_other: 0,
                    st_shndx: ELF_SECTION_HEADER_TABLE_TEXT_IDX as _,
                    st_value: addr as _, // XXX: Will be converted to offset during serialization
                    st_size: size as _,
                };

                // Overwrite symbol
                self.symbol_table[idx] = symbol;
            }
            None => {
                let symbol = ELF64Sym {
                    st_name: self.string_table.len() as _,
                    st_info: if is_global {
                        ELF64_STI_GLOBAL_FUNC
                    } else {
                        ELF64_STI_LOCAL_FUNC
                    },
                    st_other: 0,
                    st_shndx: ELF_SECTION_HEADER_TABLE_TEXT_IDX as _,
                    st_value: addr as _, // XXX: Will be converted to offset during serialization
                    st_size: size as _,
                };

                // Add entry to Symbol table.
                self.symbol_table.push(symbol);
                self.string_table.extend(identifier.as_bytes());
                self.string_table.push('\0' as u8);
            }
        };
    }

    /// Add `.text` section
    pub fn add_text_section(&mut self, text: &[u8], alignment: usize) {
        self.text.clear();
        self.text.extend_from_slice(text);
        self.section_header_table[ELF_SECTION_HEADER_TABLE_TEXT_IDX as usize].sh_addralign =
            alignment as _;
    }

    /// Add `.rodata` section
    pub fn add_rodata_section(&mut self, rodata: &[u8], alignment: usize) {
        self.rodata.clear();
        self.rodata.extend_from_slice(rodata);
        self.section_header_table[ELF_SECTION_HEADER_TABLE_RODATA_IDX as usize].sh_addralign =
            alignment as _;
    }

    /// Add `.data` section
    pub fn add_data_section(&mut self, data: &[u8], alignment: usize) {
        self.data.clear();
        self.data.extend_from_slice(data);
        self.section_header_table[ELF_SECTION_HEADER_TABLE_DATA_IDX as usize].sh_addralign =
            alignment as _;
    }

    /// Add `.bss` section
    pub fn add_bss_section(&mut self, data: &[u8], alignment: usize) {
        self.bss.clear();
        self.bss.extend_from_slice(data);
        self.section_header_table[ELF_SECTION_HEADER_TABLE_BSS_IDX as usize].sh_addralign =
            alignment as _;
    }

    fn prepare_relocation(&mut self, target: &Symbol, relocation: &mut ELF64Rela) {
        let identifier = target.identifier();
        let idx = match self.get_symbol_idx_by_name(identifier) {
            Some(idx) => idx,
            None => {
                // Create new symbol table entry
                let symbol = match target.is_function() {
                    true => ELF64Sym {
                        st_name: self.string_table.len() as _,
                        st_info: ELF64_STI_GLOBAL_FUNC,
                        st_other: 0,
                        st_shndx: 0,
                        st_value: 0,
                        st_size: 0,
                    },
                    false => ELF64Sym {
                        st_name: self.string_table.len() as _,
                        st_info: ELF64_STI_GLOBAL_OBJECT,
                        st_other: 0,
                        st_shndx: 0,
                        st_value: 0,
                        st_size: 0,
                    },
                };
                self.symbol_table.push(symbol);
                self.string_table.extend_from_slice(identifier.as_bytes());
                self.string_table.push('\0' as u8);

                self.symbol_table.len() - 1
            }
        };

        relocation.r_info |= (idx as u64) << ELF64Rela::IDX_SHIFT;
    }

    /// Add a relocation in `.text` for external `target` symbol.
    pub fn add_text_relocation(&mut self, target: &Symbol, relocation: ELF64Rela) {
        let mut relocation = relocation;
        self.prepare_relocation(target, &mut relocation);
        self.rela_text.push(relocation);
    }

    /// Add a relocation in `.data` for external `target` symbol.
    pub fn add_data_relocation(&mut self, target: &Symbol, relocation: ELF64Rela) {
        let mut relocation = relocation;
        self.prepare_relocation(target, &mut relocation);
        self.rela_data.push(relocation);
    }

    /// Add a relocation in `.bss` for external `target` symbol.
    pub fn add_bss_relocation(&mut self, target: &Symbol, relocation: ELF64Rela) {
        let mut relocation = relocation;
        self.prepare_relocation(target, &mut relocation);
        self.rela_bss.push(relocation);
    }

    /// Add a relocation in `.rodata` for external `target` symbol.
    pub fn add_rodata_relocation(&mut self, target: &Symbol, relocation: ELF64Rela) {
        let mut relocation = relocation;
        self.prepare_relocation(target, &mut relocation);
        self.rela_rodata.push(relocation);
    }

    /// Serialize [`ELF`]
    pub fn serialize(&mut self) -> Buffer {
        // Sort symbol table:
        // 1) Local
        // 2) Undef
        // 3) Global
        let cmp = |symbol_a: &ELF64Sym, symbol_b: &ELF64Sym| -> Ordering {
            // Check for local symbols
            let local_a = symbol_a.st_info != ELF64_STI_GLOBAL_OBJECT
                && symbol_a.st_info != ELF64_STI_GLOBAL_FUNC;
            let local_b = symbol_b.st_info != ELF64_STI_GLOBAL_OBJECT
                && symbol_b.st_info != ELF64_STI_GLOBAL_FUNC;

            match (local_a, local_b) {
                (false, true) => return Ordering::Less,
                (true, false) => return Ordering::Greater,
                (false, false) => { /* Nothing to do here! */ }
                (true, true) => { /* Nothing to do here! */ }
            }

            // Check for undefined symbols
            let undefined_a = symbol_a.st_shndx == 0;
            let undefined_b = symbol_b.st_shndx == 0;

            match (undefined_a, undefined_b) {
                (false, true) => return Ordering::Less,
                (true, false) => return Ordering::Greater,
                (false, false) => { /* Nothing to do here! */ }
                (true, true) => { /* Nothing to do here! */ }
            }

            return Ordering::Equal;
        };
        let num_symbols = self.symbol_table.len();
        let mut symbol_table_idx_mapping: Vec<_> = (0..num_symbols).collect();
        for i in 1..num_symbols {
            for j in 1..num_symbols {
                if i == j {
                    continue;
                }
                let symbol_i = &self.symbol_table[i];
                let symbol_j = &self.symbol_table[j];
                if cmp(symbol_i, symbol_j) == Ordering::Greater {
                    symbol_table_idx_mapping.swap(i, j);
                    self.symbol_table.swap(i, j);
                }
            }
        }
        let mut tmp = BTreeMap::new();
        for (i, j) in symbol_table_idx_mapping.iter().enumerate() {
            tmp.insert(*j as u64, i as u64);
        }
        let symbol_table_idx_mapping = tmp;

        // Fix st_value of ELF64Sym: convert address to offset
        for symbol in self.symbol_table.iter_mut() {
            let address = symbol.st_value;
            let base = self.section_header_table[symbol.st_shndx as usize].sh_addr;
            symbol.st_value = address.saturating_sub(base);
        }

        // Fix r_info of ELF64Rela
        for relocation in self
            .rela_text
            .iter_mut()
            .chain(self.rela_data.iter_mut())
            .chain(self.rela_bss.iter_mut())
            .chain(self.rela_rodata.iter_mut())
        {
            let old_idx = relocation.r_info >> ELF64Rela::IDX_SHIFT;
            let new_idx = *symbol_table_idx_mapping.get(&old_idx).unwrap();

            relocation.r_info = ((new_idx as u64) << ELF64Rela::IDX_SHIFT)
                | (relocation.r_info & ((1 << ELF64Rela::IDX_SHIFT) - 1));
        }

        // Fix header
        self.header.e_shnum = self.section_header_table.len() as _;

        // Fix offsets/sizes
        let mut offset = size_of::<ELF64Header>();
        let size_section_header_table =
            self.section_header_table.len() * size_of::<ELF64SectionHeader>();
        offset += size_section_header_table;

        let offset_symtab = offset;
        let size_symtab = self.symbol_table.len() * size_of::<ELF64Sym>();
        offset += size_symtab;

        let offset_strtab = offset;
        let size_strtab = self.string_table.len();
        offset += size_strtab;

        let offset_text = offset;
        let size_text = self.text.len();
        offset += size_text;

        let offset_data = offset;
        let size_data = self.data.len();
        offset += size_data;

        let offset_bss = offset;
        let size_bss = self.bss.len();
        offset += size_bss;

        let offset_rodata = offset;
        let size_rodata = self.rodata.len();
        offset += size_rodata;

        let offset_rela_text = offset;
        let size_rela_text = self.rela_text.len() * size_of::<ELF64Rela>();
        offset += size_rela_text;

        let offset_rela_data = offset;
        let size_rela_data = self.rela_data.len() * size_of::<ELF64Rela>();
        offset += size_rela_data;

        let offset_rela_bss = offset;
        let size_rela_bss = self.rela_bss.len() * size_of::<ELF64Rela>();
        offset += size_rela_bss;

        let offset_rela_rodata = offset;
        let size_rela_rodata = self.rela_rodata.len() * size_of::<ELF64Rela>();
        offset += size_rela_rodata;

        for section_header in self.section_header_table.iter_mut() {
            match section_header.sh_type {
                0 => { /* Nothing to do here! */ }
                ELF64_SHT_SYMTAB => {
                    let mut sh_info = 1;

                    let mut symbols = self.symbol_table.iter().enumerate().peekable();
                    symbols.next();
                    while let Some((_, curr)) = symbols.next() {
                        if curr.st_info != ELF64_STI_LOCAL_OBJECT
                            && curr.st_info != ELF64_STI_LOCAL_FUNC
                        {
                            break;
                        }
                        if let Some((i, next)) = symbols.peek() {
                            if next.st_info != ELF64_STI_LOCAL_OBJECT
                                && next.st_info != ELF64_STI_LOCAL_FUNC
                            {
                                sh_info = *i;
                                break;
                            }
                        }
                    }

                    section_header.sh_info = sh_info as _;
                    section_header.sh_offset = offset_symtab as _;
                    section_header.sh_size = size_symtab as _;
                }
                ELF64_SHT_STRTAB => {
                    section_header.sh_offset = offset_strtab as _;
                    section_header.sh_size = size_strtab as _;
                }
                ELF64_SHT_PROGBITS if section_header.sh_flags == ELF64_SHF_TEXT => {
                    section_header.sh_offset = offset_text as _;
                    section_header.sh_size = size_text as _;
                }
                ELF64_SHT_PROGBITS if section_header.sh_flags == ELF64_SHF_DATA => {
                    section_header.sh_offset = offset_data as _;
                    section_header.sh_size = size_data as _;
                }
                ELF64_SHT_NOBITS => {
                    section_header.sh_offset = offset_bss as _;
                    section_header.sh_size = size_bss as _;
                }
                ELF64_SHT_PROGBITS if section_header.sh_flags == ELF64_SHF_RODATA => {
                    section_header.sh_offset = offset_rodata as _;
                    section_header.sh_size = size_rodata as _;
                }
                ELF64_SHT_RELA if section_header.sh_info == ELF_SECTION_HEADER_TABLE_TEXT_IDX => {
                    section_header.sh_offset = offset_rela_text as _;
                    section_header.sh_size = size_rela_text as _;
                }
                ELF64_SHT_RELA if section_header.sh_info == ELF_SECTION_HEADER_TABLE_DATA_IDX => {
                    section_header.sh_offset = offset_rela_data as _;
                    section_header.sh_size = size_rela_data as _;
                }
                ELF64_SHT_RELA if section_header.sh_info == ELF_SECTION_HEADER_TABLE_BSS_IDX => {
                    section_header.sh_offset = offset_rela_bss as _;
                    section_header.sh_size = size_rela_bss as _;
                }
                ELF64_SHT_RELA if section_header.sh_info == ELF_SECTION_HEADER_TABLE_RODATA_IDX => {
                    section_header.sh_offset = offset_rela_rodata as _;
                    section_header.sh_size = size_rela_rodata as _;
                }
                _ => panic!(),
            }
        }

        // Allocate buffer
        let size = offset;
        let mut buffer = Buffer::new(size, 16);

        // Copy ELF Section Header
        buffer.write(&self.header);
        for section_header_table_entry in self.section_header_table.iter() {
            buffer.write(section_header_table_entry);
        }
        for symbol_table_entry in self.symbol_table.iter() {
            buffer.write(symbol_table_entry);
        }
        buffer.write_bytes(&self.string_table[..]);
        buffer.write_bytes(&self.text[..]);
        buffer.write_bytes(&self.data[..]);
        buffer.write_bytes(&self.bss[..]);
        buffer.write_bytes(&self.rodata[..]);
        for rela_text in self.rela_text.iter() {
            buffer.write(rela_text);
        }
        for rela_data in self.rela_data.iter() {
            buffer.write(rela_data);
        }
        for rela_bss in self.rela_bss.iter() {
            buffer.write(rela_bss);
        }
        for rela_rodata in self.rela_rodata.iter() {
            buffer.write(rela_rodata);
        }

        buffer
    }
}
