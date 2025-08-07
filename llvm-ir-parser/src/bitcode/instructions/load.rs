//! Load instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::r#type::Typed;
use core::fmt::Display;

use crate::bitcode::operand;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Load instruction.
///
/// The `load` instruction is used to read from memory.
///
/// # Syntax
///
/// ```llvm
/// <result> = load [volatile] <ty>, ptr <pointer>[, align <alignment>][, !nontemporal !<nontemp_node>][, !invariant.load !<empty_node>][, !invariant.group !<empty_node>][, !nonnull !<empty_node>][, !dereferenceable !<deref_bytes_node>][, !dereferenceable_or_null !<deref_bytes_node>][, !align !<align_node>][, !noundef !<empty_node>]
/// <result> = load atomic [volatile] <ty>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>]
/// ```
///
/// See [`load` Instruction](https://llvm.org/docs/LangRef.html#load-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Load {
    /// ** program counter.
    pub(crate) pc: program_counter::PC,

    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Source operand.
    pub src_operand: operand::Operand,
    /// Required alignment of source operand.
    pub alignment: usize,
    /// Volatile flag.
    pub volatile: bool,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl Load {
    /// Create new `load` instruction.
    pub fn new(
        dst_operand: operand::Operand,
        src_operand: operand::Operand,
        alignment: usize,
        volatile: bool,
    ) -> Self {
        Self {
            pc: 0,
            dst_operand,
            src_operand,
            alignment,
            volatile,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Load {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for Load {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Load {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Load {
    fn is_binary(&self) -> bool {
        false
    }

    fn get_left_operand(&self) -> operand::Operand {
        panic!()
    }

    fn get_right_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl TerminatorInstruction for Load {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Load {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::Operand {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for Load {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for Load {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = load", self.dst_operand)?;
        if self.volatile {
            write!(f, " volatile")?;
        }
        write!(
            f,
            " {}, {} {}, align {}",
            self.dst_operand.typed(),
            self.src_operand.typed(),
            self.src_operand,
            self.alignment
        )?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
