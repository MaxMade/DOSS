#![cfg(test)]

use crate::tests::common;

use std::io::Write;
use std::{fs, process, path};

use crate::bitcode;
use crate::bitcode::health_check::CheckHealth;

#[test]
fn validate_ir_main_return_0() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_0/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Dump parsed IR */
    let output_path = "tests_outputs/main_return_0.ll";
    let _ = std::fs::create_dir(path::Path::new(output_path).parent().unwrap());
    let mut output_writer = fs::File::create(output_path).unwrap();
    bitcode.dump_ir(&mut output_writer);
    output_writer.flush().unwrap();

    /* Try to compile output */
    let output = process::Command::new("clang")
        .args(vec!["-emit-llvm", "-c", output_path, "-o", "/dev/null"])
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

#[test]
fn validate_ir_main_add_signed() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_signed/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Dump parsed IR */
    let output_path = "tests_outputs/main_add_signed.ll";
    let _ = std::fs::create_dir(path::Path::new(output_path).parent().unwrap());
    let mut output_writer = fs::File::create(output_path).unwrap();
    bitcode.dump_ir(&mut output_writer);
    output_writer.flush().unwrap();

    /* Try to compile output */
    let status = process::Command::new("clang")
        .args(vec!["-emit-llvm", "-c", output_path, "-o", "/dev/null"])
        .status();
    assert!(status.is_ok());
}

#[test]
fn validate_ir_main_add_signed_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_signed_overflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Dump parsed IR */
    let output_path = "tests_outputs/main_add_signed_overflow.ll";
    let _ = std::fs::create_dir(path::Path::new(output_path).parent().unwrap());
    let mut output_writer = fs::File::create(output_path).unwrap();
    bitcode.dump_ir(&mut output_writer);
    output_writer.flush().unwrap();

    /* Try to compile output */
    let output = process::Command::new("clang")
        .args(vec!["-emit-llvm", "-c", output_path, "-o", "/dev/null"])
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

#[test]
fn validate_ir_main_add_signed_underflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_signed_underflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Dump parsed IR */
    let output_path = "tests_outputs/main_add_signed_underflow.ll";
    let _ = std::fs::create_dir(path::Path::new(output_path).parent().unwrap());
    let mut output_writer = fs::File::create(output_path).unwrap();
    bitcode.dump_ir(&mut output_writer);
    output_writer.flush().unwrap();

    /* Try to compile output */
    let output = process::Command::new("clang")
        .args(vec!["-emit-llvm", "-c", output_path, "-o", "/dev/null"])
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

#[test]
fn validate_ir_main_add_unsigned() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_unsigned/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Dump parsed IR */
    let output_path = "tests_outputs/main_add_unsigned.ll";
    let _ = std::fs::create_dir(path::Path::new(output_path).parent().unwrap());
    let mut output_writer = fs::File::create(output_path).unwrap();
    bitcode.dump_ir(&mut output_writer);
    output_writer.flush().unwrap();

    /* Try to compile output */
    let output = process::Command::new("clang")
        .args(vec!["-emit-llvm", "-c", output_path, "-o", "/dev/null"])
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

#[test]
fn validate_ir_main_add_unsigned_overflow() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_add_unsigned_overflow/test.bc").unwrap();
    /* Create bitstream reader */
    let mut bitreader = bitcode::bitreader::BitReader::new(input);

    /* Parse bitcode file */
    let bitcode = bitcode::bitcode::Bitcode::new(&mut bitreader, false);
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Check health */
    assert!(bitcode.check_health().is_ok());

    /* Dump parsed IR */
    let output_path = "tests_outputs/main_add_unsigned_overflow.ll";
    let _ = std::fs::create_dir(path::Path::new(output_path).parent().unwrap());
    let mut output_writer = fs::File::create(output_path).unwrap();
    bitcode.dump_ir(&mut output_writer);
    output_writer.flush().unwrap();

    /* Try to compile output */
    let output = process::Command::new("clang")
        .args(vec!["-emit-llvm", "-c", output_path, "-o", "/dev/null"])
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
