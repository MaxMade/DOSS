//! Resolve instructions.

use crate::bitcode;
use crate::bitcode::instructions::instruction::InstructionRef;
use crate::bitcode::reference::Reference;

use crate::internal_bitcode;
use crate::internal_bitcode::bitcode::Bitcode as InternalBitcode;
use crate::internal_bitcode::instructions::instruction::InstructionInternalRef;
use crate::resolve::resolver::BitcodeResolver;

use crate::resolve::resolver::LookupWrapper;

impl BitcodeResolver {
    pub(in crate::resolve) fn create_and_resolve_instruction(
        &mut self,
        internal_bitcode: &InternalBitcode,
        internal_reference: InstructionInternalRef,
    ) -> InstructionRef {
        log::trace!(
            "Resolving {} (@{:p})",
            internal_reference,
            internal_reference.as_ptr()
        );
        if let Some(reference) = self
            .instructions
            .get(&LookupWrapper::new(internal_reference.clone()))
        {
            return reference.clone();
        }

        let reference = match &*internal_reference.as_ref() {
            crate::internal_bitcode::instructions::instruction::Instruction::Alloca(alloca) => {
                self.create_and_resolve_instruction_alloca(internal_bitcode, alloca)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::Store(store) => {
                self.create_and_resolve_instruction_store(internal_bitcode, store)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::Load(load) => {
                self.create_and_resolve_instruction_load(internal_bitcode, load)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::Ret(ret) => {
                self.create_and_resolve_instruction_ret(internal_bitcode, ret)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::Call(call) => {
                self.create_and_resolve_instruction_call(internal_bitcode, call)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::ICmp(icmp) => {
                self.create_and_resolve_instruction_icmp(internal_bitcode, icmp)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::Br(br) => {
                self.create_and_resolve_instruction_br(internal_bitcode, br)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::BinOp(bin_op) => {
                self.create_and_resolve_instruction_bin_op(internal_bitcode, bin_op)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::CastOp(cast_op) => {
                self.create_and_resolve_instruction_cast_op(internal_bitcode, cast_op)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::Gep(gep) => {
                self.create_and_resolve_instruction_gep(internal_bitcode, gep)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::Phi(phi) => {
                self.create_and_resolve_instruction_phi(internal_bitcode, phi)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::Switch(switch) => {
                self.create_and_resolve_instruction_switch(internal_bitcode, switch)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::Unreachable(
                unreachable,
            ) => self.create_and_resolve_instruction_unreachable(internal_bitcode, unreachable),
            crate::internal_bitcode::instructions::instruction::Instruction::Select(select) => {
                self.create_and_resolve_instruction_select(internal_bitcode, select)
            }
            crate::internal_bitcode::instructions::instruction::Instruction::ExtractValue(
                extract_value,
            ) => self.create_and_resolve_instruction_extract_value(internal_bitcode, extract_value),
            crate::internal_bitcode::instructions::instruction::Instruction::CompareExchange(
                cmp_exchange,
            ) => self.create_and_resolve_instruction_cmp_exchange(internal_bitcode, cmp_exchange),
            crate::internal_bitcode::instructions::instruction::Instruction::AtomicFence(
                atomic_fence,
            ) => self.create_and_resolve_instruction_atomic_fence(internal_bitcode, atomic_fence),
            crate::internal_bitcode::instructions::instruction::Instruction::AtomicRMW(
                atomic_rmw,
            ) => self.create_and_resolve_instruction_atomic_rmw(internal_bitcode, atomic_rmw),
            crate::internal_bitcode::instructions::instruction::Instruction::AtomicLoad(
                atomic_load,
            ) => self.create_and_resolve_instruction_atomic_load(internal_bitcode, atomic_load),
            crate::internal_bitcode::instructions::instruction::Instruction::AtomicStore(
                atomic_store,
            ) => self.create_and_resolve_instruction_atomic_store(internal_bitcode, atomic_store),
        };

        if let Some(_) = self.instructions.insert(
            LookupWrapper::new(internal_reference.clone()),
            reference.clone(),
        ) {
            panic!(
                "Resolving {} (@{:p}): Already resolved",
                internal_reference,
                internal_reference.as_ptr()
            );
        };

        return reference;
    }

    fn create_and_resolve_instruction_alloca(
        &mut self,
        internal_bitcode: &InternalBitcode,
        alloca: &internal_bitcode::instructions::alloca::Alloca,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Alloca(
            bitcode::instructions::alloca::Alloca {
                pc: alloca.pc.clone(),
                ty: self.create_and_resolve_type(alloca.ty.clone()),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, alloca.dst_operand.clone()),
                src_operand: self
                    .create_and_resolve_operand(internal_bitcode, alloca.src_operand.clone()),
                alignment: alloca.alignment.clone(),
                debug_info: alloca
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_store(
        &mut self,
        internal_bitcode: &InternalBitcode,
        store: &internal_bitcode::instructions::store::Store,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Store(
            bitcode::instructions::store::Store {
                pc: store.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, store.dst_operand.clone()),
                src_operand: self
                    .create_and_resolve_operand(internal_bitcode, store.src_operand.clone()),
                alignment: store.alignment.clone(),
                volatile: store.volatile.clone(),
                debug_info: store
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_load(
        &mut self,
        internal_bitcode: &InternalBitcode,
        load: &internal_bitcode::instructions::load::Load,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Load(
            bitcode::instructions::load::Load {
                pc: load.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, load.dst_operand.clone()),
                src_operand: self
                    .create_and_resolve_operand(internal_bitcode, load.src_operand.clone()),
                alignment: load.alignment.clone(),
                volatile: load.volatile.clone(),
                debug_info: load
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_ret(
        &mut self,
        internal_bitcode: &InternalBitcode,
        ret: &internal_bitcode::instructions::ret::Ret,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Ret(
            bitcode::instructions::ret::Ret {
                pc: ret.pc.clone(),
                operand: ret.operand.clone().map(|operand| {
                    self.create_and_resolve_operand(internal_bitcode, operand.clone())
                }),
                debug_info: ret
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_call(
        &mut self,
        internal_bitcode: &InternalBitcode,
        call: &internal_bitcode::instructions::call::Call,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Call(
            bitcode::instructions::call::Call {
                pc: call.pc.clone(),
                ty: self.create_and_resolve_type(call.ty.clone()),
                func: self.create_and_resolve_operand(internal_bitcode, call.func.clone()),
                dst_operand: call
                    .dst_operand
                    .clone()
                    .map(|operand| self.create_and_resolve_operand(internal_bitcode, operand)),
                parameters: call
                    .parameters
                    .iter()
                    .cloned()
                    .map(|parameter| self.create_and_resolve_operand(internal_bitcode, parameter))
                    .collect(),
                variadic: call.variadic.clone(),
                call_markers: call.call_markers.iter().cloned().collect(),
                debug_info: call
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_icmp(
        &mut self,
        internal_bitcode: &InternalBitcode,
        icmp: &internal_bitcode::instructions::icmp::ICmp,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::ICmp(
            bitcode::instructions::icmp::ICmp {
                pc: icmp.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, icmp.dst_operand.clone()),
                left_src_operand: self
                    .create_and_resolve_operand(internal_bitcode, icmp.left_src_operand.clone()),
                right_src_operand: self
                    .create_and_resolve_operand(internal_bitcode, icmp.right_src_operand.clone()),
                kind: icmp.kind.clone(),
                debug_info: icmp
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_br(
        &mut self,
        internal_bitcode: &InternalBitcode,
        br: &internal_bitcode::instructions::br::Br,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Br(
            bitcode::instructions::br::Br {
                pc: br.pc.clone(),
                condition: br
                    .condition
                    .clone()
                    .map(|operand| self.create_and_resolve_operand(internal_bitcode, operand)),
                dst_label: br.dst_label.clone(),
                if_true_dst_label: br.if_true_dst_label.clone(),
                if_false_dst_label: br.if_false_dst_label.clone(),
                dst: br.dst.clone(),
                if_true_dst: br.if_true_dst.clone(),
                if_false_dst: br.if_false_dst.clone(),
                debug_info: br
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_bin_op(
        &mut self,
        internal_bitcode: &InternalBitcode,
        bin_op: &internal_bitcode::instructions::bin_op::BinOp,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::BinOp(
            bitcode::instructions::bin_op::BinOp {
                pc: bin_op.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, bin_op.dst_operand.clone()),
                left_src_operand: self
                    .create_and_resolve_operand(internal_bitcode, bin_op.left_src_operand.clone()),
                right_src_operand: self
                    .create_and_resolve_operand(internal_bitcode, bin_op.right_src_operand.clone()),
                opcode: bin_op.opcode.clone(),
                poison_signed_overflow: bin_op.poison_signed_overflow.clone(),
                poison_unsigned_overflow: bin_op.poison_unsigned_overflow.clone(),
                poison_non_exact: bin_op.poison_non_exact.clone(),
                debug_info: bin_op
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_cast_op(
        &mut self,
        internal_bitcode: &InternalBitcode,
        cast_op: &internal_bitcode::instructions::cast_op::CastOp,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::CastOp(
            bitcode::instructions::cast_op::CastOp {
                pc: cast_op.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, cast_op.dst_operand.clone()),
                src_operand: self
                    .create_and_resolve_operand(internal_bitcode, cast_op.src_operand.clone()),
                dst_ty: self.create_and_resolve_type(cast_op.dst_ty.clone()),
                src_ty: self.create_and_resolve_type(cast_op.src_ty.clone()),
                opcode: cast_op.opcode.clone(),
                debug_info: cast_op
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_gep(
        &mut self,
        internal_bitcode: &InternalBitcode,
        gep: &internal_bitcode::instructions::gep::Gep,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Gep(
            bitcode::instructions::gep::Gep {
                pc: gep.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, gep.dst_operand.clone()),
                src_operand: self
                    .create_and_resolve_operand(internal_bitcode, gep.src_operand.clone()),
                in_bounds: gep.in_bounds.clone(),
                base_ty: self.create_and_resolve_type(gep.base_ty.clone()),
                offsets: gep
                    .offsets
                    .iter()
                    .cloned()
                    .map(|offset| self.create_and_resolve_operand(internal_bitcode, offset))
                    .collect(),
                debug_info: gep
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_phi(
        &mut self,
        internal_bitcode: &InternalBitcode,
        phi: &internal_bitcode::instructions::phi::Phi,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Phi(
            bitcode::instructions::phi::Phi {
                pc: phi.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, phi.dst_operand.clone()),
                src_operands: phi
                    .src_operands
                    .iter()
                    .cloned()
                    .map(|(id, operand)| {
                        (
                            id,
                            self.create_and_resolve_operand(internal_bitcode, operand),
                        )
                    })
                    .collect(),
                debug_info: phi
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_switch(
        &mut self,
        internal_bitcode: &InternalBitcode,
        switch: &internal_bitcode::instructions::switch::Switch,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Switch(
            bitcode::instructions::switch::Switch {
                pc: switch.pc.clone(),
                condition: self
                    .create_and_resolve_operand(internal_bitcode, switch.condition.clone()),
                values: switch
                    .values
                    .iter()
                    .cloned()
                    .map(|value| self.create_and_resolve_operand(internal_bitcode, value))
                    .collect(),
                default_label: switch.default_label.clone(),
                labels: switch.labels.clone(),
                default_label_dst: switch.default_label_dst.clone(),
                labels_dst: switch.labels_dst.clone(),
                debug_info: switch
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_unreachable(
        &mut self,
        internal_bitcode: &InternalBitcode,
        unreachable: &internal_bitcode::instructions::unreachable::Unreachable,
    ) -> InstructionRef {
        Reference::new(
            bitcode::instructions::instruction::Instruction::Unreachable(
                bitcode::instructions::unreachable::Unreachable {
                    pc: unreachable.pc.clone(),
                    debug_info: unreachable.debug_info.as_ref().map(|debug_info| {
                        self.resolve_metadata(internal_bitcode, debug_info.clone())
                    }),
                },
            ),
        )
    }

    fn create_and_resolve_instruction_select(
        &mut self,
        internal_bitcode: &InternalBitcode,
        select: &internal_bitcode::instructions::select::Select,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::Select(
            bitcode::instructions::select::Select {
                pc: select.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, select.dst_operand.clone()),
                condition: self
                    .create_and_resolve_operand(internal_bitcode, select.condition.clone()),
                true_operand: self
                    .create_and_resolve_operand(internal_bitcode, select.true_operand.clone()),
                false_operand: self
                    .create_and_resolve_operand(internal_bitcode, select.false_operand.clone()),
                debug_info: select
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_extract_value(
        &mut self,
        internal_bitcode: &InternalBitcode,
        extract_value: &internal_bitcode::instructions::extract_val::ExtractValue,
    ) -> InstructionRef {
        Reference::new(
            bitcode::instructions::instruction::Instruction::ExtractValue(
                bitcode::instructions::extract_val::ExtractValue {
                    pc: extract_value.pc.clone(),
                    dst_operand: self.create_and_resolve_operand(
                        internal_bitcode,
                        extract_value.dst_operand.clone(),
                    ),
                    src_operand: self.create_and_resolve_operand(
                        internal_bitcode,
                        extract_value.src_operand.clone(),
                    ),
                    indices: extract_value.indices.clone(),
                    debug_info: extract_value.debug_info.as_ref().map(|debug_info| {
                        self.resolve_metadata(internal_bitcode, debug_info.clone())
                    }),
                },
            ),
        )
    }

    fn create_and_resolve_instruction_cmp_exchange(
        &mut self,
        internal_bitcode: &InternalBitcode,
        cmp_exchange: &internal_bitcode::instructions::cmpxchg::CompareExchange,
    ) -> InstructionRef {
        Reference::new(
            bitcode::instructions::instruction::Instruction::CompareExchange(
                bitcode::instructions::cmpxchg::CompareExchange {
                    pc: cmp_exchange.pc.clone(),
                    dst_operand: self.create_and_resolve_operand(
                        internal_bitcode,
                        cmp_exchange.dst_operand.clone(),
                    ),
                    src_operand: self.create_and_resolve_operand(
                        internal_bitcode,
                        cmp_exchange.src_operand.clone(),
                    ),
                    alignment: cmp_exchange.alignment.clone(),
                    volatile: cmp_exchange.volatile.clone(),
                    expected_value: self.create_and_resolve_operand(
                        internal_bitcode,
                        cmp_exchange.expected_value.clone(),
                    ),
                    next_value: self.create_and_resolve_operand(
                        internal_bitcode,
                        cmp_exchange.next_value.clone(),
                    ),
                    weak: cmp_exchange.weak.clone(),
                    ssid: cmp_exchange.ssid.clone(),
                    success_ordering: cmp_exchange.success_ordering.clone(),
                    failure_ordering: cmp_exchange.failure_ordering.clone(),
                    debug_info: cmp_exchange.debug_info.as_ref().map(|debug_info| {
                        self.resolve_metadata(internal_bitcode, debug_info.clone())
                    }),
                },
            ),
        )
    }

    fn create_and_resolve_instruction_atomic_fence(
        &mut self,
        internal_bitcode: &InternalBitcode,
        atomic_fence: &internal_bitcode::instructions::atomicfence::AtomicFence,
    ) -> InstructionRef {
        Reference::new(
            bitcode::instructions::instruction::Instruction::AtomicFence(
                bitcode::instructions::atomicfence::AtomicFence {
                    pc: atomic_fence.pc.clone(),
                    ssid: atomic_fence.ssid.clone(),
                    ordering: atomic_fence.ordering.clone(),
                    debug_info: atomic_fence.debug_info.as_ref().map(|debug_info| {
                        self.resolve_metadata(internal_bitcode, debug_info.clone())
                    }),
                },
            ),
        )
    }

    fn create_and_resolve_instruction_atomic_rmw(
        &mut self,
        internal_bitcode: &InternalBitcode,
        atomic_rmw: &internal_bitcode::instructions::atomicrmw::AtomicRMW,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::AtomicRMW(
            bitcode::instructions::atomicrmw::AtomicRMW {
                pc: atomic_rmw.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, atomic_rmw.dst_operand.clone()),
                src_operand: self
                    .create_and_resolve_operand(internal_bitcode, atomic_rmw.src_operand.clone()),
                alignment: atomic_rmw.alignment.clone(),
                opcode: atomic_rmw.opcode.clone(),
                volatile: atomic_rmw.volatile.clone(),
                next_value: self
                    .create_and_resolve_operand(internal_bitcode, atomic_rmw.next_value.clone()),
                ssid: atomic_rmw.ssid.clone(),
                ordering: atomic_rmw.ordering.clone(),
                debug_info: atomic_rmw
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_atomic_load(
        &mut self,
        internal_bitcode: &InternalBitcode,
        atomic_load: &internal_bitcode::instructions::atomicload::AtomicLoad,
    ) -> InstructionRef {
        Reference::new(bitcode::instructions::instruction::Instruction::AtomicLoad(
            bitcode::instructions::atomicload::AtomicLoad {
                pc: atomic_load.pc.clone(),
                dst_operand: self
                    .create_and_resolve_operand(internal_bitcode, atomic_load.dst_operand.clone()),
                src_operand: self
                    .create_and_resolve_operand(internal_bitcode, atomic_load.src_operand.clone()),
                alignment: atomic_load.alignment.clone(),
                volatile: atomic_load.volatile.clone(),
                ssid: atomic_load.ssid.clone(),
                ordering: atomic_load.ordering.clone(),
                debug_info: atomic_load
                    .debug_info
                    .as_ref()
                    .map(|debug_info| self.resolve_metadata(internal_bitcode, debug_info.clone())),
            },
        ))
    }

    fn create_and_resolve_instruction_atomic_store(
        &mut self,
        internal_bitcode: &InternalBitcode,
        atomic_store: &internal_bitcode::instructions::atomicstore::AtomicStore,
    ) -> InstructionRef {
        Reference::new(
            bitcode::instructions::instruction::Instruction::AtomicStore(
                bitcode::instructions::atomicstore::AtomicStore {
                    pc: atomic_store.pc.clone(),
                    dst_operand: self.create_and_resolve_operand(
                        internal_bitcode,
                        atomic_store.dst_operand.clone(),
                    ),
                    src_operand: self.create_and_resolve_operand(
                        internal_bitcode,
                        atomic_store.src_operand.clone(),
                    ),
                    alignment: atomic_store.alignment.clone(),
                    volatile: atomic_store.volatile.clone(),
                    ssid: atomic_store.ssid.clone(),
                    ordering: atomic_store.ordering.clone(),
                    debug_info: atomic_store.debug_info.as_ref().map(|debug_info| {
                        self.resolve_metadata(internal_bitcode, debug_info.clone())
                    }),
                },
            ),
        )
    }
}
