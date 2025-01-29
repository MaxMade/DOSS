//! Pass manager.

#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "std")]
use std::{fs::File, sync::Mutex};

#[cfg(feature = "std")]
use crate::passes::transformations::assembly::AssemblyPass;

use alloc::boxed::Box;
use alloc::collections::btree_set::BTreeSet;
use alloc::vec::Vec;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::compiler::compiler::CompilerFnState;
use crate::compiler::symbol::SymbolID;
use crate::passes::analysis::cfg::CFGPass;
use crate::passes::analysis::def_use::DefinitionUsesPass;
use crate::passes::analysis::dfn::DFNPass;
use crate::passes::analysis::dom::DomTreePass;
use crate::passes::analysis::lifetime::LifetimePass;
use crate::passes::analysis::loops::LoopsPass;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::transformations::calling_convention::CallingConventionPass;
use crate::passes::transformations::code_generation::CodeGenerationPass;
use crate::passes::transformations::dce::DCEPass;
use crate::passes::transformations::linear_scan::LinearScanPass;
use crate::passes::transformations::lowering::LoweringPass;
use crate::passes::transformations::post_simplifications::PostSimplificationPass;
use crate::passes::transformations::pre_simplifications::PreSimplificationPass;

/// [`Pass`] manager.
///
/// The [`Pass`] resolves the dependency graph and invoke the registered [`Pass`]es
/// in topological order.
#[derive(Debug)]
pub struct PassManager<'a, Alloc: Allocator, Asm: Assembler<Alloc>> {
    passes: Vec<Box<dyn Pass<Alloc, Asm> + 'a>>,
}

impl<'a, Alloc: Allocator + 'a, Asm: Assembler<Alloc> + 'a> PassManager<'a, Alloc, Asm> {
    /// Create an empty [`PassManager`].
    pub fn new() -> Self {
        Self { passes: Vec::new() }
    }

    /// Register new pass.
    pub fn register_pass<T: Pass<Alloc, Asm> + 'a>(&mut self, pass: T) {
        self.passes.push(Box::new(pass));
    }

    /// Finalize initialization of [`PassManager`] by calculating its dependency graph.
    pub fn finalize(&mut self) -> Result<(), PassError> {
        // Sanity Check #1: No duplicate passes
        for (i, pass_i) in self.passes.iter().enumerate() {
            for (j, pass_j) in self.passes.iter().enumerate() {
                if i != j {
                    for pass_identifier_i in pass_i.pass_identifiers() {
                        for pass_jdentifier_j in pass_j.pass_identifiers() {
                            if pass_identifier_i == pass_jdentifier_j {
                                let err = PassError::DuplicatePass;
                                log::error!("Unable to calculate dependency graph: {}", err);
                                return Err(err);
                            }
                        }
                    }
                }
            }
        }

        // Sanity Check #2: Satisfied pass requirements
        for (i, pass_i) in self.passes.iter().enumerate() {
            'outer: for required_passes in pass_i.required_passes() {
                for (j, pass_j) in self.passes.iter().enumerate() {
                    if i != j {
                        for given_passes in pass_j.pass_identifiers() {
                            if required_passes == given_passes {
                                continue 'outer;
                            }
                        }
                    }
                }

                let err = PassError::MissingPass;
                log::error!("Unable to calculate dependency graph: {}", err);
                return Err(err);
            }
        }

        // Calculate dependency graph
        let mut identifiers = BTreeSet::new();
        let mut working_set = Vec::new();
        core::mem::swap(&mut self.passes, &mut working_set);
        while !working_set.is_empty() {
            let position = working_set.iter().position(|pass| {
                pass.required_passes()
                    .iter()
                    .all(|identifier| identifiers.contains(identifier))
            });
            match position {
                None => {
                    let error = PassError::CyclicDependency;
                    log::error!("Unable to calculate dependency graph: {}", error);
                    return Err(error);
                }
                Some(position) => {
                    let pass = working_set.remove(position);
                    identifiers.extend(pass.pass_identifiers().iter().cloned());
                    self.passes.push(pass);
                }
            }
        }

        Ok(())
    }

    fn base() -> Self {
        let mut pass_manager = Self::new();

        let lowering_pass = LoweringPass::new();
        pass_manager.register_pass(lowering_pass);

        let def_uses_pass = DefinitionUsesPass::new();
        pass_manager.register_pass(def_uses_pass);

        let pre_simplification_pass = PreSimplificationPass::new();
        pass_manager.register_pass(pre_simplification_pass);

        let cfg_pass = CFGPass::new();
        pass_manager.register_pass(cfg_pass);

        let dce_pass = DCEPass::new();
        pass_manager.register_pass(dce_pass);

        let dfn_pass = DFNPass::new();
        pass_manager.register_pass(dfn_pass);

        let dom_pass = DomTreePass::new();
        pass_manager.register_pass(dom_pass);

        let loop_pass = LoopsPass::new();
        pass_manager.register_pass(loop_pass);

        let lifetime_pass = LifetimePass::new();
        pass_manager.register_pass(lifetime_pass);

        let linear_scan = LinearScanPass::new();
        pass_manager.register_pass(linear_scan);

        let calling_convention = CallingConventionPass::new();
        pass_manager.register_pass(calling_convention);

        let code_generation = CodeGenerationPass::new();
        pass_manager.register_pass(code_generation);

        let post_simplification_pass = PostSimplificationPass::new();
        pass_manager.register_pass(post_simplification_pass);

        pass_manager
    }

    /// Get initialized [`PassManager`] with all default passes used for AOT compilation to output
    /// GNU assembler.
    #[cfg(feature = "std")]
    pub fn default_aot_asm(file: &'a Mutex<File>) -> Result<Self, PassError> {
        let mut pass_manager = Self::base();

        let assemby_pass = AssemblyPass::new(file);
        pass_manager.register_pass(assemby_pass);

        if let Err(error) = pass_manager.finalize() {
            log::error!("Unable to initialize pass manager: {}", error);
            return Err(error);
        }

        Ok(pass_manager)
    }

    /// Get initialized [`PassManager`] with all default passes used for JIT compilation.
    pub fn default_jit() -> Result<Self, PassError> {
        let mut pass_manager = Self::base();

        if let Err(error) = pass_manager.finalize() {
            log::error!("Unable to initialize pass manager: {}", error);
            return Err(error);
        }

        Ok(pass_manager)
    }

    /// Try to compute dependency graph and run all register passes in topological order.
    pub fn run_passes(
        &self,
        target: SymbolID,
        compiler_state: &mut CompilerFnState<Alloc, Asm>,
    ) -> Result<SymbolID, PassError> {
        let mut target = target;
        let mut cached_targets = Vec::new();

        let num_passes = self.passes.len();
        for i in 0..num_passes {
            cached_targets.push(target.clone());

            let (first, second) = self.passes.split_at(i);

            // Execute pass.
            let pass = &second[0];
            target = match pass.run_pass(target, compiler_state) {
                Ok(target) => target,
                Err(error) => {
                    log::error!(
                        "Unable to execute pass {:?}: {}",
                        pass.pass_identifiers(),
                        error
                    );
                    return Err(error);
                }
            };

            // Re-run invalidated passes.
            let invalidated_passes = pass.invalidated_passes();
            for (i, pass) in first.iter().enumerate() {
                if pass.pass_identifiers().iter().any(|pass| {
                    invalidated_passes
                        .iter()
                        .any(|invalidated_pass| pass == invalidated_pass)
                }) {
                    match pass.run_pass(cached_targets[i].clone(), compiler_state) {
                        Ok(target) => target,
                        Err(error) => {
                            log::error!(
                                "Unable to execute pass {:?}: {}",
                                pass.pass_identifiers(),
                                error
                            );
                            return Err(error);
                        }
                    };
                }
            }
        }

        return Ok(target);
    }
}
