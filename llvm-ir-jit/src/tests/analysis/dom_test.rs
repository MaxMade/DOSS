#![cfg(test)]

extern crate std;

use std::collections::HashSet;

use llvm_ir_parser::parser;

use crate::analysis::cfg;
use crate::analysis::dfs;
use crate::analysis::pass::AnalysisPass;
use crate::jit;
use crate::tests::common;

fn create_jit_instance(file: &str) -> jit::JITCompiler {
    /* Read input file */
    let input = std::fs::read(file).unwrap();

    /* Create bitstream reader */
    let bit_reader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bit_reader, false);
    let bitcode = bitcode_reader.parse();
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Create JIT instance */
    jit::JITCompiler::new(bitcode).unwrap()
}

#[test]
fn main_fibonacci() {
    /* Prepare (optional) logging */
    common::init();

    /* Create JIT compiler instance */
    let mut jit = create_jit_instance("./test_inputs/main_fibonacci/test.bc");

    /* Get fibonacci */
    let fibonacci_fn = jit
        .bitcode
        .functions
        .iter()
        .find(|func| func.as_ref().identifier == "fibonacci")
        .unwrap()
        .clone();

    /* Run all registered analysis passes */
    jit.run_analysis_passes(fibonacci_fn.clone()).unwrap();

    todo!();
}

#[test]
fn main_for_loop() {
    /* Prepare (optional) logging */
    common::init();

    /* Create JIT compiler instance */
    let mut jit = create_jit_instance("./test_inputs/main_for_loop/test.bc");

    /* Get fibonacci */
    let main_fn = jit
        .bitcode
        .functions
        .iter()
        .find(|func| func.as_ref().identifier == "main")
        .unwrap()
        .clone();

    /* Run all registered analysis passes */
    jit.run_analysis_passes(main_fn.clone()).unwrap();

    todo!();
}

#[test]
fn main_switch() {
    /* Prepare (optional) logging */
    common::init();

    /* Create JIT compiler instance */
    let mut jit = create_jit_instance("./test_inputs/main_switch/test.bc");

    /* Get fibonacci */
    let main_fn = jit
        .bitcode
        .functions
        .iter()
        .find(|func| func.as_ref().identifier == "main")
        .unwrap()
        .clone();

    /* Run all registered analysis passes */
    jit.run_analysis_passes(main_fn.clone()).unwrap();

    todo!();
}
