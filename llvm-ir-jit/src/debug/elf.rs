//! Executable and Linking Format (ELF) support.

use core::{ffi::c_void, mem, ptr::NonNull};

use alloc::vec;
use alloc::vec::Vec;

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
const ELF64_E_TYPE: u16 = 0x03; // ET_DYN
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
const ELF64_SHF_DATA: u64 = 0x03; // SHF_WRITE | SHF_ALLOC
const ELF64_SHF_TEXT: u64 = 0x06; // SHF_EXECINSTR | SHF_ALLOC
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
const ELF64_STT_OBJECT: u8 = 0x01; // Symbol is a data object
const ELF64_STT_FUNC: u8 = 0x02; // Symbol is a code object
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

/// Rust Abstraction of ELF
#[derive(Debug)]
pub struct ELF {
    /// Manditory ELF Header
    header: ELF64Header,
    /// ELF Section Header Table, typically:
    /// 0. NULL
    /// 1. .symtab
    /// 2. .strtab
    /// 3. .data/.text
    section_header_table: Vec<ELF64SectionHeader>,
    /// ELF Symbol Table, typically:
    /// 0. NULLL
    /// 1. Symbol
    symbol_table: Vec<ELF64Sym>,
    /// ELF String Table, typically:
    /// 0. [0..1]: ['\0']
    /// 1. [1..8]: ['.', 's', 'y', 'm', 't', 'a', 'b']
    /// 2. [8..9]: ['\0']
    /// 3. [9..16]: ['.', 's', 't', 'r', 't', 'a', 'b']
    /// 4. [16..17]: ['\0']
    /// 5. [17..22]: ['.', 'd', 'a', 't', 'a']
    /// 4. [23..24]: ['\0']
    string_table: Vec<u8>,
    prog_bits: Vec<u8>,
}

impl ELF {
    /// Create [`ELF`] from global symbol description.
    pub fn from_global_symbol(
        identifier: &str,
        is_global: bool,
        addr: NonNull<c_void>,
        size: usize,
        payload: bool
    ) -> Self {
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
            e_shstrndx: 2,
        };

        // Create section header table
        let section_header_table = vec![
            ELF64_SHT_NULL.clone(),
            ELF64SectionHeader {
                sh_name: 1,
                sh_type: ELF64_SHT_SYMTAB,
                sh_flags: 0,
                sh_addr: 0,
                sh_offset: 0, // XXX: Will be added during serialization
                sh_size: 0,   // XXX: Will be added during serialization
                sh_link: 2,
                sh_info: 2,
                sh_addralign: 0,
                sh_entsize: mem::size_of::<ELF64Sym>() as _,
            },
            ELF64SectionHeader {
                sh_name: 9,
                sh_type: ELF64_SHT_STRTAB,
                sh_flags: 0,
                sh_addr: 0,
                sh_offset: 0, // XXX: Will be added during serialization
                sh_size: 0,   // XXX: Will be added during serialization
                sh_link: 0,
                sh_info: 0,
                sh_addralign: 0,
                sh_entsize: 0,
            },
            ELF64SectionHeader {
                sh_name: 17,
                sh_type: ELF64_SHT_PROGBITS,
                sh_flags: ELF64_SHF_DATA,
                sh_addr: addr.as_ptr() as _,
                sh_offset: 0, // XXX: We do not actually include the data
                sh_size: size as _,
                sh_link: 0,
                sh_info: 0,
                sh_addralign: 0,
                sh_entsize: 0,
            },
        ];

        // Create symbol table
        let symbol_table = vec![
            ELF64_SYM_NULL.clone(),
            ELF64Sym {
                st_name: 23,
                st_info: if is_global {
                    ELF64_STI_GLOBAL_OBJECT
                } else {
                    ELF64_STI_LOCAL_OBJECT
                },
                st_other: 0,
                st_shndx: 3,
                st_value: addr.as_ptr() as _,
                st_size: size as _,
            },
        ];

        // Create string table
        let mut string_table = Vec::new();
        string_table.push('\0' as u8);
        string_table.extend(c".symtab".to_bytes());
        string_table.push('\0' as u8);
        string_table.extend(c".strtab".to_bytes());
        string_table.push('\0' as u8);
        string_table.extend(c".data".to_bytes());
        string_table.push('\0' as u8);
        string_table.extend(identifier.as_bytes());
        string_table.push('\0' as u8);

        // Create payload
        let mut prog_bits = Vec::new();
        if payload {
            let slice = unsafe { core::slice::from_raw_parts(addr.as_ptr().cast(), size) };
            prog_bits.extend_from_slice(slice);
        }

        // Create final ELF
        ELF {
            header,
            section_header_table,
            symbol_table,
            string_table,
            prog_bits,
        }
    }

    /// Create [`ELF`] from function description.
    pub fn from_function(
        identifier: &str,
        is_global: bool,
        addr: NonNull<c_void>,
        size: usize,
        payload: bool
    ) -> Self {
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
            e_shstrndx: 2,
        };

        // Create section header table
        let section_header_table = vec![
            ELF64_SHT_NULL.clone(),
            ELF64SectionHeader {
                sh_name: 1,
                sh_type: ELF64_SHT_SYMTAB,
                sh_flags: 0,
                sh_addr: 0,
                sh_offset: 0, // XXX: Will be added during serialization
                sh_size: 0,   // XXX: Will be added during serialization
                sh_link: 2,
                sh_info: 2,
                sh_addralign: 0,
                sh_entsize: mem::size_of::<ELF64Sym>() as _,
            },
            ELF64SectionHeader {
                sh_name: 9,
                sh_type: ELF64_SHT_STRTAB,
                sh_flags: 0,
                sh_addr: 0,
                sh_offset: 0, // XXX: Will be added during serialization
                sh_size: 0,   // XXX: Will be added during serialization
                sh_link: 0,
                sh_info: 0,
                sh_addralign: 0,
                sh_entsize: 0,
            },
            ELF64SectionHeader {
                sh_name: 17,
                sh_type: ELF64_SHT_PROGBITS,
                sh_flags: ELF64_SHF_TEXT,
                sh_addr: addr.as_ptr() as _,
                sh_offset: 0, // XXX: We do not actually include the data
                sh_size: size as _,
                sh_link: 0,
                sh_info: 0,
                sh_addralign: 0,
                sh_entsize: 0,
            },
        ];

        // Create symbol table
        let symbol_table = vec![
            ELF64_SYM_NULL.clone(),
            ELF64Sym {
                st_name: 23,
                st_info: if is_global {
                    ELF64_STI_GLOBAL_FUNC
                } else {
                    ELF64_STI_LOCAL_FUNC
                },
                st_other: 0,
                st_shndx: 3,
                st_value: addr.as_ptr() as _,
                st_size: size as _,
            },
        ];

        // Create string table
        let mut string_table = Vec::new();
        string_table.push('\0' as u8);
        string_table.extend(c".symtab".to_bytes());
        string_table.push('\0' as u8);
        string_table.extend(c".strtab".to_bytes());
        string_table.push('\0' as u8);
        string_table.extend(c".text".to_bytes());
        string_table.push('\0' as u8);
        string_table.extend(identifier.as_bytes());
        string_table.push('\0' as u8);

        // Create payload
        let mut prog_bits = Vec::new();
        if payload {
            let slice = unsafe { core::slice::from_raw_parts(addr.as_ptr().cast(), size) };
            prog_bits.extend_from_slice(slice);
        }

        // Create final ELF
        ELF {
            header,
            section_header_table,
            symbol_table,
            string_table,
            prog_bits,
        }
    }

    /// Serialize [`ELF`]
    pub fn serialize(&mut self) -> Buffer {
        // Fix header
        self.header.e_shnum = self.section_header_table.len() as _;

        // Fix offsets/sizes
        let offset_section_header_table = size_of::<ELF64Header>();
        let size_section_header_table =
            self.section_header_table.len() * size_of::<ELF64SectionHeader>();
        let offset_symtab = offset_section_header_table + size_section_header_table;
        let size_symtab = self.symbol_table.len() * size_of::<ELF64Sym>();
        let offset_strtab = offset_symtab + size_symtab;
        let size_strtab = self.string_table.len();
        let offset_prog_bits = offset_strtab + size_strtab;
        let size_prog_bits = self.prog_bits.len();
        for section_header in self.section_header_table.iter_mut() {
            match section_header.sh_type {
                0 => { /* Nothing to do here! */ }
                ELF64_SHT_SYMTAB => {
                    section_header.sh_offset = offset_symtab as _;
                    section_header.sh_size = size_symtab as _;
                }
                ELF64_SHT_STRTAB => {
                    section_header.sh_offset = offset_strtab as _;
                    section_header.sh_size = size_strtab as _;
                }
                ELF64_SHT_PROGBITS => {
                    section_header.sh_offset = offset_prog_bits as _;
                    section_header.sh_size = size_prog_bits as _;
                }
                _ => panic!(),
            }
        }

        // Allocate buffer
        let size = size_of::<ELF64Header>()
            + self.section_header_table.len() * size_of::<ELF64SectionHeader>()
            + self.symbol_table.len() * size_of::<ELF64Sym>()
            + self.string_table.len()
            + self.prog_bits.len();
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
        buffer.write_bytes(&self.prog_bits[..]);

        buffer
    }
}
