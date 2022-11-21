use core::mem::size_of;
use std::collections::HashMap;

use crate::bitcode::blocks::function;
use crate::bitcode::instructions::instruction as bitcode_instruction;
use crate::bitcode::local_variable;
use crate::interpreter::interpreter;

use crate::interpreter::values::value;

/// Stack frame of a function.
///
/// # Layout
/// ```
/// | ...                    |
/// +------------------------+
/// | Ptr to Return Value    |
/// +------------------------+
/// | Parameter <n-1> (copy) |
/// +------------------------+
/// | ...                    |
/// +------------------------+
/// | Parameter 0 (copy)     |
/// + -----------------------+
/// | Return Addr.           |
/// + -----------------------+ <- Frame Pointer
/// | Frame Pointer          |
/// + -----------------------+
/// | <alignment>            |
/// + -----------------------+
/// | <alloca>               |
/// + -----------------------+
/// | %<n+1>                 |
/// + -----------------------+
/// | ...                    |
/// + -----------------------+ <- Stack Pointer
/// | %<n+m>                 |
/// + -----------------------+
/// | ...                    |
/// ```
pub struct StackFrame {
    /// Alignment of the stack frame.
    alignment: usize,
    /// Total Stack frame size.
    size: usize,
    /// Offset stack-allocated memory (using `alloca`).
    offset_alloca: HashMap<usize, usize>,
    /// Offset of the return value (relative to the saved frame pointer).
    offset_ret_value: Option<usize>,
    /// Offset of the parameters (relative to the frame pointer).
    offset_parameters: HashMap<usize, usize>,
    /// Offset of the parameters (relative to the stack pointer).
    offset_local_variables: HashMap<usize, usize>,
}

impl StackFrame {
    /// Calculate stack frame for given function.
    ///
    /// * `function`: Target function.
    pub fn new(function: function::FunctionRef) -> Self {
        let mut size_map = HashMap::new();
        let mut align_map = HashMap::new();
        let mut alloca_size_map = HashMap::new();
        let mut alloca_align_map = HashMap::new();
        let mut maximum_alignment;

        /* Process memory associated with alloca instructions */
        for instr in &function.as_ref().instructions {
            match &*instr.as_ref() {
                bitcode_instruction::Instruction::Alloca(alloca) => {
                    let dst_operand = &alloca.dst_operand;
                    let src_operand = &alloca.src_operand;
                    let alignment = alloca.alignment;

                    /* Process dst_operand */
                    let dst_operand = match dst_operand {
                        crate::bitcode::operand::Operand::LocalVariable(local_variable) => {
                            local_variable
                        }
                        _ => panic!(
                            "Destination opearnd of allcoa instruction should be local variable"
                        ),
                    };

                    /* Process dst_operand even further */
                    let ty = match &*dst_operand.as_ref().ty.as_ref() {
                        crate::bitcode::blocks::r#type::Type::Pointer { ty, addr_space: _ } => {
                            ty.clone()
                        }
                        _ => panic!("Destination operand must be pointer type!"),
                    };

                    /* Process src_operand */
                    let src_operand = match src_operand {
                        crate::bitcode::operand::Operand::Constant(constant) => constant,
                        _ => panic!("Source operand of alloca instruction should be constant!"),
                    };

                    /* Process src_operand even further */
                    let src_operand = match &*src_operand.as_ref() {
                        crate::bitcode::blocks::constant::Constant::Integer { ty: _, value } => {
                            *value
                        }
                        _ => panic!(
                            "Source operand of alloca instruction should be integer constant!"
                        ),
                    };

                    alloca_size_map.insert(
                        dst_operand.as_ref().get_identifier(),
                        ty.as_ref().size() * (src_operand as usize),
                    );
                    alloca_align_map.insert(dst_operand.as_ref().get_identifier(), alignment);
                }
                _ => { /* Ignore me */ }
            }
        }

        /* Process remaining local variables associated */
        for local_var in &function.as_ref().local_variables {
            let size = local_var.as_ref().size();
            let alignment = local_var.as_ref().alignment();

            size_map.insert(local_var.as_ref().get_identifier(), size);
            align_map.insert(local_var.as_ref().get_identifier(), alignment);
        }

        /* Get maximum alignment of alloca/local_variables */
        let maximum_alloca_alignment = *alloca_align_map
            .values()
            .max()
            .unwrap_or(&interpreter::STACK_ALIGNMENT);
        let maximum_var_alignment = *align_map
            .values()
            .max()
            .unwrap_or(&interpreter::STACK_ALIGNMENT);
        maximum_alignment = usize::max(maximum_alloca_alignment, maximum_var_alignment);
        if maximum_alignment < interpreter::STACK_ALIGNMENT {
            maximum_alignment = interpreter::STACK_ALIGNMENT;
        }

        /* Allocate memory for local variables */
        let mut offset = 0usize;
        let mut offset_local_variables = HashMap::new();
        for local_var in function.as_ref().local_variables.iter() {
            let alignment = local_var.as_ref().alignment();
            let reminder = offset % alignment;
            if reminder != 0 {
                offset += alignment - reminder;
            }

            offset_local_variables.insert(local_var.as_ref().get_identifier(), offset);
            offset += local_var.as_ref().size();
        }

        /* Allocate memory for alloca */
        let mut offset_alloca = HashMap::new();
        for local_var in function.as_ref().local_variables.iter() {
            let identifier = local_var.as_ref().get_identifier();
            if !alloca_size_map.contains_key(&identifier) {
                continue;
            }

            let size = alloca_size_map.get(&identifier).unwrap();
            let alignment = alloca_align_map.get(&identifier).unwrap();

            let reminder = offset % alignment;
            if reminder != 0 {
                offset += alignment - reminder;
            }

            offset_alloca.insert(identifier, offset);
            offset += size;
        }

        /* Determine total stack frame size */
        let mut stack_frame_size = offset;
        let reminder = stack_frame_size % maximum_alignment;
        if reminder != 0 {
            stack_frame_size += maximum_alignment - reminder;
        }

        /* Skip frame pointer */
        let mut offset = size_of::<*mut u8>();
        let reminder = offset % interpreter::STACK_ALIGNMENT;
        if reminder != 0 {
            offset += interpreter::STACK_ALIGNMENT - reminder;
        }

        /* Skip return address */
        offset += size_of::<*mut u8>();
        let reminder = offset % interpreter::STACK_ALIGNMENT;
        if reminder != 0 {
            offset += interpreter::STACK_ALIGNMENT - reminder;
        }

        /* Allocated memory for parameters  */
        let mut offset_parameters = HashMap::new();
        for param in function.as_ref().parameters.iter() {
            let param = param.as_ref();

            offset_parameters.insert(param.get_identifier(), offset);

            offset += param.size();

            let alignment = interpreter::STACK_ALIGNMENT;

            let reminder = offset % alignment;
            if reminder != 0 {
                offset += alignment - reminder;
            }
        }

        /* Optional: Offset of the return value */
        let ret_ty = match &*function.as_ref().ty.as_ref() {
            crate::bitcode::blocks::r#type::Type::Function {
                variadic: _,
                ret_ty,
                param_tys: _,
            } => ret_ty.clone(),
            _ => panic!("Type of function is non function type!"),
        };

        let offset_ret_value = match &*ret_ty.as_ref() {
            crate::bitcode::blocks::r#type::Type::Void => None,
            _ => {
                let alignment = interpreter::STACK_ALIGNMENT;

                let reminder = offset % alignment;
                if reminder != 0 {
                    offset += alignment - reminder;
                }

                Some(offset)
            }
        };

        Self {
            alignment: maximum_alignment,
            size: stack_frame_size,
            offset_alloca,
            offset_ret_value,
            offset_parameters,
            offset_local_variables,
        }
    }

    /// Get total size of stack frame.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Get required alignment of stack frame.
    pub fn alignment(&self) -> usize {
        self.alignment
    }

    #[cfg(test)]
    pub fn get_offset_local_variables(&self) -> &HashMap<usize, usize> {
        &self.offset_local_variables
    }
}

impl interpreter::Interpreter {
    /// Get value for parameter/local variable for current stack pointer.
    ///
    /// * `local_var`: Target local variable.
    /// * `stack_frame`: Stack frame of the current function scope.
    pub fn get_value(
        &self,
        local_var: local_variable::LocalVariableRef,
        stack_frame: &StackFrame,
    ) -> Option<value::Value> {
        return self.get_value_explicit_sp(local_var, stack_frame, self.sp);
    }

    /// Get value for parameter/local variable.
    ///
    /// * `local_var`: Target local variable.
    /// * `stack_frame`: Stack frame of the current function scope.
    /// * `sp`: Expected stack pointer value
    pub fn get_value_explicit_sp(
        &self,
        local_var: local_variable::LocalVariableRef,
        stack_frame: &StackFrame,
        sp: *mut u8,
    ) -> Option<value::Value> {
        /* Lookup offset within stack frame (relative to stack pointer */
        if let Some(offset) = stack_frame
            .offset_local_variables
            .get(&local_var.as_ref().get_identifier())
        {
            let ptr = unsafe { sp.add(*offset) };
            let mut value = value::Value::new(ptr, local_var.as_ref().ty.clone());

            /* If the local variable is the target of an `alloca` instruction, this value must be
             * immediately written! */
            if let Some(offset) = stack_frame
                .offset_alloca
                .get(&local_var.as_ref().get_identifier())
            {
                match &mut value {
                    value::Value::PointerValue(ptr_value) => {
                        ptr_value.val = unsafe { sp.add(*offset) }
                    }
                    _ => panic!("Destintation of alloca instruction must be pointer value!"),
                }

                self.write_value(&value);
            };

            return Some(value);
        }

        /* Lookup offset within parameter list (relative to frame pointer */
        if let Some(offset) = stack_frame
            .offset_parameters
            .get(&local_var.as_ref().get_identifier())
        {
            let ptr = unsafe { self.fp.add(*offset) };
            return Some(value::Value::new(ptr, local_var.as_ref().ty.clone()));
        }

        return None;
    }

    /// Get (optional) return value for current frame pointer.
    pub fn get_ret_value(
        &self,
        function: function::FunctionRef,
        stack_frame: &StackFrame,
    ) -> Option<value::Value> {
        return self.get_ret_value_explicit_fp(function, stack_frame, self.fp);
    }

    /// Get (optional) return value for current frame pointer.
    pub fn get_ret_value_explicit_fp(
        &self,
        function: function::FunctionRef,
        stack_frame: &StackFrame,
        fp: *mut u8,
    ) -> Option<value::Value> {
        /* Lookup offset (relative to frame pointer) */
        if let Some(offset) = stack_frame.offset_ret_value {
            let ptr: *mut *mut u8 = unsafe { fp.add(offset).cast() };

            /*  Follow pointer to actual return value */
            let ptr = self.read_raw_value(ptr);

            return Some(value::Value::new(ptr, function.as_ref().ret_ty.clone()));
        }

        return None;
    }
}
