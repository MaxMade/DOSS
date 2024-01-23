extern crate std;

use llvm_ir_parser::parser::bit_reader::BitReader;
use llvm_ir_parser::parser::bitcode_reader::BitcodeReader;

use crate::jit::JITCompiler;
use crate::passes::manager::PassManager;
use crate::passes::transformations::lowering::LoweringPass;
use crate::tests::common;
use crate::tests::common::WriteAdapter;

macro_rules! lowering {
    ($fn_name:ident, $test_name:ident) => {
        #[test]
        fn $fn_name() {
            // Prepare (optional) logging
            common::init();

            // Read input file
            let input = std::fs::read(std::format!(
                "./test_inputs/{}/test.bc",
                stringify!($test_name)
            ))
            .unwrap();

            // Create output directory
            let _ = std::fs::create_dir("./test_outputs");
            let output = std::format!("./test_outputs/{}.lc", stringify!($test_name));

            // Create bitstream reader
            let bit_reader = BitReader::new(&input[..]);

            /* Parse bitcode file */
            let mut bitcode_reader = BitcodeReader::new(bit_reader, false);
            let bitcode = bitcode_reader.parse();
            assert!(bitcode.is_ok());
            let bitcode = bitcode.unwrap();

            // Prepare pass manager
            let mut pass_manager = PassManager::new();

            let lowering_pass = LoweringPass::new();
            pass_manager.register_pass(lowering_pass);

            // Prepare JIT
            let mut jit = JITCompiler::new(bitcode);

            // Run passes
            pass_manager.run_passes(&mut jit).unwrap();

            let mut writer = WriteAdapter::new(
                std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .create(true)
                    .open(output)
                    .unwrap(),
            );
            jit.dump_lowered_code(&mut writer);
        }
    };
}

lowering!(lowering_main_return_42, main_return_42);
lowering!(lowering_main_for_loop, main_for_loop);
lowering!(lowering_main_fibonacci, main_fibonacci);
lowering!(lowering_main_switch, main_switch);
lowering!(lowering_main_phi, main_phi);
lowering!(lowering_main_if_else, main_if_else);
lowering!(lowering_main_return_argc, main_return_argc);
