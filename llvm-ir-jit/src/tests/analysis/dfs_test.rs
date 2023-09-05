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

    /* Got get in-order numbers based on table */
    let dfs = jit.dfs.get(&fibonacci_fn).unwrap();
    let mut got_in_order_nums_table = HashSet::new();
    for (basic_block, in_order_num) in dfs.table.iter() {
        got_in_order_nums_table.insert((basic_block.as_ref().get_id(), *in_order_num));
    }

    /* Got get in-order numbers based on list */
    let mut got_in_order_nums_list = HashSet::new();
    got_in_order_nums_list.extend(
        dfs.iter()
            .enumerate()
            .map(|(i, basic_block)| (basic_block.as_ref().get_id(), i)),
    );

    /* Expected successors/predecessors */
    let mut expected_in_order_nums = HashSet::new();
    expected_in_order_nums.insert((cfg::ENTRY_BASIC_BLOCK_ID, 0));
    expected_in_order_nums.insert((1, 1));
    expected_in_order_nums.insert((6, 2));
    expected_in_order_nums.insert((19, 3));
    expected_in_order_nums.insert((cfg::EXIT_BASIC_BLOCK_ID, 4));
    expected_in_order_nums.insert((7, 5));
    expected_in_order_nums.insert((10, 6));
    expected_in_order_nums.insert((11, 7));

    /* Compare got and expected values */
    assert!(got_in_order_nums_table == expected_in_order_nums);
    assert!(got_in_order_nums_list == expected_in_order_nums);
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

    /* Got get in-order numbers based on table */
    let dfs = jit.dfs.get(&main_fn).unwrap();
    let mut got_in_order_nums_table = HashSet::new();
    for (basic_block, in_order_num) in dfs.table.iter() {
        got_in_order_nums_table.insert((basic_block.as_ref().get_id(), *in_order_num));
    }

    /* Got get in-order numbers based on list */
    let mut got_in_order_nums_list = HashSet::new();
    got_in_order_nums_list.extend(
        dfs.iter()
            .enumerate()
            .map(|(i, basic_block)| (basic_block.as_ref().get_id(), i)),
    );

    /* Expected successors/predecessors */
    let mut expected_in_order_nums = HashSet::new();
    expected_in_order_nums.insert((cfg::ENTRY_BASIC_BLOCK_ID, 0));
    expected_in_order_nums.insert((2, 1));
    expected_in_order_nums.insert((8, 2));
    expected_in_order_nums.insert((11, 3));
    expected_in_order_nums.insert((14, 4));
    expected_in_order_nums.insert((17, 5));
    expected_in_order_nums.insert((cfg::EXIT_BASIC_BLOCK_ID, 6));

    /* Compare got and expected values */
    assert!(got_in_order_nums_table == expected_in_order_nums);
    assert!(got_in_order_nums_list == expected_in_order_nums);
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

    /* Got get in-order numbers based on table */
    let dfs = jit.dfs.get(&main_fn).unwrap();
    let mut got_in_order_nums_table = HashSet::new();
    for (basic_block, in_order_num) in dfs.table.iter() {
        got_in_order_nums_table.insert((basic_block.as_ref().get_id(), *in_order_num));
    }

    /* Got get in-order numbers based on list */
    let mut got_in_order_nums_list = HashSet::new();
    got_in_order_nums_list.extend(
        dfs.iter()
            .enumerate()
            .map(|(i, basic_block)| (basic_block.as_ref().get_id(), i)),
    );

    /* Expected successors/predecessors */
    let mut expected_in_order_nums = HashSet::new();
    expected_in_order_nums.insert((cfg::ENTRY_BASIC_BLOCK_ID, 0));
    expected_in_order_nums.insert((2, 1));
    expected_in_order_nums.insert((8, 2));
    expected_in_order_nums.insert((11, 3));
    expected_in_order_nums.insert((cfg::EXIT_BASIC_BLOCK_ID, 4));
    expected_in_order_nums.insert((9, 5));
    expected_in_order_nums.insert((10, 6));

    /* Compare got and expected values */
    assert!(got_in_order_nums_table == expected_in_order_nums);
    assert!(got_in_order_nums_list == expected_in_order_nums);
}
