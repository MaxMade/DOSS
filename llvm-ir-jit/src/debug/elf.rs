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
const ELF64_SHF_RODATA: u64 = 0x02; // SHF_ALLOC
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
    section_header_table: Vec<ELF64SectionHeader>,
    symbol_table: Vec<ELF64Sym>,
    string_table: Vec<u8>,
    text: Vec<u8>,
    data: Vec<u8>,
    rodata: Vec<u8>,
}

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
            e_shstrndx: 2,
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
            sh_link: 2,
            sh_info: 2,
            sh_addralign: 0,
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
            sh_addralign: 0,
            sh_entsize: 0,
        });
        string_table.extend(c".strtab".to_bytes());
        string_table.push('\0' as u8);

        // Add .text entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_PROGBITS,
            sh_flags: ELF64_SHF_TEXT,
            sh_addr: 0,   // XXX:
            sh_offset: 0, // XXX: Will be added during serialization
            sh_size: 0,   // XXX: Will be added during serialization
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 0,
            sh_entsize: 0,
        });
        string_table.extend(c".text".to_bytes());
        string_table.push('\0' as u8);

        // Add .data entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_PROGBITS,
            sh_flags: ELF64_SHF_DATA,
            sh_addr: 0,   // XXX:
            sh_offset: 0, // XXX: Will be added during serialization
            sh_size: 0,   // XXX: Will be added during serialization
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 0,
            sh_entsize: 0,
        });
        string_table.extend(c".data".to_bytes());
        string_table.push('\0' as u8);

        // Add .rodata entry to Section Table Header
        section_header_table.push(ELF64SectionHeader {
            sh_name: string_table.len() as _,
            sh_type: ELF64_SHT_PROGBITS,
            sh_flags: ELF64_SHF_RODATA,
            sh_addr: 0,   // XXX:
            sh_offset: 0, // XXX: Will be added during serialization
            sh_size: 0,   // XXX: Will be added during serialization
            sh_link: 0,
            sh_info: 0,
            sh_addralign: 0,
            sh_entsize: 0,
        });
        string_table.extend(c".rodata".to_bytes());
        string_table.push('\0' as u8);

        ELF {
            header,
            section_header_table,
            symbol_table,
            string_table,
            text: Vec::new(),
            data: Vec::new(),
            rodata: Vec::new(),
        }
    }

    /// Add global symbol to [`ELF`].
    pub fn add_global_symbol(
        &mut self,
        identifier: &str,
        is_global: bool,
        is_constant: bool,
        addr: NonNull<c_void>,
        size: usize,
    ) {
        // Add entry to Symbol table.
        let st_shndx = self
            .section_header_table
            .iter()
            .position(|entry| {
                !is_constant
                    && entry.sh_type == ELF64_SHT_PROGBITS
                    && entry.sh_flags == ELF64_SHF_DATA
                    || is_constant
                        && entry.sh_type == ELF64_SHT_PROGBITS
                        && entry.sh_flags == ELF64_SHF_RODATA
            })
            .unwrap() as _;
        self.symbol_table.push(ELF64Sym {
            st_name: self.string_table.len() as _,
            st_info: if is_global {
                ELF64_STI_GLOBAL_OBJECT
            } else {
                ELF64_STI_LOCAL_OBJECT
            },
            st_other: 0,
            st_shndx,
            st_value: addr.as_ptr() as _,
            st_size: size as _,
        });
        self.string_table.extend(identifier.as_bytes());
        self.string_table.push('\0' as u8);
    }

    /// Add function to [`ELF`].
    pub fn add_function(
        &mut self,
        identifier: &str,
        is_global: bool,
        addr: NonNull<c_void>,
        size: usize,
    ) {
        // Add entry to Symbol table.
        let st_shndx = self
            .section_header_table
            .iter()
            .position(|entry| {
                entry.sh_type == ELF64_SHT_PROGBITS && entry.sh_flags == ELF64_SHF_TEXT
            })
            .unwrap() as _;
        self.symbol_table.push(ELF64Sym {
            st_name: self.string_table.len() as _,
            st_info: if is_global {
                ELF64_STI_GLOBAL_FUNC
            } else {
                ELF64_STI_LOCAL_FUNC
            },
            st_other: 0,
            st_shndx,
            st_value: addr.as_ptr() as _,
            st_size: size as _,
        });
        self.string_table.extend(identifier.as_bytes());
        self.string_table.push('\0' as u8);
    }

    /// Add `.text` section
    pub fn add_text_section(&mut self, addr: NonNull<c_void>, size: usize) {
        self.text.clear();
        let slice: &[u8] = unsafe { core::slice::from_raw_parts(addr.as_ptr().cast(), size) };
        self.text.extend_from_slice(slice);

        let text = self
            .section_header_table
            .iter_mut()
            .find(|entry| entry.sh_type == ELF64_SHT_PROGBITS && entry.sh_flags == ELF64_SHF_TEXT)
            .unwrap();
        text.sh_addr = addr.as_ptr() as _;
    }

    /// Add `.rodata` section
    pub fn add_rodata_section(&mut self, addr: NonNull<c_void>, size: usize) {
        self.rodata.clear();
        let slice: &[u8] = unsafe { core::slice::from_raw_parts(addr.as_ptr().cast(), size) };
        self.rodata.extend_from_slice(slice);

        let data = self
            .section_header_table
            .iter_mut()
            .find(|entry| entry.sh_type == ELF64_SHT_PROGBITS && entry.sh_flags == ELF64_SHF_DATA)
            .unwrap();
        data.sh_addr = addr.as_ptr() as _;
    }

    /// Add `.data` section
    pub fn add_data_section(&mut self, addr: NonNull<c_void>, size: usize) {
        self.data.clear();
        let slice: &[u8] = unsafe { core::slice::from_raw_parts(addr.as_ptr().cast(), size) };
        self.data.extend_from_slice(slice);

        let rodata = self
            .section_header_table
            .iter_mut()
            .find(|entry| entry.sh_type == ELF64_SHT_PROGBITS && entry.sh_flags == ELF64_SHF_RODATA)
            .unwrap();
        rodata.sh_addr = addr.as_ptr() as _;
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

        let offset_text = offset_strtab + size_strtab;
        let size_text = self.text.len();

        let offset_data = offset_strtab + size_strtab;
        let size_data = self.data.len();

        let offset_rodata = offset_strtab + size_strtab;
        let size_rodata = self.rodata.len();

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
                ELF64_SHT_PROGBITS if section_header.sh_flags == ELF64_SHF_TEXT => {
                    section_header.sh_offset = offset_text as _;
                    section_header.sh_size = size_text as _;
                }
                ELF64_SHT_PROGBITS if section_header.sh_flags == ELF64_SHF_DATA => {
                    section_header.sh_offset = offset_data as _;
                    section_header.sh_size = size_data as _;
                }
                ELF64_SHT_PROGBITS if section_header.sh_flags == ELF64_SHF_RODATA => {
                    section_header.sh_offset = offset_rodata as _;
                    section_header.sh_size = size_rodata as _;
                }
                _ => panic!(),
            }
        }

        // Allocate buffer
        let size = size_of::<ELF64Header>()
            + self.section_header_table.len() * size_of::<ELF64SectionHeader>()
            + self.symbol_table.len() * size_of::<ELF64Sym>()
            + self.string_table.len()
            + self.text.len();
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

        buffer
    }
}
