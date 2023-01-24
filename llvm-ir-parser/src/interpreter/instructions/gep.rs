use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::instructions::gep;
use crate::error;
use crate::interpreter::interpreter;
use crate::interpreter::values::value;

impl interpreter::Interpreter {
    /// Interpret `gep` instruction
    ///
    /// * `gep`: Instruction
    pub fn interpret_gep(&mut self, gep: &gep::Gep) -> Result<(), error::JitError> {
        /* Get source value */
        let src_operand = &gep.src_operand;
        let src_value = self.get_value_from_operand(src_operand);
        log::debug!("Value of '{}': {}", src_operand, src_value);

        /* Get destination value */
        let dst_operand = &gep.dst_operand;
        let mut dst_value = self.get_value_from_operand(dst_operand);

        /* Get resulting pointer */
        let mut dst_ptr: *mut u8 = match src_value {
            value::Value::PointerValue(value) => value.val,
            value::Value::ArrayValue(value) => value.ptr,
            value::Value::StructValue(value) => value.ptr,
            _ => panic!(
                "Unable to calculate offset from base pointer for invalid value: {}",
                src_value
            ),
        };
        let mut dst_ty = ty::TypeRef::new(ty::Type::Pointer {
            ty: gep.src_ty.clone(),
            addr_space: 0,
        });
        for offset in &gep.offsets {
            let offset_value = self.get_value_from_operand(offset);
            let offset = match offset_value {
                value::Value::Int8Value(value) => value.val as usize,
                value::Value::Int16Value(value) => value.val as usize,
                value::Value::Int32Value(value) => value.val as usize,
                value::Value::Int64Value(value) => value.val as usize,
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::error!(
                        "Unable to determine offset for getelementptr instruction: {}",
                        error
                    );
                    return Err(error);
                }
            };

            let relative_offset = match dst_ty.as_ref().offset_of(offset) {
                Some(relative_offset) => relative_offset,
                None => todo!(),
            };

            /* Update dst_ptr */
            dst_ptr = unsafe { dst_ptr.add(relative_offset) };

            /* Update dst_ty */
            match &*dst_ty.clone().as_ref() {
                ty::Type::Pointer { ty, addr_space: _ } => {
                    dst_ty = ty.clone();
                }
                ty::Type::Array { len, ty } => {
                    if offset >= *len {
                        let error = error::JitError::NonCompatibleType;
                        log::error!(
                            "Unable process offset of {} within member of type {} for getelementptr instruction: {}",
                            offset,
                            dst_ty,
                            error
                        );
                        return Err(error);
                    }

                    dst_ty = ty.clone();
                }
                ty::Type::Struct {
                    name: _,
                    packed: _,
                    tys,
                } => {
                    if offset >= tys.len() {
                        let error = error::JitError::NonCompatibleType;
                        log::error!(
                            "Unable process offset of {} within member of type {} for getelementptr instruction: {}",
                            offset,
                            dst_ty,
                            error
                        );
                        return Err(error);
                    }

                    dst_ty = tys[offset].clone();
                }
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::error!(
                        "Unable process offset of {} within member of type {} for getelementptr instruction: {}",
                        offset,
                        dst_ty,
                        error
                    );
                    return Err(error);
                }
            }
        }

        match &mut dst_value {
            value::Value::PointerValue(dst_value) => dst_value.val = dst_ptr,
            _ => panic!("Destination of getelementptr instruction must be a pointer value!"),
        }
        self.write_value(&dst_value);

        log::debug!("Value of '{}': {}", dst_operand, dst_value);

        /* Increment program counter */
        self.pc += 1;

        Ok(())
    }
}
