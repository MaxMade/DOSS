//! Calculate definition and use of variables.

//! Definition and use of variables.

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::btree_map::Iter as MapIter;
use alloc::collections::btree_set::BTreeSet;
use alloc::collections::btree_set::Iter as SetIter;

use crate::compiler::compiler::Compiler;
use crate::compiler::compiler::CompilerState;
use crate::compiler::symbol::SymbolID;

use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::Operand;
use crate::lowered::operand::VirtualRegister;
use crate::lowered::operand::VirtualRegisterIndirect;
use crate::lowered::position::Position;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

/// Definition and uses [`Position`]\(s\) for [`VirtualRegister`].
#[derive(Debug)]
pub struct DefinitionUses {
    definition: BTreeMap<VirtualRegister, Position>,
    uses: BTreeMap<VirtualRegister, BTreeSet<Position>>,
}

impl DefinitionUses {
    /// Create a new [`DefinitionUses`] instance.
    pub fn new() -> Self {
        Self {
            definition: BTreeMap::new(),
            uses: BTreeMap::new(),
        }
    }

    /// Get [`Iterator`] over all definitions.
    pub fn definitions(&self) -> MapIter<'_, VirtualRegister, Position> {
        self.definition.iter()
    }

    /// Get [`Iterator`] over all uses.
    pub fn uses<'a>(
        &'a self,
    ) -> impl Iterator<Item = (&'a VirtualRegister, impl Iterator<Item = &'a Position> + 'a)> + 'a
    {
        self.uses
            .iter()
            .map(|(reg, positions)| (reg, positions.iter()))
    }

    /// Get [`Position`] for definition of `virt_reg`.
    pub fn get_defintion(&self, virt_reg: &VirtualRegister) -> &Position {
        self.definition.get(virt_reg).unwrap()
    }

    /// Get [`Position`] for definition of `virt_reg`.
    pub fn get_uses(&self, virt_reg: &VirtualRegister) -> SetIter<'_, Position> {
        static EMPTY_MAP: BTreeSet<Position> = BTreeSet::new();
        match self.uses.get(virt_reg) {
            Some(uses) => uses.iter(),
            None => EMPTY_MAP.iter(),
        }
    }

    fn insert_definition(&mut self, virt_reg: VirtualRegister, position: Position) {
        let mut position = position;
        match self.definition.get_mut(&virt_reg) {
            Some(other) => {
                assert!(other.basic_block() == position.basic_block());
                if position < *other {
                    core::mem::swap(other, &mut position);
                }
                self.insert_use(virt_reg, position);
            }
            None => {
                self.definition.insert(virt_reg.clone(), position);
            }
        };
    }

    fn insert_use(&mut self, virt_reg: VirtualRegister, position: Position) {
        match self.uses.get_mut(&virt_reg) {
            Some(uses) => {
                uses.insert(position);
            }
            None => {
                let mut uses = BTreeSet::new();
                uses.insert(position);
                self.uses.insert(virt_reg, uses);
            }
        }
    }
}

/// Pass to construct [`DefinitionUses`]
#[derive(Debug)]
pub struct DefinitionUsesPass {}

impl DefinitionUsesPass {
    /// Create a new DefinitionUses pass.
    pub fn new() -> Self {
        Self {}
    }
}

impl Pass for DefinitionUsesPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::DefUses];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[PassIdentifier::Lowering]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn invalidate_state(&self, _: &mut CompilerState) {
        // Nothing to do here!
    }

    fn cleanup_state(&self, state: &mut CompilerState) {
        state.invalidate_def_uses();
    }

    fn run_pass<'a>(
        &self,
        target: SymbolID,
        compiler: &Compiler,
        compiler_state: &mut CompilerState,
    ) -> Result<SymbolID, PassError> {
        // Find function associated with target
        let symbol = compiler.symbols.get_by_id(target);

        // Early Out: do not perform any analysis on external functions
        if symbol.external() {
            return Ok(target);
        }

        let function = compiler_state.lowered_function();

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::DefUses,
            function.identifier()
        );

        let mut def_uses = DefinitionUses::new();
        for basic_block in function.basic_blocks() {
            let basic_block_id = basic_block.get_id();

            for phi in basic_block.phi() {
                let position = basic_block.first_position();
                phi.for_each_output_operand(|operand: &Operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            def_uses.insert_definition(virt_reg.clone(), position);
                        }
                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            def_uses.insert_definition(virt_reg_a.clone(), position);
                            def_uses.insert_definition(virt_reg_b.clone(), position);
                        }
                        _ => { /* Nothing to do here! */ }
                    }
                });
            }

            for instruction in basic_block.instructions() {
                let instruction_idx = instruction.get_idx();
                let position = Position::new(symbol.id(), basic_block_id, instruction_idx);

                instruction.for_each_output_operand(|operand: &Operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            def_uses.insert_definition(virt_reg.clone(), position);
                        }
                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            def_uses.insert_definition(virt_reg_a.clone(), position);
                            def_uses.insert_definition(virt_reg_b.clone(), position);
                        }
                        Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            ..
                        }) => {
                            def_uses.insert_use(virt_reg.clone(), position);
                        }
                        _ => { /* Nothing to do here! */ }
                    }
                });

                instruction.for_each_input_operand(|operand: &Operand| {
                    match operand {
                        Operand::VirtualRegister(virt_reg) => {
                            def_uses.insert_use(virt_reg.clone(), position);
                        }
                        Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                            def_uses.insert_use(virt_reg_a.clone(), position);
                            def_uses.insert_use(virt_reg_b.clone(), position);
                        }
                        Operand::VirtualRegisterIndirect(VirtualRegisterIndirect {
                            virt_reg,
                            ..
                        }) => {
                            def_uses.insert_use(virt_reg.clone(), position);
                        }
                        _ => { /* Nothing to do here! */ }
                    }
                });
            }
        }

        compiler_state.set_def_uses(def_uses);
        Ok(target)
    }
}
