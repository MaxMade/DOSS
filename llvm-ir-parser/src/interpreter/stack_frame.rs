use std::collections::HashMap;
use std::mem::align_of;
use std::mem::size_of;

use crate::bitcode::function;
use crate::bitcode::local_variable;
use crate::interpreter::interpreter;

/// Stack frame of a function.
///
/// # Layout
/// ```
/// | ...             |
/// +-----------------+
/// | Return Value    |
/// +-----------------+
/// | Parameter <n-1> |
/// +-----------------+
/// | ...             |
/// +-----------------+
/// | Parameter 0     |
/// + ----------------+
/// | Return Addr.    |
/// + ----------------+ <- Frame Pointer
/// | Frame Pointer   |
/// + ----------------+
/// | <alignment>     |
/// + ----------------+
/// | %<n+1>          |
/// + ----------------+
/// | ...             |
/// + ----------------+ <- Stack Pointer
/// | %<n+m>          |
/// + ----------------+
/// | ...             |
/// ```
pub struct StackFrame {
    /// Alignment of the stack frame.
    alignment: usize,
    /// Total Stack frame size.
    size: usize,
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
    /// * `function`: Traget function.
    pub fn new(function: function::FunctionRef) -> Self {
        let mut size_map = HashMap::new();
        let mut align_map = HashMap::new();
        /* Process local variables associated with alloca instructions */
        for instr in &function.as_ref().instructions {
            match &*instr.as_ref() {
                crate::bitcode::instruction::Instruction::Alloca(alloca) => {
                    let dst_operand = &alloca.dst_operand;
                    let src_operand = &alloca.src_operand;
                    let alignment = alloca.alignment;

                    /* Further process src_operand */
                    let dst_operand = match dst_operand {
                        crate::bitcode::operand::Operand::LocalVariable(local_variable) => {
                            local_variable
                        }
                        _ => panic!(
                            "Destination opearnd of allcoa instruction should be local variable"
                        ),
                    };

                    /* Further process src_operand */
                    let src_operand = match src_operand {
                        crate::bitcode::operand::Operand::Constant(constant) => constant,
                        _ => panic!("Source operand of alloca instruction should be constant!"),
                    };

                    /* Further process src_operand */
                    let (ty, src_operand) = match &*src_operand.as_ref() {
                        crate::bitcode::constant::Constant::Integer { ty, value } => {
                            (ty.clone(), *value)
                        }
                        _ => panic!(
                            "Source operand of alloca instruction should be integer constant!"
                        ),
                    };

                    size_map.insert(
                        dst_operand.as_ref().get_identifier(),
                        ty.as_ref().size() * (src_operand as usize),
                    );
                    align_map.insert(dst_operand.as_ref().get_identifier(), alignment);
                }
                _ => { /* Ignore me */ }
            }
        }

        /* Process remaining local variables associated */
        for local_var in &function.as_ref().local_variables {
            if size_map.contains_key(&local_var.as_ref().get_identifier()) {
                continue;
            }

            let size = local_var.as_ref().size();
            let alignment = local_var.as_ref().alignment();

            size_map.insert(local_var.as_ref().get_identifier(), size);
            align_map.insert(local_var.as_ref().get_identifier(), alignment);
        }

        /* Get maximum alignment of local_variables */
        let mut maximum_alignment = *align_map
            .values()
            .max()
            .unwrap_or(&interpreter::STACK_ALIGNMENT);
        if maximum_alignment < interpreter::STACK_ALIGNMENT {
            maximum_alignment = interpreter::STACK_ALIGNMENT;
        }

        /* Process parameters */
        for param in &function.as_ref().parameters {
            let size = param.as_ref().size();
            let alignment = param.as_ref().size();

            size_map.insert(param.as_ref().get_identifier(), size);
            align_map.insert(param.as_ref().get_identifier(), alignment);
        }

        /* Allocate memory for local variables */
        let mut offset = 0usize;
        let mut offset_local_variables = HashMap::new();
        for (i, local_var) in function.as_ref().local_variables.iter().enumerate() {
            offset_local_variables.insert(local_var.as_ref().get_identifier(), offset);
            offset += local_var.as_ref().size();

            if let Some(next_param) = function.as_ref().local_variables.get(i + 1) {
                let alignment = next_param.as_ref().alignment();
                let reminder = offset % alignment;
                if reminder != 0 {
                    offset += alignment - reminder;
                }
            }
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

            let size = param.size();
            offset += size;

            let alignment = interpreter::STACK_ALIGNMENT;

            let reminder = offset % alignment;
            if reminder != 0 {
                offset += alignment - reminder;
            }
        }

        /* Optional: Offset of the return value */
        let ret_ty = match &*function.as_ref().ty.as_ref() {
            crate::bitcode::r#type::Type::Function {
                variadic: _,
                ret_ty,
                param_tys: _,
            } => ret_ty.clone(),
            _ => panic!("Type of function is non function type!"),
        };

        let offset_ret_value = match &*ret_ty.as_ref() {
            crate::bitcode::r#type::Type::Void => None,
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
    pub fn get_relative_offset_ret_value(&self) -> Option<usize> {
        self.offset_ret_value
    }

    #[cfg(test)]
    pub fn get_offset_local_variables(&self) -> &HashMap<usize, usize> {
        &self.offset_local_variables
    }
}
