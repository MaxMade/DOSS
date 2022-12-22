#![cfg(test)]

use crate::tests::common;

use std::io::Write;
use std::{fs, process, path};

use crate::bitcode;
use crate::bitcode::health_check::CheckHealth;

macro_rules! validate_ir {
    ($fn_name:ident,$test_name:ident) => {
        #[test]
        fn $fn_name() {
            /* Prepare (optional) logging */
            common::init();

            /* Read input file */
            let input = std::fs::read(format!("./tests_inputs/{}/test.bc", stringify!($test_name))).unwrap();
            /* Create bitstream reader */
            let mut bitreader = bitcode::bitreader::BitReader::new(input);

            /* Parse bitcode file */
            let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
            assert!(bitcode.is_ok());
            let bitcode = bitcode.unwrap();

            /* Check health */
            assert!(bitcode.check_health().is_ok());

            /* Dump parsed IR */
            let _ = std::fs::create_dir("tests_outputs/");
            let output_path = format!("tests_outputs/{}.ll", stringify!($test_name));
            let mut output_writer = fs::File::create(&output_path).unwrap();
            bitcode.dump_ir(&mut output_writer);
            output_writer.flush().unwrap();

            /* Try to compile output */
            let output = process::Command::new("clang")
                .args(vec!["-emit-llvm", "-c", output_path.as_str(), "-o", "/dev/null"])
                .stderr(process::Stdio::piped())
                .output();
            assert!(output.is_ok());

            let output = output.unwrap();
            assert!(
                output.status.success(),
                "Compiling failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

validate_ir!(validate_ir_main_return_0, main_return_0);
validate_ir!(validate_ir_main_add_signed, main_add_signed);
validate_ir!(validate_ir_main_add_signed_overflow, main_add_signed_overflow);
validate_ir!(validate_ir_main_add_signed_underflow, main_add_signed_underflow);
validate_ir!(validate_ir_main_add_unsigned, main_add_unsigned);
validate_ir!(validate_ir_main_add_unsigned_overflow, main_add_unsigned_overflow);
