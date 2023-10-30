#![cfg(test)]

extern crate std;
use std::format;
use std::fs;
use std::process;
use std::string::String;
use std::vec;

use std::string::ToString;

use crate::builder::function_builder;
use crate::internal_bitcode::bitcode::DumpIR;
use crate::internal_bitcode::blocks::{constant, function, r#type as ty};
use crate::internal_bitcode::operand;
use crate::parser::codes::opcode::CmpPredicateCodes;
use crate::tests::common;

fn compile_ir(test_name: &str, function: function::Function) {
    let _ = std::fs::create_dir("./tests_outputs/");
    let _ = std::fs::create_dir("./tests_outputs/function_builder");
    let output_ll = format!("./tests_outputs/function_builder/{}.ll", test_name);
    let output_bc = output_ll.replace(".ll", ".bc");

    /* Write IR to output file */
    let mut output_writer = common::WriteWrapper::new(fs::File::create(&output_ll).unwrap());
    function.dump_ir(&mut output_writer);

    /* Try to compile output */
    let output = process::Command::new("clang")
        .args(vec!["-c", output_ll.as_str(), "-o", output_bc.as_str()])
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
fn call_main() {
    // Generate the following instruction sequence:
    //
    // ```llvm
    // define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 {
    //   %3 = alloca i32, align 4
    //   %4 = alloca i32, align 4
    //   %5 = alloca ptr, align 8
    //   %6 = alloca [8 x i8], align 1
    //   %7 = alloca [2 x ptr], align 16
    //   %8 = alloca i32, align 4
    //   store i32 0, ptr %3, align 4
    //   store i32 %0, ptr %4, align 4
    //   store ptr %1, ptr %5, align 8
    //   %9 = getelementptr inbounds [8 x i8], ptr %6, i64 0, i64 0
    //   store i8 116, ptr %9, align 1
    //   %10 = getelementptr inbounds [8 x i8], ptr %6, i64 0, i64 1
    //   store i8 101, ptr %10, align 1
    //   %11 = getelementptr inbounds [8 x i8], ptr %6, i64 0, i64 2
    //   store i8 115, ptr %11, align 1
    //   %12 = getelementptr inbounds [8 x i8], ptr %6, i64 0, i64 3
    //   store i8 116, ptr %12, align 1
    //   %13 = getelementptr inbounds [8 x i8], ptr %6, i64 0, i64 4
    //   store i8 46, ptr %13, align 1
    //   %14 = getelementptr inbounds [8 x i8], ptr %6, i64 0, i64 5
    //   store i8 99, ptr %14, align 1
    //   %15 = getelementptr inbounds [8 x i8], ptr %6, i64 0, i64 6
    //   store i8 0, ptr %15, align 1
    //   %16 = getelementptr inbounds [2 x ptr], ptr %7, i64 0, i64 0
    //   %17 = getelementptr inbounds [8 x i8], ptr %6, i64 0, i64 0
    //   store ptr %17, ptr %16, align 8
    //   %18 = getelementptr inbounds ptr, ptr %16, i64 1
    //   store ptr null, ptr %18, align 8
    //   %19 = getelementptr inbounds [2 x ptr], ptr %7, i64 0, i64 0
    //   // ...
    //   %20 = load i32, ptr %8, align 4
    //   ret i32 %20
    // }
    // ```
    common::init();

    /* Define relevant types */
    let ty_i8 = ty::TypeInternalRef::new(ty::Type::Integer { width: 8 });
    let ty_i32 = ty::TypeInternalRef::new(ty::Type::Integer { width: 32 });
    let ty_i64 = ty::TypeInternalRef::new(ty::Type::Integer { width: 64 });
    let ty_ptr = ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 });
    let ty_array_2_ptr = ty::TypeInternalRef::new(ty::Type::Array {
        len: 2,
        ty: ty_ptr.clone(),
    });
    let ty_array_8_i8 = ty::TypeInternalRef::new(ty::Type::Array {
        len: 8,
        ty: ty_i8.clone(),
    });
    let ty_fn = ty::TypeInternalRef::new(ty::Type::Function {
        variadic: false,
        ret_ty: ty_i32.clone(),
        param_tys: vec![ty_i32.clone(), ty_ptr.clone()],
    });

    /* Define constant operands */
    let const_0_i64 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i64.clone(),
        value: 0,
    });
    let const_operand_0_i64 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_0_i64.clone()));

    let const_1_i64 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i64.clone(),
        value: 1,
    });
    let const_operand_1_i64 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_1_i64.clone()));

    let const_2_i64 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i64.clone(),
        value: 2,
    });
    let const_operand_2_i64 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_2_i64.clone()));

    let const_3_i64 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i64.clone(),
        value: 3,
    });
    let const_operand_3_i64 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_3_i64.clone()));

    let const_4_i64 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i64.clone(),
        value: 4,
    });
    let const_operand_4_i64 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_4_i64.clone()));

    let const_5_i64 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i64.clone(),
        value: 5,
    });
    let const_operand_5_i64 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_5_i64.clone()));

    let const_6_i64 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i64.clone(),
        value: 6,
    });
    let const_operand_6_i64 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_6_i64.clone()));

    let const_0_i32 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i32.clone(),
        value: 0,
    });
    let const_operand_0_i32 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_0_i32.clone()));

    let const_0_i8 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i8.clone(),
        value: 0,
    });
    let const_operand_0_i8 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_0_i8.clone()));

    let const_46_i8 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i8.clone(),
        value: 46,
    });
    let const_operand_46_i8 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_46_i8.clone()));

    let const_99_i8 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i8.clone(),
        value: 99,
    });
    let const_operand_99_i8 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_99_i8.clone()));

    let const_101_i8 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i8.clone(),
        value: 101,
    });
    let const_operand_101_i8 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_101_i8.clone()));

    let const_115_i8 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i8.clone(),
        value: 115,
    });
    let const_operand_115_i8 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_115_i8.clone()));

    let const_116_i8 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i8.clone(),
        value: 116,
    });
    let const_operand_116_i8 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_116_i8.clone()));

    let const_null_ptr =
        constant::ConstantInternalRef::new(constant::Constant::Null { ty: ty_ptr.clone() });
    let const_operand_null_ptr =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_null_ptr.clone()));

    /* Create function builder */
    let mut function_builder = function_builder::FunctionBuilder::new("main".to_string(), ty_fn);

    /* Generate function sequence */
    let local_var_0 = function_builder.get_parameter(0).unwrap();

    let local_var_1 = function_builder.get_parameter(1).unwrap();

    let local_var_3 = function_builder.add_alloca(ty_i32.clone(), const_operand_1_i64.clone());

    let local_var_4 = function_builder.add_alloca(ty_i32.clone(), const_operand_1_i64.clone());

    let local_var_5 = function_builder.add_alloca(ty_ptr.clone(), const_operand_1_i64.clone());

    let local_var_6 =
        function_builder.add_alloca(ty_array_8_i8.clone(), const_operand_1_i64.clone());

    let local_var_7 =
        function_builder.add_alloca(ty_array_2_ptr.clone(), const_operand_1_i64.clone());

    let local_var_8 = function_builder.add_alloca(ty_i32.clone(), const_operand_1_i64.clone());

    function_builder.add_store(local_var_3, const_operand_0_i32);

    function_builder.add_store(local_var_4, local_var_0);

    function_builder.add_store(local_var_5, local_var_1);

    let local_var_9 = function_builder.add_gep(
        ty_array_8_i8.clone(),
        local_var_6.clone(),
        vec![const_operand_0_i64.clone(), const_operand_0_i64.clone()],
    );
    function_builder.add_store(local_var_9.clone(), const_operand_116_i8.clone());

    let local_var_10 = function_builder.add_gep(
        ty_array_8_i8.clone(),
        local_var_6.clone(),
        vec![const_operand_0_i64.clone(), const_operand_1_i64.clone()],
    );
    function_builder.add_store(local_var_10.clone(), const_operand_101_i8.clone());

    let local_var_11 = function_builder.add_gep(
        ty_array_8_i8.clone(),
        local_var_6.clone(),
        vec![const_operand_0_i64.clone(), const_operand_2_i64.clone()],
    );
    function_builder.add_store(local_var_11.clone(), const_operand_115_i8.clone());

    let local_var_12 = function_builder.add_gep(
        ty_array_8_i8.clone(),
        local_var_6.clone(),
        vec![const_operand_0_i64.clone(), const_operand_3_i64.clone()],
    );
    function_builder.add_store(local_var_12.clone(), const_operand_116_i8.clone());

    let local_var_13 = function_builder.add_gep(
        ty_array_8_i8.clone(),
        local_var_6.clone(),
        vec![const_operand_0_i64.clone(), const_operand_4_i64.clone()],
    );
    function_builder.add_store(local_var_13.clone(), const_operand_46_i8.clone());

    let local_var_14 = function_builder.add_gep(
        ty_array_8_i8.clone(),
        local_var_6.clone(),
        vec![const_operand_0_i64.clone(), const_operand_5_i64.clone()],
    );
    function_builder.add_store(local_var_14.clone(), const_operand_99_i8.clone());

    let local_var_15 = function_builder.add_gep(
        ty_array_8_i8.clone(),
        local_var_6.clone(),
        vec![const_operand_0_i64.clone(), const_operand_6_i64.clone()],
    );
    function_builder.add_store(local_var_15.clone(), const_operand_0_i8.clone());

    let local_var_16 = function_builder.add_gep(
        ty_array_2_ptr.clone(),
        local_var_7.clone(),
        vec![const_operand_0_i64.clone(), const_operand_0_i64.clone()],
    );

    let local_var_17 = function_builder.add_gep(
        ty_array_8_i8.clone(),
        local_var_6.clone(),
        vec![const_operand_0_i64.clone(), const_operand_0_i64.clone()],
    );

    function_builder.add_store(local_var_16.clone(), local_var_17.clone());

    let local_var_18 = function_builder.add_gep(
        ty_ptr.clone(),
        local_var_16.clone(),
        vec![const_operand_1_i64.clone()],
    );
    function_builder.add_store(local_var_18, const_operand_null_ptr);

    let _local_var_19 = function_builder.add_gep(
        ty_array_2_ptr.clone(),
        local_var_7,
        vec![const_operand_0_i64.clone(), const_operand_0_i64.clone()],
    );

    /* TODO: Add remaining sequence */

    let local_var_20 = function_builder.add_load(ty_i32.clone(), local_var_8.clone());

    function_builder.add_ret(Some(local_var_20.clone()));

    /* Finalize sequence */
    let function = function_builder.finalize();
    assert!(function.is_ok());
    let function = function.unwrap();

    /* Try to compile function */
    compile_ir("call_main", function);
}

#[test]
fn if_then_else() {
    // Generate the following instruction sequence:
    //
    // ```llvm
    // define dso_local i32 @main(i32 noundef %0, ptr noundef %1) #0 {
    //   %3 = alloca i32, align 4
    //   %4 = alloca i32, align 4
    //   %5 = alloca ptr, align 8
    //   store i32 0, ptr %3, align 4
    //   store i32 %0, ptr %4, align 4
    //   store ptr %1, ptr %5, align 8
    //   %6 = load i32, ptr %4, align 4
    //   %7 = icmp sgt i32 %6, 2
    //   br i1 %7, label %8, label %9

    // 8:                                                ; preds = %2
    //   store i32 1, ptr %3, align 4
    //   br label %10

    // 9:                                                ; preds = %2
    //   store i32 0, ptr %3, align 4
    //   br label %10

    // 10:                                               ; preds = %9, %8
    //   %11 = load i32, ptr %3, align 4
    //   ret i32 %11
    // }

    /* Define relevant types */
    let ty_i32 = ty::TypeInternalRef::new(ty::Type::Integer { width: 32 });
    let ty_i64 = ty::TypeInternalRef::new(ty::Type::Integer { width: 64 });
    let ty_ptr = ty::TypeInternalRef::new(ty::Type::OpaquePointer { addr_space: 0 });
    let ty_fn = ty::TypeInternalRef::new(ty::Type::Function {
        variadic: false,
        ret_ty: ty_i32.clone(),
        param_tys: vec![ty_i32.clone(), ty_ptr.clone()],
    });

    /* Define constant operands */
    let const_1_i64 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i64.clone(),
        value: 1,
    });
    let const_operand_1_i64 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_1_i64.clone()));

    let const_0_i32 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i32.clone(),
        value: 0,
    });
    let const_operand_0_i32 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_0_i32.clone()));

    let const_1_i32 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i32.clone(),
        value: 1,
    });
    let const_operand_1_i32 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_1_i32.clone()));

    let const_2_i32 = constant::ConstantInternalRef::new(constant::Constant::Integer {
        ty: ty_i32.clone(),
        value: 2,
    });
    let const_operand_2_i32 =
        operand::OperandInternalRef::new(operand::Operand::Constant(const_2_i32.clone()));

    /* Create function builder */
    let mut function_builder = function_builder::FunctionBuilder::new("main".to_string(), ty_fn);

    let local_var_0 = function_builder.get_parameter(0).unwrap();
    let local_var_1 = function_builder.get_parameter(1).unwrap();
    let local_var_3 = function_builder.add_alloca(ty_i32.clone(), const_operand_1_i64.clone());
    let local_var_4 = function_builder.add_alloca(ty_i32.clone(), const_operand_1_i64.clone());
    let local_var_5 = function_builder.add_alloca(ty_ptr.clone(), const_operand_1_i64.clone());
    function_builder.add_store(local_var_3.clone(), const_operand_0_i32.clone());
    function_builder.add_store(local_var_4.clone(), local_var_0.clone());
    function_builder.add_store(local_var_5.clone(), local_var_1.clone());
    let local_var_6 = function_builder.add_load(ty_i32.clone(), local_var_4.clone());
    let local_var_7 =
        function_builder.add_icmp(CmpPredicateCodes::ICmpSgt, local_var_6, const_operand_2_i32);
    let true_label = function_builder.allocate_label();
    let false_label = function_builder.allocate_label();
    let out_label = function_builder.allocate_label();
    function_builder.add_br(Some(local_var_7.clone()), true_label, Some(false_label));
    function_builder.add_label(true_label);
    function_builder.add_store(local_var_3.clone(), const_operand_1_i32.clone());
    function_builder.add_br(None, out_label, None);
    function_builder.add_label(false_label);
    function_builder.add_store(local_var_3.clone(), const_operand_0_i32.clone());
    function_builder.add_br(None, out_label, None);
    function_builder.add_label(out_label);
    let local_var_11 = function_builder.add_load(ty_i32.clone(), local_var_3.clone());
    function_builder.add_ret(Some(local_var_11.clone()));

    /* Finalize sequence */
    let function = function_builder.finalize();
    assert!(function.is_ok());
    let function = function.unwrap();

    /* Try to compile function */
    compile_ir("if_then_else", function);
}
