use crate::bitcode::basic_block::BasicBlockID;
use crate::bitcode::bitcode;
use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::function;
use crate::bitcode::blocks::global_variable;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::instructions::alloca;
use crate::bitcode::instructions::call;
use crate::bitcode::instructions::cast_op;
use crate::bitcode::instructions::instruction as bitcode_instruction;
use crate::bitcode::instructions::load;
use crate::bitcode::instructions::ret;
use crate::bitcode::instructions::store;
use crate::bitcode::operand;
use crate::bitcode::program_counter::ProgramCounter;
use crate::codes;
use crate::codes::linkage_code;
use crate::codes::threadlocal_code;
use crate::codes::visibility_code;
use crate::error;
use crate::interpreter::stack_frame;
use crate::interpreter::values::array_value;
use crate::interpreter::values::value;
use crate::interpreter::values::value::AsPtr;

use elf;
use libc;

use core::any::type_name;
use core::mem::size_of;
use std::alloc::alloc;
use std::alloc::dealloc;
use std::alloc::Layout;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::ptr::copy;

/// Poison pill programm counter.
///
/// The `POISON_PILL_PC` will mark the returning from the entry function.
const POISON_PILL_PC: usize = usize::MAX;

/// The `POISON_PILL_BASIC_BLOCK_ID` will mark the returning from the entry function.
const POISON_PILL_BASIC_BLOCK_ID: usize = usize::MAX;

/// Base offset for mapping of an optional shared libary.
const VIRTUAL_ADDRESS_OFFSET: u64 = 0x80000000;

/// Target page size for `mmap`.
const PAGE_SIZE: u64 = 0x1000;

/// Required minimum stack alignment.
pub const STACK_ALIGNMENT: usize = size_of::<*mut u8>();

#[macro_export]
macro_rules! stringify_address {
    ($value:expr) => {
        if core::mem::size_of::<*mut u8>() == 2 {
            format!("{:#06x}", $value as usize)
        } else if core::mem::size_of::<*mut u8>() == 4 {
            format!("{:#010x}", $value as usize)
        } else if core::mem::size_of::<*mut u8>() == 8 {
            format!("{:#018x}", $value as usize)
        } else if core::mem::size_of::<*mut u8>() == 16 {
            format!("{:#034x}", $value as usize)
        } else {
            panic!(
                "Unsupported pointer width: {} bits",
                core::mem::size_of::<*mut u8>()
            );
        }
    };
}

/// LLVM IR Interpreter
pub struct Interpreter {
    /// Parsed LLVM bitcode.
    pub(in crate::interpreter) bitcode: bitcode::Bitcode,

    /// Program counter.
    pub(in crate::interpreter) pc: usize,

    /// Stack pointer.
    pub(in crate::interpreter) sp: *mut u8,

    /// Frame pointer.
    pub(in crate::interpreter) fp: *mut u8,

    /// Previously executed basic block.
    pub(in crate::interpreter) prev_basic_block: BasicBlockID,

    /// Currently executed basic block.
    pub(in crate::interpreter) curr_basic_block: BasicBlockID,

    /// Stack memory.
    stack_mem: (*mut u8, Layout),

    /// Data memory.
    data_mem: (*mut u8, Layout),

    /// Map of precalculated stack frame layouts.
    pub(in crate::interpreter) stack_frames:
        HashMap<function::FunctionRef, stack_frame::StackFrame>,

    /// List of values for local variables
    pub(in crate::interpreter) global_var_values:
        HashMap<global_variable::GlobalVariableRef, value::Value>,

    /// Lookup table: Logical address to function reference.
    functions: Vec<function::FunctionRef>,

    /// Write-Callback from shared libary.
    pub(crate) write_callback: Option<fn(i32, *const u8, usize) -> i32>,
}

impl Interpreter {
    /// Create a new LLVM IR interpreter.
    ///
    /// * `bitcode`: Parsed LLVM bitcode
    /// * `stack_size`: Stack size in bytes
    /// * `lib_data`: (Optionally) Data of shared libary
    pub fn new(
        mut bitcode: bitcode::Bitcode,
        stack_size: usize,
        lib_data: Option<Vec<u8>>,
    ) -> Result<Self, error::JitError> {
        /* Get required memory layout for stack */
        let stack_layout = Layout::from_size_align(stack_size, STACK_ALIGNMENT).unwrap();

        /* Allocate stack */
        let stack = unsafe {
            let stack = alloc(stack_layout);
            if stack.is_null() {
                let error = error::JitError::OutOfMemory;
                log::warn!("Unable to allcote stack memory: {}", error);
                return Err(error);
            }

            stack
        };
        let stack_mem = (stack, stack_layout);

        /* Prepare stack pointer */
        let sp = unsafe { stack.add(stack_size) };

        /* Pre-calculate stack frame layout of each function */
        let mut stack_frames = HashMap::new();
        for function in &bitcode.functions {
            /* Ignore LLVM debugging fuctions */
            if function.as_ref().identifier.starts_with("llvm.dbg") {
                continue;
            }
            let stack_frame = stack_frame::StackFrame::new(function.clone());
            stack_frames.insert(function.clone(), stack_frame);
        }

        /* Target type u8 */
        let global_var_ret_val_ty = ty::TypeRef::new(ty::Type::Integer { width: 8 });

        /* XXX: All global variables are treated as pointer! */
        let global_var_ret_val_ptr_ty = ty::TypeRef::new(ty::Type::Pointer {
            ty: global_var_ret_val_ty.clone(),
            addr_space: 0,
        });

        /* Add fresh global variable */
        let global_var_ret_val = global_variable::GlobalVariable::new(
            "__llvm_ir_jit_result".to_string(),
            Some(crate::bitcode::operand::Operand::Constant(
                constant::ConstantRef::new(constant::Constant::Null {
                    ty: global_var_ret_val_ty.clone(),
                }),
            )),
            global_var_ret_val_ptr_ty.clone(),
            STACK_ALIGNMENT,
            linkage_code::LinkageCode::Internal,
            false,
            Some(visibility_code::VisibilityCode::Default),
            Some(threadlocal_code::ThreadlocalCode::NotThreadLocal),
            None,
            None,
            None,
            None,
            None,
        );
        let global_var_ret_val = global_variable::GlobalVariableRef::new(global_var_ret_val);

        /* Check if global variable already exists */
        if bitcode.global_variables.contains(&global_var_ret_val) {
            todo!("TODO: Add suitable error abstraction");
        }

        /* Add to global list */
        bitcode.global_variables.push(global_var_ret_val.clone());

        /* Get required alignment of data memory */
        let data_alignment = bitcode
            .global_variables
            .iter()
            .map(|e| e.as_ref().alignment())
            .max()
            .unwrap_or(STACK_ALIGNMENT);

        /* Get required memory layout for data */
        let mut data_size = 0usize;
        for global_var in bitcode.global_variables.iter() {
            /*
             * Step 0: Allocate pointer to memory.
             */

            let ptr_ty = global_var.as_ref().typed();
            let size = ptr_ty.as_ref().size();
            let alignment = ptr_ty.as_ref().alignment();

            /* Align offset */
            let reminder = data_size % alignment;
            if reminder != 0 {
                data_size += alignment - reminder;
            }

            /* Allocate actual size */
            data_size += size;

            /*
             * Step 1: Allocate actual data.
             */
            let ty = match &*global_var.as_ref().typed().as_ref() {
                ty::Type::Pointer { ty, addr_space: _ } => ty.clone(),
                _ => panic!("Global Variable must be a pointer!"),
            };
            let size = ty.as_ref().size();
            let alignment = ty.as_ref().alignment();

            /* Align offset */
            let reminder = data_size % alignment;
            if reminder != 0 {
                data_size += alignment - reminder;
            }

            /* Allocate actual size */
            data_size += size;
        }
        let data_layout = Layout::from_size_align(data_size, data_alignment).unwrap();

        /* Allocate data */
        let data = unsafe {
            let data = alloc(data_layout);
            if data.is_null() {
                let error = error::JitError::OutOfMemory;
                log::warn!("Unable to allcote data memory: {}", error);
                return Err(error);
            }

            data
        };
        let data_mem = (data, data_layout);

        /* Allocate global variables */
        let mut drag_data_ptr = data;
        let mut global_var_values = HashMap::new();
        for global_var in bitcode.global_variables.iter() {
            assert!(drag_data_ptr >= data_mem.0);
            assert!(
                drag_data_ptr < unsafe { data_mem.0.add(data_mem.1.size()) },
                "{} < {}",
                stringify_address!(drag_data_ptr),
                stringify_address!(unsafe { data_mem.0.add(data_mem.1.size()) })
            );

            /*
             * Step 1: Allocate pointer.
             */
            let ptr_ty = global_var.as_ref().typed();
            let ptr_ty_size = ptr_ty.as_ref().size();
            let ptr_ty_alignment = ptr_ty.as_ref().alignment();

            /* Align offset */
            let reminder = (drag_data_ptr as usize) % ptr_ty_alignment;
            if reminder != 0 {
                drag_data_ptr = unsafe { drag_data_ptr.add(ptr_ty_alignment - reminder) };
            }

            /* Save address for pointer */
            let address_ptr = drag_data_ptr;

            /* Allocate size for pointer */
            drag_data_ptr = unsafe { drag_data_ptr.add(ptr_ty_size) };

            /*
             * Step 2: Allocate actual data.
             */
            let ty = match &*ptr_ty.as_ref() {
                ty::Type::Pointer { ty, addr_space: _ } => ty.clone(),
                _ => panic!("Global Variable must be a pointer!"),
            };
            let ty_size = ty.as_ref().size();
            let ty_alignment = ty.as_ref().alignment();

            /* Align offset */
            let reminder = (drag_data_ptr as usize) % ty_alignment;
            if reminder != 0 {
                drag_data_ptr = unsafe { drag_data_ptr.add(ty_alignment - reminder) };
            }

            /* Save address for pointer */
            let address_data = drag_data_ptr;

            /* Allocate size for pointer */
            drag_data_ptr = unsafe { drag_data_ptr.add(ty_size) };

            /* Create value */
            let mut value = value::Value::new(address_ptr, ptr_ty.clone());

            /* Initialize val */
            match &mut value {
                value::Value::PointerValue(value) => value.val = address_data,
                _ => panic!("Value of global Variable must be a pointer value!"),
            };

            /* Add to list of global variable values */
            global_var_values.insert(global_var.clone(), value);
        }
        assert_eq!(drag_data_ptr, unsafe { data.add(data_size) });

        /* Create lookup table for functions */
        let mut functions = Vec::new();
        for function in &bitcode.functions {
            /* Ignore LLVM debugging fuctions */
            if function.as_ref().identifier.starts_with("llvm.dbg") {
                continue;
            }
            functions.push(function.clone());
        }
        functions.sort_by_key(|f| f.as_ref().instructions.first().unwrap().as_ref().get_pc());

        let mut interpreter = Self {
            bitcode,
            pc: POISON_PILL_PC,
            sp,
            fp: sp,
            prev_basic_block: POISON_PILL_BASIC_BLOCK_ID,
            curr_basic_block: POISON_PILL_BASIC_BLOCK_ID,
            stack_mem,
            data_mem,
            stack_frames,
            global_var_values,
            functions,
            write_callback: None,
        };

        /* Process shared libary (if necessary) */
        if let Some(lib_data) = lib_data {
            if let Err(error) = interpreter.process_shared_libary(lib_data) {
                log::error!("Unable to processs shared libary: {}", error);
                return Err(error);
            }
        }

        Ok(interpreter)
    }

    /// Interpret LLVM IR code.
    ///
    /// * `entry_fn`: Name of entry function
    /// * `args`: Command line arguments

    pub fn interpret(
        &mut self,
        entry_fn: String,
        args: Vec<String>,
    ) -> Result<u8, error::JitError> {
        /* Step 0: Search associated function definition */
        let function = match self
            .bitcode
            .functions
            .iter()
            .find(|e| e.as_ref().identifier == entry_fn)
        {
            Some(function) => function.clone(),
            None => {
                let error = error::JitError::UnknownFunction;
                log::error!("Unable to find entry function: {}", error);
                return Err(error);
            }
        };

        /* Step 1: Initialize global variables */
        log::info!("Initialize global variables");
        if let Err(error) = self.initialize_global_variables() {
            log::error!("Unable to initialize global variable: {}", error);
            return Err(error);
        }

        /* Step 2: Check entry function */
        log::info!("Prepare function \"{}\"", entry_fn);
        if entry_fn.eq("main") {
            /*
             * Step 3: Check type of argc/argv/return value
             */
            log::info!("Check type of argc/argv/return value");

            /* Step 3.1: Get type of argc */
            let argc_operand = match function.as_ref().parameters.get(0) {
                Some(argc) => argc.clone(),
                None => {
                    let error = error::JitError::InvalidEntryFunction;
                    log::error!("Unable to interpret main function: {}", error);
                    return Err(error);
                }
            };
            let argc_ty = argc_operand.as_ref().ty.clone();

            /* Step 3.2: Check type of argc */
            match *argc_ty.as_ref() {
                ty::Type::Integer { width: _ } => { /* Nothing to do here! */ }
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::warn!("Unable to prepare argc for main function: {}", error);
                    return Err(error);
                }
            }
            log::debug!("  Found type of argc: {}", argc_ty);

            /* Step 3.3: Get type of argv */
            let argv_operand = match function.as_ref().parameters.get(1) {
                Some(argv) => argv.clone(),
                None => {
                    let error = error::JitError::InvalidEntryFunction;
                    log::error!("Unable to interpret main function: {}", error);
                    return Err(error);
                }
            };
            let argv_ty = argv_operand.as_ref().ty.clone();

            /* Step 3.4: Check type argv */
            match &*argv_ty.as_ref() {
                ty::Type::OpaquePointer { addr_space: _ } => { /* Nothing to do here! */ }
                ty::Type::Pointer { ty, addr_space: _ } => match &*ty.as_ref() {
                    ty::Type::Pointer { ty, addr_space: _ } => match *ty.as_ref() {
                        ty::Type::Integer { width } => {
                            if width != 8 {
                                todo!("TODO: Currently the argv must be a pointer to a pointer to i8!");
                            }
                        }
                        _ => {
                            let error = error::JitError::NonCompatibleType;
                            log::warn!("Unable to prepare argc for main function: {}", error);
                            return Err(error);
                        }
                    },
                    _ => {
                        let error = error::JitError::NonCompatibleType;
                        log::warn!("Unable to prepare argv for main function: {}", error);
                        return Err(error);
                    }
                },
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::warn!("Unable to prepare argv for main function: {}", error);
                    return Err(error);
                }
            };
            log::debug!("  Found type of argv: {}", argv_ty);

            /* Step 3.5: Get type of return value */
            let ret_ty = function.as_ref().ret_ty.clone();

            /* Step 3.6: Check type of return value */
            match &*ret_ty.as_ref() {
                ty::Type::Integer { width: _ } => { /* Nothing to do here */ }
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::warn!(
                        "Unable to prepare return value for main function: {}",
                        error
                    );
                    return Err(error);
                }
            }
            log::debug!("  Found type of return_value: {}", ret_ty);

            /*
             * Step 4: Push args onto stack
             */
            log::info!("Push (command-line) arguments onto stack");
            let mut args_pointer = Vec::new();
            for arg in args.iter().rev() {
                /* Step 4.1: Prepare type */
                let ty = ty::Type::Integer { width: 8 };
                let ty = ty::TypeRef::new(ty);
                let ty = ty::Type::Array {
                    len: arg.len() + 1,
                    ty,
                };
                let ty = ty::TypeRef::new(ty);

                /* Step 4.2: Allocate stack memory */
                self.sp = unsafe { self.sp.sub(ty.as_ref().size()) };

                /* Align stack pointer */
                let alignment = usize::max(ty.as_ref().alignment(), STACK_ALIGNMENT);
                let reminder = (self.sp as usize) % alignment;
                self.sp = unsafe { self.sp.sub(reminder) };

                /* Save pointer */
                args_pointer.push(self.sp);

                /* Step 4.3 Create value */
                let mut array_value = array_value::ArrayValue::new(self.sp, ty);

                for (i, char) in arg.chars().enumerate() {
                    let char_value = &mut array_value.vals[i];
                    match char_value {
                        value::Value::Int8Value(char_value) => char_value.val = char as i8,
                        _ => panic!("Unexpected value type!"),
                    };
                }
                log::debug!("  {}: \"{}\"", stringify_address!(self.sp), arg);

                /* Step 4.4: Write value to memory */
                let value = value::Value::ArrayValue(array_value);
                self.write_value(&value);
            }

            /*
             * Step 5: Push array of pointers to args onto stack
             */
            log::info!("Push array of pointers to (command-line) arguments onto stack");
            args_pointer.push(std::ptr::null_mut());

            /* Step 5.1: Prepare type of array of pointers */
            let args_ptr_array_ty = ty::Type::Integer { width: 8 };
            let args_ptr_array_ty = ty::TypeRef::new(args_ptr_array_ty);
            let args_ptr_array_ty = ty::Type::Pointer {
                ty: args_ptr_array_ty,
                addr_space: 0,
            };
            let args_ptr_array_ty = ty::TypeRef::new(args_ptr_array_ty);
            let args_ptr_array_ty = ty::Type::Array {
                len: args_pointer.len(),
                ty: args_ptr_array_ty,
            };
            let args_ptr_array_ty = ty::TypeRef::new(args_ptr_array_ty);

            /* Step 5.2: Allocate stack memory */
            self.sp = unsafe { self.sp.sub(args_ptr_array_ty.as_ref().size()) };

            /* Align stack pointer */
            let alignment = usize::max(args_ptr_array_ty.as_ref().alignment(), STACK_ALIGNMENT);
            let reminder = (self.sp as usize) % alignment;
            self.sp = unsafe { self.sp.sub(reminder) };

            /* Step 5.3 Create value */
            let mut array_value = array_value::ArrayValue::new(self.sp, args_ptr_array_ty);

            for (i, ptr) in args_pointer.iter().enumerate() {
                let element_value = &mut array_value.vals[i];
                match element_value {
                    value::Value::PointerValue(pointer_value) => {
                        pointer_value.val = *ptr;
                        log::debug!(
                            "  {}: {}",
                            stringify_address!(pointer_value.ptr),
                            stringify_address!(pointer_value.val)
                        );
                    }
                    _ => panic!("Unexpected value type!"),
                };
            }

            /* Step 5.4: Write value to memory */
            let array_value = value::Value::ArrayValue(array_value);
            self.write_value(&array_value);
            let argv_pointer = self.sp;

            /* Step 6: Generate initialization function */
            log::info!("Generate initialization function");
            let argc_variable = constant::Constant::Integer {
                ty: argc_ty.clone(),
                value: args.len() as isize,
            };
            let argc_variable = constant::ConstantRef::new(argc_variable);

            let argv_variable = constant::Constant::Integer {
                ty: ty::TypeRef::new(ty::Type::Integer {
                    width: (size_of::<*const u8>() as usize),
                }),
                value: argv_pointer as isize,
            };
            let argv_variable = constant::ConstantRef::new(argv_variable);

            let return_value_variable = self.bitcode.global_variables.last().unwrap().clone();
            assert!(return_value_variable.as_ref().identifier == "__llvm_ir_jit_result");

            let init_function = match self.generate_initalization_function(
                return_value_variable.clone(),
                argc_variable,
                argv_variable,
                function,
            ) {
                Ok(init_function) => init_function,
                Err(error) => {
                    log::error!("Unable to generate initialization function: {}", error);
                    return Err(error);
                }
            };
            for instruction in init_function.as_ref().instructions.iter() {
                log::debug!("  {}: {}", instruction.get_pc(), instruction);
            }

            /* Step 7: Generate call void @__llvm_ir_jit_init() */
            log::info!("Generate kickoff function call");
            let kickoff_call = call::Call {
                pc: self.bitcode.allocate_pc(),
                ty: init_function.as_ref().typed(),
                func: operand::Operand::Function(init_function.clone()),
                dst_operand: None,
                parameters: Vec::new(),
                variadic: false,
                call_markers: vec![codes::opcode::CallMarkersFlag::CConv],
            };
            log::debug!("  {}", kickoff_call);

            /* XXX: `interpret_call` will increment `self.pc` before pushing the result as its
             * return value. Therefore, the current `pc` must be set to `POISON_PILL_PC - 1`
             */
            self.pc -= 1;

            /* Step 8: Start interpreting */
            log::info!("Start interpreting");
            if let Err(error) = self.interpret_call(&kickoff_call) {
                log::error!(
                    "Unable to interpret kickoff call ({}): {}",
                    kickoff_call,
                    error
                );
                return Err(error);
            }

            while self.pc != POISON_PILL_PC {
                if let Err(error) = self.interpret_next_instruction() {
                    log::error!(
                        "Unable to execute next instruction (PC: {}): {}",
                        stringify_address!(self.pc),
                        error
                    );
                    return Err(error);
                };
            }

            /* Step 9: Return exit status */
            let mut return_value = self
                .global_var_values
                .get(&return_value_variable)
                .unwrap()
                .clone();
            self.read_value(&mut return_value);
            let ptr_exit_status = match return_value {
                value::Value::PointerValue(value) => value.val,
                _ => panic!("Exit status must be i8* variable!"),
            };
            let exit_status = self.read_raw_value(ptr_exit_status);

            return Ok(exit_status);
        } else {
            todo!("TODO: Implement handeling of non-standard main entry-function!");
        }
    }

    fn process_shared_libary(&mut self, lib_data: Vec<u8>) -> Result<(), error::JitError> {
        let slice = lib_data.as_slice();

        /* Parse ELF */
        let file = match elf::ElfBytes::<elf::endian::AnyEndian>::minimal_parse(slice) {
            Ok(file) => file,
            Err(_error) => todo!("TODO: Add suitable error abstraction!"),
        };

        /* Iterate over program header and map those */
        let segments = file.segments().unwrap();

        for (i, segment) in segments.iter().enumerate() {
            log::debug!("Segment {}:", i);

            match segment.p_type {
                elf::abi::PT_LOAD => log::debug!("  Type: LOAD"),
                _ => {
                    log::debug!("... Skipping non-load segment ...");
                    continue;
                }
            }

            log::debug!("  File Offset: {:#x}", segment.p_offset);

            log::debug!("  Virt. Address: {:#x}", segment.p_vaddr);

            log::debug!("  Phys. Address: {:#x}", segment.p_paddr);

            log::debug!("  Size in File: {:#x}", segment.p_filesz);

            log::debug!("  Size in Memory: {:#x}", segment.p_memsz);

            if segment.p_memsz == 0 {
                log::debug!("... Skipping zero-sized segment ...");
                continue;
            }

            let mut prot = libc::PROT_NONE;
            log::debug!("  Flags: ");
            if segment.p_flags & elf::abi::PF_R != 0 {
                log::debug!("    R");
                prot |= libc::PROT_READ;
            }
            if segment.p_flags & elf::abi::PF_W != 0 {
                log::debug!("    W");
                prot |= libc::PROT_WRITE;
            }
            if segment.p_flags & elf::abi::PF_X != 0 {
                log::debug!("    X");
                prot |= libc::PROT_EXEC;
            }

            log::debug!("  Alignment: {:#x}", segment.p_align);

            /* Create mapping */
            let mut address = segment.p_vaddr;
            address -= segment.p_vaddr % PAGE_SIZE;

            /* Calculate actual size */
            let mut len = segment.p_memsz;
            len += segment.p_vaddr - address;
            if len % PAGE_SIZE != 0 {
                len += PAGE_SIZE - (len % PAGE_SIZE);
            }

            /* Use offest */
            address += VIRTUAL_ADDRESS_OFFSET;

            log::debug!(
                "Create mapping: {:#x} - {:#x} (PROT: {:#b})",
                address,
                address + len,
                prot
            );

            /* Create mapping */
            let ret = unsafe {
                libc::mmap(
                    address as *mut c_void,
                    len as usize,
                    libc::PROT_WRITE,
                    libc::MAP_ANON | libc::MAP_FIXED | libc::MAP_PRIVATE,
                    -1,
                    0,
                )
            };
            if ret == libc::MAP_FAILED {
                panic!("mmap failed!");
            }

            /* Zero memory */
            unsafe {
                libc::memset(ret, 0, len as usize);
            }

            /* Copy data */
            if segment.p_offset >= slice.len() as u64
                || segment.p_offset + segment.p_filesz >= slice.len() as u64
            {
                panic!("memcpy failed!");
            }
            unsafe {
                libc::memcpy(
                    ret,
                    slice.as_ptr().add(segment.p_offset as usize).cast(),
                    segment.p_filesz as usize,
                )
            };

            /* Update permissions */
            let ret = unsafe { libc::mprotect(address as *mut c_void, len as usize, prot) };
            if ret != 0 {
                panic!("mprotect failed!");
            }
        }

        /* Lookup required functions */
        let (symbol_table, string_table) = match file.symbol_table() {
            Ok(symbol_table) => match symbol_table {
                Some((symbol_table, string_table)) => (symbol_table, string_table),
                None => todo!("TODO: Add suitable error abstraction!"),
            },
            Err(error) => todo!("TODO: Add suitable error abstraction: {}", error),
        };

        for symbol in symbol_table.iter() {
            let identifier = match string_table.get_raw(symbol.st_name as usize) {
                Ok(identifier) => identifier,
                Err(error) => todo!("TODO: Add suitable error abstraction: {}", error),
            };

            if identifier == b"write" {
                let address = symbol.st_value + VIRTUAL_ADDRESS_OFFSET;
                let write = address as *const fn(i32, *const u8, usize) -> i32;
                let write: fn(i32, *const u8, usize) -> i32 =
                    unsafe { core::mem::transmute(write) };
                self.write_callback = Some(write);
            }
        }

        return Ok(());
    }

    fn initialize_global_variables(&mut self) -> Result<(), error::JitError> {
        /*
         * Step 1: Initialize pointer.
         */
        for (_, value) in &self.global_var_values {
            self.write_value(&value);
        }

        /*
         * Step 2: Initialize actual data.
         */
        let mut global_var_work_list =
            VecDeque::from_iter(self.bitcode.global_variables.iter().cloned());
        let mut processed_global_vars = HashSet::new();
        while !global_var_work_list.is_empty() {
            let global_var = global_var_work_list.pop_front().unwrap();
            let dst_var_value = self.global_var_values.get(&global_var).unwrap().clone();

            assert!(global_var.as_ref().initializer.is_some());
            let initializer = match &global_var.as_ref().initializer {
                Some(initializer) => initializer.clone(),
                None => todo!("TODO: Add suitiable error abstraction (Every global variable must have an initializer value)"),
            };

            match initializer {
                crate::bitcode::operand::Operand::Constant(dst) => {
                    /* Get pointee-type of global variable */
                    let pointee_ty = match &*global_var.typed().as_ref() {
                        ty::Type::Pointer { ty, addr_space: _ } => ty.clone(),
                        _ => panic!("Global Variable must be a pointer!"),
                    };

                    /* Get val of global variable (pointer) */
                    let address_data = match dst_var_value {
                        value::Value::PointerValue(value) => value.val,
                        _ => panic!("Value of global Variable must be a pointer value!"),
                    };

                    /* Check type */
                    assert!(pointee_ty == dst.as_ref().typed());

                    /* Create temporary dst_value */
                    let mut dst_value = value::Value::new(address_data, pointee_ty);

                    /* Update value */
                    let src_value = value::Value::from(dst.clone());
                    value::Value::assign_val(&mut dst_value, &src_value);
                    self.write_value(&dst_value);

                    /* Update processed list */
                    processed_global_vars.insert(global_var);
                }
                crate::bitcode::operand::Operand::Function(_) => todo!("TODO: Implement me!"),
                crate::bitcode::operand::Operand::GlobalVariable(_) => todo!("TODO: Implement me!"),
                crate::bitcode::operand::Operand::LocalVariable(_) => {
                    panic!("Unable to initialize global variable from local variable!")
                }
            }
        }

        return Ok(());
    }

    /// Generate initialization function.
    ///
    /// ```llvm
    /// define dso_local void @__llvm_ir_jit_init() #0 {
    ///   %1 = alloca iXX, align 4
    ///   %2 = alloca i8**, align 8
    ///   store iXX <argc>, iXX* %1, align 4
    ///   %3 = inttoptr iYY <argv> to i8**
    ///   store i8** %3, i8*** %2, align 8
    ///   %4 = load iXX, iXX* %1, align 4
    ///   %5 = load i8**, i8*** %2, align 8
    ///   %6 = call iXX @main(iXX noundef %4, i8** noundef %5)
    ///   %7 = trunc iXX %6 to i8
    ///   store i8 %7, i8* @__llvm_ir_jit_result, align 1
    ///   ret void
    /// }
    /// ```
    ///
    /// * `return_value_variable`: Global return value variable.
    /// * `argc_variable`: `argc` variable.
    /// * `argv_variable`: `argv` variable.
    fn generate_initalization_function(
        &mut self,
        return_value_variable: global_variable::GlobalVariableRef,
        argc_variable: constant::ConstantRef,
        argv_variable: constant::ConstantRef,
        main: function::FunctionRef,
    ) -> Result<function::FunctionRef, error::JitError> {
        /* Genreate empty function */
        let mut function = function::Function::new(
            "__llvm_ir_jit_init".to_string(),
            Vec::new(),
            ty::TypeRef::new(ty::Type::Function {
                variadic: false,
                ret_ty: ty::TypeRef::new(ty::Type::Void),
                param_tys: Vec::new(),
            }),
            codes::calling_convention::CallingConventionCode::CCC,
            false,
            codes::linkage_code::LinkageCode::External,
            codes::visibility_code::VisibilityCode::Default,
            codes::unnamed_addr_code::UnnamedAddrCode::UnnamedAddr,
            codes::dll_storage_class_clode::DLLStorageClassCode::Default,
            0,
            codes::preemption_specifier_code::PreemptionSpecifierCode::DSOLocal,
            Vec::new(),
            Vec::new(),
        );

        /* Prepare `int` type (used as `iXX`) */
        let int_ty = argc_variable.as_ref().typed();
        /* Prepare `int*` type (used as `iXX*`) */
        let int_ptr_ty = ty::TypeRef::new(ty::Type::Pointer {
            ty: int_ty.clone(),
            addr_space: 0,
        });
        /* Prepare `int**` type (used as `iXX**`) */
        let int_ptr_ptr_ty = ty::TypeRef::new(ty::Type::Pointer {
            ty: int_ptr_ty.clone(),
            addr_space: 0,
        });
        /* Prepare `u8` */
        let char_ty = ty::TypeRef::new(ty::Type::Integer { width: 8 });
        /* Prepare `u8*` */
        let char_ptr_ty = ty::TypeRef::new(ty::Type::Pointer {
            ty: char_ty.clone(),
            addr_space: 0,
        });
        /* Prepare `u8**` */
        let char_ptr_ptr_ty = ty::TypeRef::new(ty::Type::Pointer {
            ty: char_ptr_ty,
            addr_space: 0,
        });
        /* Prepare `u8***` */
        let char_ptr_ptr_ptr_ty = ty::TypeRef::new(ty::Type::Pointer {
            ty: char_ptr_ptr_ty.clone(),
            addr_space: 0,
        });

        /* Generate `%1 = alloca iXX, align 4` */
        let dst_operand = function
            .alloc_local_variable(ty::TypeRef::new(ty::Type::OpaquePointer { addr_space: 0 }))
            .unwrap();
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let src_operand = constant::ConstantRef::new(constant::Constant::Integer {
            ty: int_ty.clone(),
            value: 1,
        });
        let src_operand = operand::Operand::Constant(src_operand);
        let instruction = alloca::Alloca {
            pc: self.bitcode.allocate_pc(),
            ty: int_ptr_ty.clone(),
            dst_operand: dst_operand.clone(),
            src_operand,
            alignment: 4,
        };
        let instruction = bitcode_instruction::Instruction::Alloca(instruction);
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);
        let local_var_1 = dst_operand;

        /* Generate `%2 = alloca i8**, align 8` */
        let dst_operand = function
            .alloc_local_variable(ty::TypeRef::new(ty::Type::OpaquePointer { addr_space: 0 }))
            .unwrap();
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let src_operand = constant::ConstantRef::new(constant::Constant::Integer {
            ty: int_ty.clone(),
            value: 1,
        });
        let src_operand = operand::Operand::Constant(src_operand);
        let instruction = alloca::Alloca {
            pc: self.bitcode.allocate_pc(),
            ty: char_ptr_ptr_ptr_ty.clone(),
            dst_operand: dst_operand.clone(),
            src_operand,
            alignment: 8,
        };
        let instruction = bitcode_instruction::Instruction::Alloca(instruction);
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);
        let local_var_2 = dst_operand;

        /* store iXX <argc>, iXX* %1, align 4 */
        let instruction = bitcode_instruction::Instruction::Store(store::Store {
            pc: self.bitcode.allocate_pc(),
            dst_operand: local_var_1.clone(),
            src_operand: operand::Operand::Constant(argc_variable),
            alignment: 4,
            volatile: false,
        });
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);

        /* %3 = inttoptr iYY <argv> to i8** */
        let dst_operand = function
            .alloc_local_variable(char_ptr_ptr_ty.clone())
            .unwrap();
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let instruction = bitcode_instruction::Instruction::CastOp(cast_op::CastOp {
            pc: self.bitcode.allocate_pc(),
            dst_ty: dst_operand.typed(),
            src_ty: argv_variable.typed(),
            dst_operand: dst_operand.clone(),
            src_operand: operand::Operand::Constant(argv_variable.clone()),
            opcode: codes::opcode::CastOpcode::IntToPtr,
        });
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);
        let local_var_3 = dst_operand;

        /* store i8** %3, i8*** %2, align 8 */
        let instruction = bitcode_instruction::Instruction::Store(store::Store {
            pc: self.bitcode.allocate_pc(),
            dst_operand: local_var_2.clone(),
            src_operand: local_var_3.clone(),
            alignment: 8,
            volatile: false,
        });
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);

        /* %4 = load iXX, iXX* %1, align 4 */
        let dst_operand = function.alloc_local_variable(int_ty.clone()).unwrap();
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let instruction = bitcode_instruction::Instruction::Load(load::Load {
            pc: self.bitcode.allocate_pc(),
            dst_operand: dst_operand.clone(),
            src_operand: local_var_1.clone(),
            alignment: 4,
            volatile: false,
        });
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);
        let local_var_4 = dst_operand;

        /* %5 = load i8**, i8*** %2, align 8 */
        let dst_operand = function
            .alloc_local_variable(int_ptr_ptr_ty.clone())
            .unwrap();
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let instruction = bitcode_instruction::Instruction::Load(load::Load {
            pc: self.bitcode.allocate_pc(),
            dst_operand: dst_operand.clone(),
            src_operand: local_var_2.clone(),
            alignment: 4,
            volatile: false,
        });
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);
        let local_var_5 = dst_operand;

        /* %6 = call iXX @main(iXX noundef %4, i8** noundef %5) */
        let dst_operand = function.alloc_local_variable(int_ty.clone()).unwrap();
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let instruction = bitcode_instruction::Instruction::Call(call::Call {
            pc: self.bitcode.allocate_pc(),
            ty: main.as_ref().typed(),
            func: operand::Operand::Function(main.clone()),
            dst_operand: Some(dst_operand.clone()),
            parameters: vec![local_var_4.clone(), local_var_5.clone()],
            variadic: false,
            call_markers: vec![codes::opcode::CallMarkersFlag::CConv],
        });
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);
        let local_var_6 = dst_operand;

        /* %7 = trunc iXX %6 to i8 */
        let dst_operand = function.alloc_local_variable(char_ty.clone()).unwrap();
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let instruction = bitcode_instruction::Instruction::CastOp(cast_op::CastOp {
            pc: self.bitcode.allocate_pc(),
            dst_ty: char_ty.clone(),
            src_ty: int_ty.clone(),
            dst_operand: dst_operand.clone(),
            src_operand: local_var_6.clone(),
            opcode: codes::opcode::CastOpcode::Trunc,
        });
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);
        let local_var_7 = dst_operand;

        /* store i8 %7, i8* @__llvm_ir_jit_result, align 1 */
        let instruction = bitcode_instruction::Instruction::Store(store::Store {
            pc: self.bitcode.allocate_pc(),
            dst_operand: operand::Operand::GlobalVariable(return_value_variable),
            src_operand: local_var_7.clone(),
            alignment: 1,
            volatile: false,
        });
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);

        /* ret void */
        let instruction = bitcode_instruction::Instruction::Ret(ret::Ret {
            pc: self.bitcode.allocate_pc(),
            operand: None,
        });
        let instruction = bitcode_instruction::InstructionRef::new(instruction);
        self.bitcode.instructions.push(instruction.clone());
        function.add_instruction(instruction);

        /* Finish function definition */
        let function = function::FunctionRef::new(function);
        self.functions.push(function.clone());

        /* Calculate stack frame */
        let stack_frame = stack_frame::StackFrame::new(function.clone());
        self.stack_frames.insert(function.clone(), stack_frame);

        return Ok(function);
    }

    /// Interpret next instruction.
    ///
    /// Interpret the next instruction as specified by the current `self.pc`.
    fn interpret_next_instruction(&mut self) -> Result<(), error::JitError> {
        /* Step 1: Fetch next instruction */
        let instruction = match self.bitcode.instructions.get(self.pc) {
            Some(instruction) => instruction.clone(),
            None => {
                let error = error::JitError::InvalidPC;
                log::error!(
                    "Unable to fetch next instruction (PC: {}): {}",
                    stringify_address!(self.pc),
                    error
                );
                return Err(error);
            }
        };
        let pc = instruction.get_pc();

        log::info!("Executing: {}", instruction);

        /* Step 2: Recalculate currently executed basic block in case of previous call */
        if pc > 0 {
            if let Some(prev_instruction) = self.bitcode.instructions.get(pc - 1) {
                if let bitcode_instruction::Instruction::Call(_) = &*prev_instruction.as_ref() {
                    let basic_block = match self.lookup_basic_block(pc) {
                        Some(basic_block) => basic_block,
                        None => {
                            let error = error::JitError::InvalidPC;
                            log::error!(
                                "Unable to lookup current basic block (PC: {}): {}",
                                stringify_address!(pc),
                                error
                            );
                            return Err(error);
                        }
                    };

                    self.curr_basic_block = basic_block;
                }
            };
        }

        /* Step 3: Update previously/currently executed basic block */
        let basic_block = match self.lookup_basic_block(pc) {
            Some(basic_block) => basic_block,
            None => {
                let error = error::JitError::InvalidPC;
                log::error!(
                    "Unable to lookup current basic block (PC: {}): {}",
                    stringify_address!(pc),
                    error
                );
                return Err(error);
            }
        };

        if basic_block != self.curr_basic_block {
            self.prev_basic_block = self.curr_basic_block;
            self.curr_basic_block = basic_block;
        }

        /* Step 4: Execute instruction */
        let result = match &*instruction.as_ref() {
            bitcode_instruction::Instruction::Alloca(instr) => self.interpret_alloca(instr),
            bitcode_instruction::Instruction::Store(instr) => self.interpret_store(instr),
            bitcode_instruction::Instruction::Load(instr) => self.interpret_load(instr),
            bitcode_instruction::Instruction::Ret(instr) => self.interpret_ret(instr),
            bitcode_instruction::Instruction::Call(instr) => self.interpret_call(instr),
            bitcode_instruction::Instruction::DebugLoc(instr) => self.interpret_debug_loc(instr),
            bitcode_instruction::Instruction::ICmp(instr) => self.interpret_icmp(instr),
            bitcode_instruction::Instruction::Br(instr) => self.interpret_br(instr),
            bitcode_instruction::Instruction::BinOp(instr) => self.interpret_bin_op(instr),
            bitcode_instruction::Instruction::CastOp(instr) => self.interpret_cast_op(instr),
            bitcode_instruction::Instruction::Gep(instr) => self.interpret_gep(instr),
            bitcode_instruction::Instruction::Phi(instr) => self.interpret_phi(instr),
            bitcode_instruction::Instruction::Switch(instr) => self.interpret_switch(instr),
            bitcode_instruction::Instruction::Unreachable(_instr) => {
                todo!("TODO: Handle 'unreachable' instruction")
            }
            bitcode_instruction::Instruction::Select(_instr) => {
                todo!("TODO: Handle 'select' instruction")
            }
        };

        return result;
    }

    /// Lookup function for given program counter
    ///
    /// * `pc`: Program counter
    pub(in crate::interpreter) fn lookup_function(
        &self,
        pc: usize,
    ) -> Option<function::FunctionRef> {
        match self
            .functions
            .binary_search_by(|f| f.as_ref().instructions.first().unwrap().get_pc().cmp(&pc))
        {
            Ok(idx) => Some(self.functions[idx].clone()),
            Err(idx) => {
                /* No suitable function found */
                if idx == 0 {
                    return None;
                }

                /* Look up PC referes to another instruction of the function */
                let function_candidate = &self.functions[idx - 1];
                if idx
                    < function_candidate
                        .as_ref()
                        .instructions
                        .first()
                        .unwrap()
                        .get_pc()
                        + function_candidate.as_ref().instructions.len()
                {
                    return Some(function_candidate.clone());
                }

                /* No matching function found */
                return None;
            }
        }
    }

    /// Lookup basic block for given program counter
    ///
    /// * `pc`: Program counter
    pub(in crate::interpreter) fn lookup_basic_block(&self, pc: usize) -> Option<BasicBlockID> {
        let function = self.lookup_function(pc)?;

        for basic_block in function.as_ref().basic_blocks.iter() {
            let first_instruction = match basic_block.as_ref().instructions.first() {
                Some(first_instruction) => first_instruction.clone(),
                None => continue,
            };

            let last_instruction = match basic_block.as_ref().instructions.last() {
                Some(last_instruction) => last_instruction.clone(),
                None => continue,
            };

            if first_instruction.get_pc() <= pc && pc <= last_instruction.get_pc() {
                return Some(basic_block.as_ref().get_id());
            }
        }

        None
    }

    /// Read raw value from data/stack memory.
    ///
    /// * `ptr`: Source pointer.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    pub(in crate::interpreter) fn read_raw_value<T>(&self, ptr: *const T) -> T {
        let size = size_of::<T>();
        let alignment = size_of::<T>();

        /* Check alignment */
        if ptr.align_offset(alignment) != 0 {
            log::warn!(
                "Potential unaligned memory access! Pointer: {}, Type: {}",
                stringify_address! {ptr},
                type_name::<T>()
            );
        }

        /* Check bounds */
        let start = ptr.cast::<u8>();
        let end = unsafe { ptr.cast::<u8>().add(size) };

        let stack_start = self.stack_mem.0 as *const u8;
        let stack_end = unsafe { stack_start.add(self.stack_mem.1.size()) };

        let data_start = self.data_mem.0 as *const u8;
        let data_end = unsafe { data_start.add(self.data_mem.1.size()).cast::<u8>() };

        if (stack_start <= start && start < stack_end) && (stack_start < end && end <= stack_end) {
            return unsafe { ptr.read_unaligned() };
        }

        if (data_start <= start && start < data_end) && (data_start < end && end <= data_end) {
            return unsafe { ptr.read_unaligned() };
        }

        panic!(
            "Potential out-of-bounds read:\nptr: {},\nstack: {} - {},\ndata: {} - {}",
            stringify_address!(ptr),
            stringify_address!(stack_start),
            stringify_address!(stack_end),
            stringify_address!(data_start),
            stringify_address!(data_end)
        );
    }

    /// Read value from data/stack memory.
    ///
    /// * `value`: Value abstraction.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    pub(in crate::interpreter) fn read_value(&self, value: &mut value::Value) {
        log::trace!("Reading {}", stringify_address!(value.as_ptr()));
        match value {
            value::Value::FloatValue(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::DoubleValue(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::BoolValue(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::Int8Value(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::Int16Value(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::Int32Value(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::Int64Value(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::PointerValue(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::ArrayValue(value) => {
                for val in value.vals.iter_mut() {
                    self.read_value(val);
                }
            }
            value::Value::StructValue(value) => {
                for val in value.vals.iter_mut() {
                    self.read_value(val);
                }
            }
        }
    }

    /// Write raw value to data/stack memory.
    ///
    /// * `t`: Source value.
    /// * `ptr`: Destination pointer.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    pub(in crate::interpreter) fn write_raw_value<T>(&self, t: T, ptr: *mut T) {
        let size = size_of::<T>();
        let alignment = size_of::<T>();

        /* Check alignment */
        if ptr.align_offset(alignment) != 0 {
            log::warn!(
                "Potential unaligned memory access! Pointer: {}, Type: {}",
                stringify_address!(ptr),
                type_name::<T>()
            );
        }

        /* Check bounds */
        let start = ptr.cast::<u8>();
        let end = unsafe { ptr.cast::<u8>().add(size) };

        let stack_start = self.stack_mem.0;
        let stack_end = unsafe { stack_start.add(self.stack_mem.1.size()) };

        let data_start = self.data_mem.0;
        let data_end = unsafe { data_start.add(self.data_mem.1.size()).cast::<u8>() };

        if (stack_start <= start && start < stack_end) && (stack_start < end && end <= stack_end) {
            unsafe { ptr.write_unaligned(t) };
        } else if (data_start <= start && start < data_end) && (data_start < end && end <= data_end)
        {
            unsafe { ptr.write_unaligned(t) };
        } else {
            panic!(
                "Potential out-of-bounds write:\nptr: {},\nstack: {} - {},\ndata: {} - {}",
                stringify_address!(ptr),
                stringify_address!(stack_start),
                stringify_address!(stack_end),
                stringify_address!(data_start),
                stringify_address!(data_end)
            );
        }
    }

    /// Write value to data/stack memory.
    ///
    /// * `value`: Value abstraction.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    pub(in crate::interpreter) fn write_value(&self, value: &value::Value) {
        log::trace!("Writing {}", value);
        match value {
            value::Value::FloatValue(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::DoubleValue(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::BoolValue(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::Int8Value(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::Int16Value(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::Int32Value(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::Int64Value(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::PointerValue(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::ArrayValue(value) => {
                for value in value.vals.iter() {
                    self.write_value(value);
                }
            }
            value::Value::StructValue(value) => {
                for value in value.vals.iter() {
                    self.write_value(value);
                }
            }
        }
    }

    /// Write raw value to data/stack memory.
    ///
    /// * `t`: Source value.
    /// * `ptr`: Destination pointer.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    pub(in crate::interpreter) fn memcpy(&self, dst: *mut u8, src: *const u8, size: usize) {
        /* Check bounds */
        let dst_start = dst;
        let dst_end = unsafe { dst_start.add(size) };

        let src_start: *mut u8 = src.cast_mut();
        let src_end = unsafe { src_start.add(size) };

        let stack_start = self.stack_mem.0;
        let stack_end = unsafe { stack_start.add(self.stack_mem.1.size()) };

        let data_start = self.data_mem.0;
        let data_end = unsafe { data_start.add(self.data_mem.1.size()).cast::<u8>() };

        let mut dst_valid = false;
        dst_valid |= stack_start <= dst_start
            && dst_start < stack_end
            && stack_start < dst_end
            && dst_end <= stack_end;
        dst_valid |= data_start <= dst_start
            && dst_start < data_end
            && data_start < dst_end
            && dst_end <= data_end;

        let mut src_valid = false;
        src_valid |= stack_start <= src_start
            && src_start < stack_end
            && stack_start < src_end
            && src_end <= stack_end;
        src_valid |= data_start <= src_start
            && src_start < data_end
            && data_start < src_end
            && src_end <= data_end;

        if !dst_valid {
            panic!(
                "Potential out-of-bounds read:\nptr-range: {} - {},\nstack: {} - {},\ndata: {} - {}",
                stringify_address!(src_start),
                stringify_address!(src_end),
                stringify_address!(stack_start),
                stringify_address!(stack_end),
                stringify_address!(data_start),
                stringify_address!(data_end)
            );
        }

        if !src_valid {
            panic!(
                "Potential out-of-bounds read:\nptr-range: {} - {},\nstack: {} - {},\ndata: {} - {}",
                stringify_address!(src_start),
                stringify_address!(src_end),
                stringify_address!(stack_start),
                stringify_address!(stack_end),
                stringify_address!(data_start),
                stringify_address!(data_end)
            );
        }

        unsafe { copy(src, dst, size) };
    }
}

impl Drop for Interpreter {
    fn drop(&mut self) {
        unsafe {
            dealloc(self.stack_mem.0, self.stack_mem.1);
            dealloc(self.data_mem.0, self.data_mem.1);
        }
    }
}
