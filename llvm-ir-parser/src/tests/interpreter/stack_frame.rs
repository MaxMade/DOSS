#![cfg(test)]

use crate::interpreter;
use crate::parser;
use crate::tests::common;

use crate::bitcode::blocks::r#type as ty;
use crate::interpreter::interpreter::STACK_ALIGNMENT;

#[test]
fn main_return_0() {
    /* Prepare (optional) logging */
    common::init();

    /* Read input file */
    let input = std::fs::read("./tests_inputs/main_return_0/test.bc").unwrap();
    /* Create bitstream reader */
    let bitreader = parser::bit_reader::BitReader::new(&input[..]);

    /* Parse bitcode file */
    let mut bitcode_reader = parser::bitcode_reader::BitcodeReader::new(bitreader, true);
    let bitcode = bitcode_reader.parse();
    assert!(bitcode.is_ok());
    let bitcode = bitcode.unwrap();

    /* Get stack frame for main */
    let main_function = &bitcode.functions[0];
    let stack_frame = interpreter::stack_frame::StackFrame::new(main_function.clone());

    /* Alignment check of local variables */
    let expected_alignment = usize::max(
        main_function
            .as_ref()
            .local_variables
            .iter()
            .map(|e| e.as_ref().alignment())
            .max()
            .unwrap(),
        STACK_ALIGNMENT,
    );
    assert_eq!(stack_frame.alignment(), expected_alignment);

    /* Basic size checks of local variables */
    assert!(stack_frame.size() % STACK_ALIGNMENT == 0);
    assert!(
        stack_frame.size()
            >= main_function
                .as_ref()
                .local_variables
                .iter()
                .map(|e| e.as_ref().size())
                .sum()
    );

    /* Check alignment of local variables */
    for local_var in main_function.as_ref().local_variables.iter() {
        let offset = stack_frame
            .get_offset_local_variables()
            .get(&local_var.as_ref().identifier)
            .unwrap();
        assert!(offset % local_var.as_ref().alignment() == 0);
    }

    /* Check size of local variables */
    let expected_size_per_identifier = vec![
        (
            5,
            ty::Type::Pointer {
                ty: ty::TypeRef::new(ty::Type::Pointer {
                    ty: ty::TypeRef::new(ty::Type::Integer { width: 32 }),
                    addr_space: 0,
                }),
                addr_space: 0,
            }
            .size(),
        ),
        (4, ty::Type::Integer { width: 32 }.size()),
        (3, ty::Type::Integer { width: 32 }.size()),
    ];

    let mut offset = stack_frame.size();
    for (identifier, expected_size) in expected_size_per_identifier.iter().rev() {
        let local_var_offset = *stack_frame
            .get_offset_local_variables()
            .get(identifier)
            .unwrap();
        let got_size = offset - local_var_offset;
        assert!(got_size >= *expected_size);
        offset = local_var_offset;
    }
}
