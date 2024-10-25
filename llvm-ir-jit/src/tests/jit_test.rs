#![cfg(test)]

extern crate std;

use std::fs;
use std::path::Path;
use std::string::String;
use std::vec::Vec;

use crate::assembler::user_allocator::DefaultUserspaceAllocator;
use crate::assembler::user_assembler::UserspaceAssembler;
use crate::jit::JITCompiler;
use crate::passes::analysis::cfg::CFGPass;
use crate::passes::analysis::def_use::DefinitionUsesPass;
use crate::passes::analysis::dfs::DFSPass;
use crate::passes::analysis::dom::DomTreePass;
use crate::passes::analysis::lifetime::LifetimePass;
use crate::passes::analysis::loops::LoopsPass;
use crate::passes::manager::PassManager;
use crate::passes::transformations::asm_gen::AsmGenPass;
use crate::passes::transformations::calling_convention::CallingConventionPass;
use crate::passes::transformations::dce::DCEPass;
use crate::passes::transformations::intrinsics::IntrinsicPass;
use crate::passes::transformations::linear_scan::LinearScanPass;
use crate::passes::transformations::lowering::LoweringPass;
use crate::passes::transformations::post_simplifications::PostSimplificationPass;
use crate::passes::transformations::pre_simplifications::PreSimplificationPass;
use crate::tests::common;

type UserspaceJITCompiler =
    JITCompiler<DefaultUserspaceAllocator, UserspaceAssembler<DefaultUserspaceAllocator>>;

use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

macro_rules! jit {
    ($fn_name:ident, $test_name:ident, $version:expr, $args:expr, $exit_value:expr) => {
        #[test]
        fn $fn_name() {
            // Prepare (optional) logging
            common::init();

            // Get suffix based on version (dbg/opt/...)
            let version: Option<&str> = $version;
            let suffix = match version {
                Some(suffix) => std::format!("-{}", suffix),
                None => String::new(),
            };
            let ignore_metadata = version != Some("dbg");

            let input_bc_str =
                std::format!("./test_inputs/{}/test{}.bc", stringify!($test_name), suffix);
            let input_bc_path = Path::new(input_bc_str.as_str());

            let output_txt_str = std::format!("./test_outputs/{}.txt", stringify!($fn_name));
            let output_txt_path = Path::new(output_txt_str.as_str());

            // Read input file
            log::info!("{}: Read input file {}", stringify!($fn_name), input_bc_str);
            let input = fs::read(input_bc_path).expect("Unable to read input file");

            // Create bitstream reader
            log::info!("{}: Create bitstream reader", stringify!($fn_name));
            let bit_reader = BitReader::new(&input[..]);

            // Parse bitcode file
            log::info!("{}: Parse bitcode", stringify!($fn_name));
            let mut bitcode_reader = BitcodeReader::new(bit_reader, ignore_metadata);
            let bitcode = bitcode_reader.parse();
            assert!(bitcode.is_ok());
            let bitcode = bitcode.expect("Unable to process bitcode");

            // Open output file
            log::info!("{}: Open output file", stringify!($fn_name));
            let _ = fs::create_dir_all(
                output_txt_path
                    .parent()
                    .expect("Unable to create output directory"),
            );

            // Create JIT
            log::info!("{}: Prepare JITCompiler instance", stringify!($fn_name));
            let allocator =
                DefaultUserspaceAllocator::new().expect("Unable to initialize allocator");
            let mut jit = UserspaceJITCompiler::new(bitcode, allocator)
                .expect("Unable to create JIT compiler instance");

            // Register passes
            let mut pass_manager = PassManager::new();

            let lowering_pass = LoweringPass::new();
            pass_manager.register_pass(lowering_pass);

            let def_uses_pass = DefinitionUsesPass::new();
            pass_manager.register_pass(def_uses_pass);

            let pre_simplification_pass = PreSimplificationPass::new();
            pass_manager.register_pass(pre_simplification_pass);

            let cfg_pass = CFGPass::new();
            pass_manager.register_pass(cfg_pass);

            let dce_pass = DCEPass::new();
            pass_manager.register_pass(dce_pass);

            let dfs_pass = DFSPass::new();
            pass_manager.register_pass(dfs_pass);

            let dom_pass = DomTreePass::new();
            pass_manager.register_pass(dom_pass);

            let loop_pass = LoopsPass::new();
            pass_manager.register_pass(loop_pass);

            let lifetime_pass = LifetimePass::new();
            pass_manager.register_pass(lifetime_pass);

            let linear_scan = LinearScanPass::new();
            pass_manager.register_pass(linear_scan);

            let calling_convention = CallingConventionPass::new();
            pass_manager.register_pass(calling_convention);

            let asm_gen = AsmGenPass::new();
            pass_manager.register_pass(asm_gen);

            let intrinsic_pass = IntrinsicPass::new();
            pass_manager.register_pass(intrinsic_pass);

            let post_simplification_pass = PostSimplificationPass::new();
            pass_manager.register_pass(post_simplification_pass);

            // Run passes
            pass_manager
                .run_passes(&mut jit)
                .expect("Unable to run JIT");

            // Run JIT
            let args: &[&str] = $args;
            let mut args: Vec<&str> = Vec::from(args);
            args.insert(0, "test");
            let result = jit.run(args.iter().map(|arg| *arg));
            match result {
                Ok(code) => assert!(code as u8 == $exit_value),
                Err(error) => panic!("Unable to execute JIT: {}", error),
            };

            // TODO: Compare output
        }
    };
}

jit!(main_return_42, main_return_42, None, &[], 42);

jit!(main_return_42_dbg, main_return_42, Some("dbg"), &[], 42);

jit!(main_return_42_opt, main_return_42, Some("opt"), &[], 42);

jit!(main_for_loop, main_for_loop, None, &[], 8);

jit!(main_for_loop_dbg, main_for_loop, Some("dbg"), &[], 8);

jit!(main_for_loop_opt, main_for_loop, Some("opt"), &[], 8);

jit!(main_if_else_0, main_if_else, None, &[], 1);

jit!(main_if_else_dbg_0, main_if_else, Some("dbg"), &[], 1);

jit!(main_if_else_opt_0, main_if_else, Some("opt"), &[], 1);

jit!(main_if_else_1, main_if_else, None, &["foo"], 2);

jit!(main_if_else_dbg_1, main_if_else, Some("dbg"), &["foo"], 2);

jit!(main_if_else_opt_1, main_if_else, Some("opt"), &["foo"], 2);

jit!(main_if_else_2, main_if_else, None, &["foo", "bar"], 2);

jit!(
    main_if_else_dbg_2,
    main_if_else,
    Some("dbg"),
    &["foo", "bar"],
    2
);

jit!(
    main_if_else_opt_2,
    main_if_else,
    Some("opt"),
    &["foo", "bar"],
    2
);

jit!(main_switch_0, main_switch, None, &[], 42);

jit!(main_switch_dbg_0, main_switch, Some("dbg"), &[], 42);

jit!(main_switch_opt_0, main_switch, Some("opt"), &[], 42);

jit!(main_switch_1, main_switch, None, &["foo"], 64);

jit!(main_switch_dbg_1, main_switch, Some("dbg"), &["foo"], 64);

jit!(main_switch_opt_1, main_switch, Some("opt"), &["foo"], 64);

jit!(main_call, main_call, None, &[], 3);

jit!(main_call_dbg, main_call, Some("dbg"), &[], 3);

jit!(main_call_opt, main_call, Some("opt"), &[], 3);

jit!(main_return_argc_0, main_return_argc, None, &[], 1);

jit!(
    main_return_argc_dbg_0,
    main_return_argc,
    Some("dbg"),
    &[],
    1
);

jit!(
    main_return_argc_opt_0,
    main_return_argc,
    Some("opt"),
    &[],
    1
);

jit!(
    main_return_argc_1,
    main_return_argc,
    None,
    &["foo", "bar"],
    3
);

jit!(
    main_return_argc_dbg_1,
    main_return_argc,
    Some("dbg"),
    &["foo", "bar"],
    3
);

jit!(
    main_return_argc_opt_1,
    main_return_argc,
    Some("opt"),
    &["foo", "bar"],
    3
);

jit!(main_add, main_add, None, &["foo", "bar"], 6);

jit!(main_add_dbg, main_add, Some("dbg"), &["foo", "bar"], 6);

jit!(main_add_opt, main_add, Some("opt"), &["foo", "bar"], 6);

jit!(main_sub, main_sub, None, &["foo", "bar"], 78);

jit!(main_sub_dbg, main_sub, Some("dbg"), &["foo", "bar"], 78);

jit!(main_sub_opt, main_sub, Some("opt"), &["foo", "bar"], 78);

jit!(main_mul, main_mul, None, &["foo", "bar"], 189);

jit!(main_mul_dbg, main_mul, Some("dbg"), &["foo", "bar"], 189);

jit!(main_mul_opt, main_mul, Some("opt"), &["foo", "bar"], 189);

jit!(main_or, main_or, None, &["foo"], 11);

jit!(main_or_dbg, main_or, Some("dbg"), &["foo"], 11);

jit!(main_or_opt, main_or, Some("opt"), &["foo"], 11);

jit!(main_xor, main_xor, None, &["foo"], 11);

jit!(main_xor_dbg, main_xor, Some("dbg"), &["foo"], 11);

jit!(main_xor_opt, main_xor, Some("opt"), &["foo"], 11);

jit!(main_array, main_array, None, &["foo"], 3);

jit!(main_array_dbg, main_array, Some("dbg"), &["foo"], 3);

jit!(main_array_opt, main_array, Some("opt"), &["foo"], 3);

jit!(main_struct, main_struct, None, &["foo"], 74);

jit!(main_struct_dbg, main_struct, Some("dbg"), &["foo"], 74);

jit!(main_struct_opt, main_struct, Some("opt"), &["foo"], 74);

jit!(main_trunc, main_trunc, None, &["foo"], 0xc2);

jit!(main_trunc_dbg, main_trunc, Some("dbg"), &["foo"], 0xc2);

jit!(main_trunc_opt, main_trunc, Some("opt"), &["foo"], 0xc2);

jit!(main_fibonacci, main_fibonacci, None, &["foo"], 55);

jit!(
    main_fibonacci_dbg,
    main_fibonacci,
    Some("dbg"),
    &["foo"],
    55
);

jit!(
    main_fibonacci_opt,
    main_fibonacci,
    Some("opt"),
    &["foo"],
    55
);

jit!(main_global_var, main_global_var, None, &["foo"], 42);

jit!(
    main_global_var_dbg,
    main_global_var,
    Some("dbg"),
    &["foo"],
    42
);

jit!(
    main_global_var_opt,
    main_global_var,
    Some("opt"),
    &["foo"],
    42
);

jit!(
    main_global_var_array,
    main_global_var_array,
    None,
    &["foo"],
    3
);

jit!(
    main_global_var_array_dbg,
    main_global_var_array,
    Some("dbg"),
    &["foo"],
    3
);

jit!(
    main_global_var_array_opt,
    main_global_var_array,
    Some("opt"),
    &["foo"],
    3
);

jit!(
    main_global_var_struct,
    main_global_var_struct,
    None,
    &["foo"],
    6
);

jit!(
    main_global_var_struct_dbg,
    main_global_var_struct,
    Some("dbg"),
    &["foo"],
    6
);

jit!(
    main_global_var_struct_opt,
    main_global_var_struct,
    Some("opt"),
    &["foo"],
    6
);

jit!(main_fn_ptr, main_fn_ptr, None, &["foo"], 42);

jit!(main_fn_ptr_dbg, main_fn_ptr, Some("dbg"), &["foo"], 42);

jit!(main_fn_ptr_opt, main_fn_ptr, Some("opt"), &["foo"], 42);

jit!(intrinsic_memcpy, intrinsic_memcpy, None, &["foo"], 55);

jit!(
    intrinsic_memcpy_dbg,
    intrinsic_memcpy,
    Some("dbg"),
    &["foo"],
    55
);

jit!(
    intrinsic_memcpy_opt,
    intrinsic_memcpy,
    Some("opt"),
    &["foo"],
    55
);

jit!(bubble_sort_generic, bubble_sort_generic, None, &["foo"], 3);

jit!(
    bubble_sort_generic_dbg,
    bubble_sort_generic,
    Some("dbg"),
    &["foo"],
    3
);

jit!(main_strlen, main_strlen, None, &["foo"], 3);

jit!(main_strlen_dbg, main_strlen, Some("dbg"), &["foo"], 3);

jit!(main_strlen_opt, main_strlen, Some("opt"), &["foo"], 3);

jit!(
    main_strlen_extended,
    main_strlen_extended,
    None,
    &["foo", "bar", "baz"],
    9
);

jit!(
    main_strlen_extended_dbg,
    main_strlen_extended,
    Some("dbg"),
    &["foo", "bar", "baz"],
    9
);

jit!(
    main_strlen_extended_opt,
    main_strlen_extended,
    Some("opt"),
    &["foo", "bar", "baz"],
    9
);

jit!(main_strcmp_0, main_strcmp, None, &[], 254);

jit!(main_strcmp_0_dbg, main_strcmp, Some("dbg"), &[], 254);

jit!(main_strcmp_0_opt, main_strcmp, Some("opt"), &[], 254);

jit!(main_strcmp_1, main_strcmp, None, &["123", "321"], 255);

jit!(
    main_strcmp_1_dbg,
    main_strcmp,
    Some("dbg"),
    &["123", "321"],
    255
);

jit!(
    main_strcmp_1_opt,
    main_strcmp,
    Some("opt"),
    &["123", "321"],
    255
);

jit!(main_strcmp_2, main_strcmp, None, &["321", "123"], 1);

jit!(
    main_strcmp_2_dbg,
    main_strcmp,
    Some("dbg"),
    &["321", "123"],
    1
);

jit!(
    main_strcmp_2_opt,
    main_strcmp,
    Some("opt"),
    &["321", "123"],
    1
);

jit!(main_strcmp_3, main_strcmp, None, &["123", "123"], 0);

jit!(
    main_strcmp_3_dbg,
    main_strcmp,
    Some("dbg"),
    &["123", "123"],
    0
);

jit!(
    main_strcmp_3_opt,
    main_strcmp,
    Some("opt"),
    &["123", "123"],
    0
);

jit!(atoi_0, atoi, None, &["0"], 0);

jit!(atoi_0_dbg, atoi, Some("dbg"), &["0"], 0);

jit!(atoi_0_opt, atoi, Some("opt"), &["0"], 0);

jit!(atoi_1, atoi, None, &["42"], 42);

jit!(atoi_1_dbg, atoi, Some("dbg"), &["42"], 42);

jit!(atoi_1_opt, atoi, Some("opt"), &["42"], 42);

jit!(atoi_2, atoi, None, &["-2"], 254);

jit!(atoi_2_dbg, atoi, Some("dbg"), &["-2"], 254);

jit!(atoi_2_opt, atoi, Some("opt"), &["-2"], 254);

jit!(main_div, main_div, None, &["1", "2", "3",], 8);

jit!(main_div_dbg, main_div, Some("dbg"), &["1", "2", "3",], 8);

jit!(main_div_opt, main_div, Some("opt"), &["1", "2", "3",], 8);

// TODO: Multithreaded applications are currently unsupported
// jit!(jitty_spinlock, jitty_spinlock, None, &[], 156);
// jit!(jitty_spinlock_dbg, jitty_spinlock, Some("dbg"), &[], 156);
// jit!(jitty_spinlock_opt, jitty_spinlock, Some("opt"), &[], 156);

jit!(main_spilling, main_spilling, None, &[], 120);

jit!(parameter_on_stack, parameter_on_stack, None, &[], 36);

jit!(
    parameter_on_stack_dbg,
    parameter_on_stack,
    Some("dbg"),
    &[],
    36
);

jit!(
    parameter_on_stack_opt,
    parameter_on_stack,
    Some("opt"),
    &[],
    36
);

jit!(var_args, var_args, None, &[], 36);

jit!(var_args_dbg, var_args, Some("dbg"), &[], 36);

// TODO: This test case breaks an unstated assumption of the linear scan algorithm: A basic block,
// which is dominated by a loop, is logically placed in front of it. Thus, the lifetime analysis
// will reqort a wrong interval and, later on, the register allocation may reuse the allocated
// register.
//
// jit!(var_args_opt, var_args, Some("opt"), &[], 36);

// TODO: Multithreaded applications are currently unsupported
// jit!(jitty_ticketlock, jitty_ticketlock, None, &[], 156);
//
// jit!(
//     jitty_ticketlock_dbg,
//     jitty_ticketlock,
//     Some("dbg"),
//     &[],
//     156
// );
//
// jit!(
//     jitty_ticketlock_opt,
//     jitty_ticketlock,
//     Some("opt"),
//     &[],
//     156
// );

jit!(
    var_args_stack_alignment,
    var_args_stack_alignment,
    None,
    &[],
    0
);

jit!(
    var_args_stack_alignment_dbg,
    var_args_stack_alignment,
    Some("dbg"),
    &[],
    0
);

jit!(
    var_args_stack_alignment_opt,
    var_args_stack_alignment,
    Some("opt"),
    &[],
    0
);

jit!(main_assert, main_assert, None, &["42"], 42);

jit!(main_assert_dbg, main_assert, Some("dbg"), &["42"], 42);

jit!(main_assert_opt, main_assert, Some("opt"), &["42"], 42);

jit!(main_callbacks_0, main_callbacks, None, &[], 4);

jit!(main_callbacks_dbg_0, main_callbacks, Some("dbg"), &[], 4);

jit!(main_callbacks_opt_0, main_callbacks, Some("opt"), &[], 4);

jit!(main_callbacks_1, main_callbacks, None, &["foo"], 9);

jit!(
    main_callbacks_dbg_1,
    main_callbacks,
    Some("dbg"),
    &["foo"],
    9
);

jit!(
    main_callbacks_opt_1,
    main_callbacks,
    Some("opt"),
    &["foo"],
    9
);

jit!(main_128_byte_reg, main_128_byte_reg, None, &[], 66);

jit!(
    main_128_byte_reg_dbg,
    main_128_byte_reg,
    Some("dbg"),
    &[],
    66
);

// TODO: Requires support for aggregated constants in parser
// jit!(main_128_byte_reg_opt, main_128_byte_reg, Some("opt"), &[], 66);

jit!(intrinsic_memset, intrinsic_memset, None, &["foo"], 10);

jit!(
    intrinsic_memset_dbg,
    intrinsic_memset,
    Some("dbg"),
    &["foo"],
    10
);

jit!(
    intrinsic_memset_opt,
    intrinsic_memset,
    Some("opt"),
    &["foo"],
    10
);

jit!(main_int_ptr_casts, main_int_ptr_casts, None, &["42"], 2);

jit!(
    main_int_ptr_casts_dbg,
    main_int_ptr_casts,
    Some("dbg"),
    &["42"],
    2
);

jit!(
    main_int_ptr_casts_opt,
    main_int_ptr_casts,
    Some("opt"),
    &["42"],
    2
);

jit!(main_ptr_constants, main_ptr_constants, None, &[], 0);

jit!(
    main_ptr_constants_dbg,
    main_ptr_constants,
    Some("dbg"),
    &[],
    0
);

jit!(
    main_ptr_constants_opt,
    main_ptr_constants,
    Some("opt"),
    &[],
    0
);

jit!(main_nested_call, main_nested_call, None::<&str>, &[], 5);

jit!(main_nested_call_dbg, main_nested_call, Some("dbg"), &[], 5);

jit!(main_nested_call_opt, main_nested_call, Some("opt"), &[], 5);

jit!(
    jitty_struct_thread,
    jitty_struct_thread,
    None::<&str>,
    &["foo"],
    0
);

jit!(
    jitty_struct_thread_dbg,
    jitty_struct_thread,
    Some("dbg"),
    &["foo"],
    0
);

jit!(
    jitty_struct_thread_opt,
    jitty_struct_thread,
    Some("opt"),
    &["foo"],
    0
);

jit!(
    jitty_proc_fs_lookup,
    jitty_proc_fs_lookup,
    None::<&str>,
    &[],
    0
);

jit!(
    jitty_proc_fs_lookup_dbg,
    jitty_proc_fs_lookup,
    Some("dbg"),
    &[],
    0
);

jit!(
    jitty_proc_fs_lookup_opt,
    jitty_proc_fs_lookup,
    Some("opt"),
    &[],
    0
);

jit!(
    intrinsic_returnaddress,
    intrinsic_returnaddress,
    None::<&str>,
    &[],
    0
);

jit!(
    intrinsic_returnaddress_dbg,
    intrinsic_returnaddress,
    Some("dbg"),
    &[],
    0
);

jit!(
    intrinsic_returnaddress_opt,
    intrinsic_returnaddress,
    Some("opt"),
    &[],
    0
);
