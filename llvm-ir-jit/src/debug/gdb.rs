//! JIT GDB Debugging Interface
//!
//! See [JIT Interface (Debugging with GDB)](https://sourceware.org/gdb/current/onlinedocs/gdb.html/JIT-Interface.html) for more information.

use core::cell::UnsafeCell;
use core::ffi::{c_char, c_void};
use core::ptr::NonNull;
use core::{mem, ptr};

use alloc::boxed::Box;
use alloc::collections::btree_map::BTreeMap;
use alloc::vec::Vec;

#[allow(dead_code)]
#[repr(C)]
enum JITAction {
    NoAction = 0,
    RegisterFn = 1,
    UnregisterFn = 2,
}

#[repr(C)]
struct JITCodeEntry {
    next_entry: *const JITCodeEntry,
    prev_entry: *const JITCodeEntry,
    symfile_addr: *const c_char,
    symfile_size: u64,
}

#[repr(C)]
struct JITDescriptor {
    version: u32,
    action_flag: u32,
    relevant_entry: *mut JITCodeEntry,
    first_entry: *mut JITCodeEntry,
}

#[repr(C)]
#[derive(Debug, Clone)]
struct ELF64Header {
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

#[repr(C)]
#[derive(Debug, Clone)]
struct ELF64SectionHeader {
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

#[repr(C)]
#[derive(Debug, Clone)]
struct ELF64Sym {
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

/// Raw callback to (un)register symbol/debugging information.
///
/// # Important
#[no_mangle]
pub unsafe extern "C" fn __jit_debug_register_code() {}

/// Raw global variable to share symbol/debugging information with GDB.
///
/// # Important
#[no_mangle]
#[allow(private_interfaces)]
pub static mut __jit_debug_descriptor: UnsafeCell<JITDescriptor> = UnsafeCell::new(JITDescriptor {
    version: 1,
    action_flag: 0,
    relevant_entry: ptr::null_mut(),
    first_entry: ptr::null_mut(),
});

/// GDB Interface for JIT compilers.
#[derive(Debug)]
pub struct GDBInterface {
    elfs: BTreeMap<NonNull<c_void>, NonNull<JITCodeEntry>>,
}

impl GDBInterface {
    /// Create a new [`GDBInterface`].
    pub fn new() -> Self {
        Self {
            elfs: BTreeMap::new(),
        }
    }

    fn add_to_elf<T: Sized>(elf: &mut Vec<u8>, element: &T) {
        let slice = unsafe {
            core::slice::from_raw_parts(element as *const T as *const u8, core::mem::size_of::<T>())
        };
        elf.extend_from_slice(slice);
    }

    /// Register new global variable.
    pub fn register_global_symbol(
        &mut self,
        identifier: &str,
        is_global: bool,
        addr: NonNull<c_void>,
        size: usize,
    ) {
        // Calcualte required size for ELF:
        //
        //              sizeof(ELF64Header)
        // + 4 * sizeof(ELF64SectionHeader)    <- NULL + Symbol Table + String Table + .data
        // +           2 * sizeof(ELF64Sym)    <- NULL + Symbol
        // +           identifier.len() + 24   <- '\0' .. ".symtab" .. '\0' .. ".strtab" .. '\0' .. ".data" .. '\0' .. identifier .. '\0'
        let header_size = mem::size_of::<ELF64Header>();
        assert!(header_size == 64);
        let section_header_table_size = 4 * mem::size_of::<ELF64SectionHeader>();
        assert!(section_header_table_size == 4 * 64);
        let symbol_table_size = 2 * mem::size_of::<ELF64Sym>();
        assert!(symbol_table_size == 2 * 24);
        let string_table_size = identifier.len() + 24;
        let elf_size =
            header_size + section_header_table_size + symbol_table_size + string_table_size;

        // Create ELF header
        let header = ELF64Header {
            e_ident: ELF64_E_IDENT,
            e_type: ELF64_E_TYPE,
            e_machine: ELF64_E_MACHINE,
            e_version: ELF64_E_VERION,
            e_entry: 0, // No entry point
            e_phoff: 0, // No program header
            e_shoff: mem::size_of::<ELF64Header>() as _,
            e_flags: 0,
            e_ehsize: mem::size_of::<ELF64Header>() as _,
            e_phentsize: 0,
            e_phnum: 0,
            e_shentsize: mem::size_of::<ELF64SectionHeader>() as _,
            e_shnum: 4,
            e_shstrndx: 2,
        };

        // Create section header table
        let section_header_table = [
            ELF64_SHT_NULL.clone(),
            ELF64SectionHeader {
                sh_name: 1,
                sh_type: ELF64_SHT_SYMTAB,
                sh_flags: 0,
                sh_addr: 0,
                sh_offset: (header_size + section_header_table_size) as _,
                sh_size: symbol_table_size as _,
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
                sh_offset: (header_size + section_header_table_size + symbol_table_size) as _,
                sh_size: string_table_size as _,
                sh_link: 0,
                sh_info: 0,
                sh_addralign: 0,
                sh_entsize: 0,
            },
            ELF64SectionHeader {
                // TODO: Adaapt entries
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
        let symbol_table = [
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
        let mut string_table = Vec::with_capacity(string_table_size);
        string_table.push(0x00);
        assert!(string_table.len() == 1);
        string_table.extend(c".symtab".to_bytes());
        string_table.push(0x00);
        assert!(string_table.len() == 9);
        string_table.extend(c".strtab".to_bytes());
        string_table.push(0x00);
        assert!(string_table.len() == 17);
        string_table.extend(c".data".to_bytes());
        string_table.push(0x00);
        assert!(string_table.len() == 23);
        string_table.extend(identifier.as_bytes());
        string_table.push(0x00);
        assert!(string_table.len() == string_table_size);

        // Create final (in-memory) ELF
        let mut elf = Vec::with_capacity(elf_size);
        Self::add_to_elf(&mut elf, &header);
        Self::add_to_elf(&mut elf, &section_header_table);
        Self::add_to_elf(&mut elf, &symbol_table);
        elf.extend_from_slice(&string_table[..]);
        assert!(elf.len() == elf_size);

        // Convert to symbol file
        let symfile_addr = Box::into_raw(Vec::into_boxed_slice(elf));
        let symfile_size = elf_size;
        let mut code_entry = Box::new(JITCodeEntry {
            next_entry: ptr::null(),
            prev_entry: ptr::null(),
            symfile_addr: symfile_addr.cast(),
            symfile_size: symfile_size as _,
        });

        // Add symbol file to list
        let code_entry = unsafe {
            let debug_descriptor = &mut *__jit_debug_descriptor.get();
            code_entry.next_entry = debug_descriptor.first_entry;

            let new_head = Box::into_raw(code_entry);

            if let Some(old_head) = debug_descriptor.first_entry.as_mut() {
                old_head.prev_entry = new_head;
            }

            debug_descriptor.first_entry = new_head;
            debug_descriptor.relevant_entry = new_head;
            debug_descriptor.action_flag = JITAction::RegisterFn as _;

            NonNull::new(new_head).unwrap()
        };

        // Add code entry
        self.elfs.insert(addr, code_entry);

        // Notify debugger
        unsafe {
            __jit_debug_register_code();
        }
    }

    /// Register new global variable.
    pub fn register_function(
        &mut self,
        identifier: &str,
        is_global: bool,
        addr: NonNull<c_void>,
        size: usize,
    ) {
        // Calcualte required size for ELF:
        //
        //              sizeof(ELF64Header)
        // + 4 * sizeof(ELF64SectionHeader)    <- NULL + Symbol Table + String Table + .text
        // +           2 * sizeof(ELF64Sym)    <- NULL + Symbol
        // +           identifier.len() + 24   <- '\0' .. ".symtab" .. '\0' .. ".strtab" .. '\0' .. ".text" .. '\0' .. identifier .. '\0'
        let header_size = mem::size_of::<ELF64Header>();
        assert!(header_size == 64);
        let section_header_table_size = 4 * mem::size_of::<ELF64SectionHeader>();
        assert!(section_header_table_size == 4 * 64);
        let symbol_table_size = 2 * mem::size_of::<ELF64Sym>();
        assert!(symbol_table_size == 2 * 24);
        let string_table_size = identifier.len() + 24;
        let elf_size =
            header_size + section_header_table_size + symbol_table_size + string_table_size;

        // Create ELF header
        let header = ELF64Header {
            e_ident: ELF64_E_IDENT,
            e_type: ELF64_E_TYPE,
            e_machine: ELF64_E_MACHINE,
            e_version: ELF64_E_VERION,
            e_entry: 0, // No entry point
            e_phoff: 0, // No program header
            e_shoff: mem::size_of::<ELF64Header>() as _,
            e_flags: 0,
            e_ehsize: mem::size_of::<ELF64Header>() as _,
            e_phentsize: 0,
            e_phnum: 0,
            e_shentsize: mem::size_of::<ELF64SectionHeader>() as _,
            e_shnum: 4,
            e_shstrndx: 2,
        };

        // Create section header table
        let section_header_table = [
            ELF64_SHT_NULL.clone(),
            ELF64SectionHeader {
                sh_name: 1,
                sh_type: ELF64_SHT_SYMTAB,
                sh_flags: 0,
                sh_addr: 0,
                sh_offset: (header_size + section_header_table_size) as _,
                sh_size: symbol_table_size as _,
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
                sh_offset: (header_size + section_header_table_size + symbol_table_size) as _,
                sh_size: string_table_size as _,
                sh_link: 0,
                sh_info: 0,
                sh_addralign: 0,
                sh_entsize: 0,
            },
            ELF64SectionHeader {
                // TODO: Adaapt entries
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
        let symbol_table = [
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
        let mut string_table = Vec::with_capacity(string_table_size);
        string_table.push(0x00);
        assert!(string_table.len() == 1);
        string_table.extend(c".symtab".to_bytes());
        string_table.push(0x00);
        assert!(string_table.len() == 9);
        string_table.extend(c".strtab".to_bytes());
        string_table.push(0x00);
        assert!(string_table.len() == 17);
        string_table.extend(c".text".to_bytes());
        string_table.push(0x00);
        assert!(string_table.len() == 23);
        string_table.extend(identifier.as_bytes());
        string_table.push(0x00);
        assert!(string_table.len() == string_table_size);

        // Create final (in-memory) ELF
        let mut elf = Vec::with_capacity(elf_size);
        Self::add_to_elf(&mut elf, &header);
        Self::add_to_elf(&mut elf, &section_header_table);
        Self::add_to_elf(&mut elf, &symbol_table);
        elf.extend_from_slice(&string_table[..]);
        assert!(elf.len() == elf_size);

        // Convert to symbol file
        let symfile_addr = Box::into_raw(Vec::into_boxed_slice(elf));
        let symfile_size = elf_size;
        let mut code_entry = Box::new(JITCodeEntry {
            next_entry: ptr::null(),
            prev_entry: ptr::null(),
            symfile_addr: symfile_addr.cast(),
            symfile_size: symfile_size as _,
        });

        // Add symbol file to list
        let code_entry = unsafe {
            let debug_descriptor = &mut *__jit_debug_descriptor.get();
            code_entry.next_entry = debug_descriptor.first_entry;

            let new_head = Box::into_raw(code_entry);

            if let Some(old_head) = debug_descriptor.first_entry.as_mut() {
                old_head.prev_entry = new_head;
            }

            debug_descriptor.first_entry = new_head;
            debug_descriptor.relevant_entry = new_head;
            debug_descriptor.action_flag = JITAction::RegisterFn as _;

            NonNull::new(new_head).unwrap()
        };

        // Add code entry
        self.elfs.insert(addr, code_entry);

        // Notify debugger
        unsafe {
            __jit_debug_register_code();
        }
    }
}
