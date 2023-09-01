#![cfg(test)]

extern crate std;

use std::collections::HashSet;

use llvm_ir_parser::parser;

use crate::analysis::cfg;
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

    /* Create CFG pass */
    let mut cfg_pass = cfg::CFGPass::new();

    /* Run CFG pass onto `static int fibonacci(int x)` */
    let fibonacci_fn = jit
        .bitcode
        .functions
        .iter()
        .find(|func| func.as_ref().identifier == "fibonacci")
        .unwrap()
        .clone();
    cfg_pass
        .run_analysis(&mut jit, fibonacci_fn.clone())
        .unwrap();

    /* Got successors/predecessors */
    let cfg = jit.cfgs.get(&fibonacci_fn).unwrap();
    let mut got_successors = HashSet::new();
    for (pred, succs) in cfg.successors.iter() {
        for succ in succs.iter() {
            got_successors.insert((pred.as_ref().get_id(), succ.as_ref().get_id()));
        }
    }
    let mut got_predecessors = HashSet::new();
    for (succ, preds) in cfg.predecessors.iter() {
        for pred in preds.iter() {
            got_predecessors.insert((succ.as_ref().get_id(), pred.as_ref().get_id()));
        }
    }

    /* Expected successors/predecessors */
    let mut expected_successors = HashSet::new();
    expected_successors.insert((cfg::ENTRY_BASIC_BLOCK_ID, 1));
    expected_successors.insert((1, 6));
    expected_successors.insert((1, 7));
    expected_successors.insert((6, 19));
    expected_successors.insert((7, 10));
    expected_successors.insert((7, 11));
    expected_successors.insert((10, 19));
    expected_successors.insert((11, 19));
    expected_successors.insert((19, cfg::EXIT_BASIC_BLOCK_ID));
    let expected_predecessors = expected_successors.iter().map(|(p, s)| (*s, *p)).collect();

    /* Compare got and expected successors/predecessors */
    assert!(got_successors == expected_successors);
    assert!(got_predecessors == expected_predecessors);
}

#[test]
fn main_fibonacci_dot() {
    /* Prepare (optional) logging */
    common::init();

    /* Create JIT compiler instance */
    let mut jit = create_jit_instance("./test_inputs/main_fibonacci/test.bc");

    /* Create CFG pass */
    let mut cfg_pass = cfg::CFGPass::new();

    /* Run CFG pass onto `static int fibonacci(int x)` */
    let fibonacci_fn = jit
        .bitcode
        .functions
        .iter()
        .find(|func| func.as_ref().identifier == "fibonacci")
        .unwrap()
        .clone();
    cfg_pass
        .run_analysis(&mut jit, fibonacci_fn.clone())
        .unwrap();

    /* Create writer */
    let mut writer = common::CoreWriteAdapter::new(std::io::stdout());

    let cfg = jit.cfgs.get(&fibonacci_fn).unwrap();
    cfg.dump_dot(&mut writer).unwrap();
}

#[test]
fn main_for_loop() {
    /* Prepare (optional) logging */
    common::init();

    /* Create JIT compiler instance */
    let mut jit = create_jit_instance("./test_inputs/main_for_loop/test.bc");

    /* Create CFG pass */
    let mut cfg_pass = cfg::CFGPass::new();

    /* Run CFG pass onto `static int fibonacci(int x)` */
    let main_fn = jit
        .bitcode
        .functions
        .iter()
        .find(|func| func.as_ref().identifier == "main")
        .unwrap()
        .clone();
    cfg_pass.run_analysis(&mut jit, main_fn.clone()).unwrap();

    /* Got successors/predecessors */
    let cfg = jit.cfgs.get(&main_fn).unwrap();
    let mut got_successors = HashSet::new();
    for (pred, succs) in cfg.successors.iter() {
        for succ in succs.iter() {
            got_successors.insert((pred.as_ref().get_id(), succ.as_ref().get_id()));
        }
    }
    let mut got_predecessors = HashSet::new();
    for (succ, preds) in cfg.predecessors.iter() {
        for pred in preds.iter() {
            got_predecessors.insert((succ.as_ref().get_id(), pred.as_ref().get_id()));
        }
    }

    /* Expected successors/predecessors */
    let mut expected_successors = HashSet::new();
    expected_successors.insert((cfg::ENTRY_BASIC_BLOCK_ID, 2));
    expected_successors.insert((2, 8));
    expected_successors.insert((8, 11));
    expected_successors.insert((8, 17));
    expected_successors.insert((11, 14));
    expected_successors.insert((14, 8));
    expected_successors.insert((17, cfg::EXIT_BASIC_BLOCK_ID));
    let expected_predecessors = expected_successors.iter().map(|(p, s)| (*s, *p)).collect();

    /* Compare got and expected successors/predecessors */
    assert!(got_successors == expected_successors);
    assert!(got_predecessors == expected_predecessors);
}

#[test]
fn main_switch() {
    /* Prepare (optional) logging */
    common::init();

    /* Create JIT compiler instance */
    let mut jit = create_jit_instance("./test_inputs/main_switch/test.bc");

    /* Create CFG pass */
    let mut cfg_pass = cfg::CFGPass::new();

    /* Run CFG pass onto `static int fibonacci(int x)` */
    let main_fn = jit
        .bitcode
        .functions
        .iter()
        .find(|func| func.as_ref().identifier == "main")
        .unwrap()
        .clone();
    cfg_pass.run_analysis(&mut jit, main_fn.clone()).unwrap();

    /* Got successors/predecessors */
    let cfg = jit.cfgs.get(&main_fn).unwrap();
    let mut got_successors = HashSet::new();
    for (pred, succs) in cfg.successors.iter() {
        for succ in succs.iter() {
            got_successors.insert((pred.as_ref().get_id(), succ.as_ref().get_id()));
        }
    }
    let mut got_predecessors = HashSet::new();
    for (succ, preds) in cfg.predecessors.iter() {
        for pred in preds.iter() {
            got_predecessors.insert((succ.as_ref().get_id(), pred.as_ref().get_id()));
        }
    }

    /* Expected successors/predecessors */
    let mut expected_successors = HashSet::new();
    expected_successors.insert((cfg::ENTRY_BASIC_BLOCK_ID, 2));
    expected_successors.insert((2, 8));
    expected_successors.insert((2, 9));
    expected_successors.insert((2, 10));
    expected_successors.insert((8, 11));
    expected_successors.insert((9, 11));
    expected_successors.insert((10, 11));
    expected_successors.insert((11, cfg::EXIT_BASIC_BLOCK_ID));
    let expected_predecessors = expected_successors.iter().map(|(p, s)| (*s, *p)).collect();

    /* Compare got and expected successors/predecessors */
    assert!(got_successors == expected_successors);
    assert!(got_predecessors == expected_predecessors);
}
