//! Analysis pass to identify natural loops.
//!
//! Based on `9.6.6 Natural Loops` of `Compilers: Principles, Techniques, and Tools`.

use core::cmp::Ordering;
use core::fmt::Display;
use core::marker::PhantomData;
use core::slice::Iter;

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use crate::assembler::allocator::Allocator;
use crate::assembler::assembler::Assembler;
use crate::compiler::compiler::Compiler;
use crate::lowered::basic_block::BasicBlockID;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;
use crate::passes::pass::PassTarget;

#[derive(Debug, Clone)]
/// Edge within control-flow graph
pub struct Edge {
    /// Origin `BasicBlock`
    pub from: BasicBlockID,
    /// Destination `BasicBlock`
    pub to: BasicBlockID,
}

impl Edge {
    /// Create a new edge
    pub fn new(from: BasicBlockID, to: BasicBlockID) -> Self {
        Self { from, to }
    }

    /// Get `from` `BasicBlockID`.
    pub fn from(&self) -> BasicBlockID {
        self.from
    }

    /// Get `to` `BasicBlockID`.
    pub fn to(&self) -> BasicBlockID {
        self.to
    }
}

impl Display for Edge {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} -> {}", self.from, self.to)
    }
}

impl Eq for Edge {}

impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        self.from == other.from && self.to == other.to
    }
}

impl Ord for Edge {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        match self.from.cmp(&other.from) {
            Ordering::Less => return Ordering::Less,
            Ordering::Greater => return Ordering::Greater,
            Ordering::Equal => {}
        };

        return self.to.cmp(&other.to);
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if let Some(ordering) = self.from.partial_cmp(&other.from) {
            match ordering {
                Ordering::Less => return Some(Ordering::Less),
                Ordering::Greater => return Some(Ordering::Greater),
                Ordering::Equal => {}
            }
        }

        return self.to.partial_cmp(&other.to);
    }
}

/// Abstraction of a natural loop.
#[derive(Debug)]
pub struct NaturalLoop {
    edge: Edge,
    basic_blocks: Vec<BasicBlockID>,
}

impl NaturalLoop {
    /// Create a new natural loop consisting of `basic_blocks` and a `back_edge`.
    pub fn new<Iter: Iterator<Item = BasicBlockID>>(back_edge: Edge, basic_blocks: Iter) -> Self {
        Self {
            edge: back_edge,
            basic_blocks: Vec::from_iter(basic_blocks.into_iter()),
        }
    }

    /// Get basic blocks associated with natural loop.
    pub fn basic_blocks(&self) -> Iter<'_, BasicBlockID> {
        self.basic_blocks.iter()
    }

    /// Get back edge.
    pub fn back_edge(&self) -> Edge {
        self.edge.clone()
    }
}

/// Abstraction of natural loops for one particular function.
#[derive(Debug)]
pub struct Loops {
    /// Set of all retreating edges.
    pub retreating_edges: BTreeSet<Edge>,
    /// Set of all back edges.
    pub back_edges: BTreeSet<Edge>,
    /// List of all natural loops.
    pub natural_loops: Vec<NaturalLoop>,
}

impl Loops {
    /// Create a empty Loops.
    pub fn new() -> Self {
        Self {
            retreating_edges: BTreeSet::new(),
            back_edges: BTreeSet::new(),
            natural_loops: Vec::new(),
        }
    }

    /// Check if Control-flow graph is reducible
    pub fn is_reducible(&self) -> bool {
        self.retreating_edges.is_subset(&self.back_edges)
    }
}

/// Pass to construct control flow graph of every function known to bitcode module.
#[derive(Debug)]
pub struct LoopsPass<Alloc: Allocator, Asm: Assembler<Alloc>> {
    allocator: PhantomData<Alloc>,
    assembler: PhantomData<Asm>,
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> LoopsPass<Alloc, Asm> {
    /// Create a new Loops pass.
    pub fn new() -> Self {
        Self {
            allocator: PhantomData,
            assembler: PhantomData,
        }
    }
}

impl<Alloc: Allocator, Asm: Assembler<Alloc>> Pass<Alloc, Asm> for LoopsPass<Alloc, Asm> {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::Loops];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::CFG,
            PassIdentifier::DCE,
            PassIdentifier::DFN,
            PassIdentifier::DOM,
        ]
    }

    fn invalidated_passes(&self) -> &[PassIdentifier] {
        &[]
    }

    fn run_pass(
        &mut self,
        target: PassTarget,
        jit: &mut Compiler<Alloc, Asm>,
    ) -> Result<PassTarget, PassError> {
        // Find function associated with target
        let function_index = match &target {
            PassTarget::Lowered(function_index) => function_index,
            _ => panic!(
                "Unexpected target \"{}\" for {} pass",
                target,
                PassIdentifier::Loops
            ),
        };
        let function = jit.lowered_functions.get(function_index).unwrap();

        // Early Out: do not perform any analysis on external functions
        if function.is_external() {
            return Ok(target);
        }

        log::debug!(
            "Running {} pass on function '{}'",
            PassIdentifier::Loops,
            function.identifier()
        );

        // Get CFG
        let cfg = jit.cfgs.get(&function.get_idx()).unwrap();

        // Get DFN numbering
        let dfn = jit.dfn.get(&function.get_idx()).unwrap();

        // Get DOM
        let dom = jit.doms.get(&function.get_idx()).unwrap();

        // Create an empty Loops
        let mut loops = Loops::new();

        // Step 1: Identify all retreating edges
        log::trace!("Identify retreating edges");
        for (pred, succs) in cfg.successors.iter() {
            for succ in succs {
                let dfn_pred = dfn.get_in_order_num(*pred);
                let dfn_succ = dfn.get_in_order_num(*succ);

                if dfn_succ <= dfn_pred {
                    let edge = Edge::new(*pred, *succ);
                    log::trace!("Found retreating edge: {}", edge);
                    loops.retreating_edges.insert(edge);
                }
            }
        }

        // Step 2: Identify all back edges
        log::trace!("Identify back edges");
        for edge in loops.retreating_edges.iter() {
            if dom.doms.get(&edge.from).unwrap().contains(&edge.to) {
                log::trace!("Found back edge: {}", edge);
                loops.back_edges.insert(edge.clone());
            }
        }

        assert!(
            loops.retreating_edges.is_subset(&loops.back_edges),
            "Function \"{}\" is not reducible!",
            function.identifier()
        );

        // Step 3: Identify all netural loops
        log::trace!("Identify natural loops");
        for edge in loops.back_edges.iter() {
            log::trace!("Examine natural loop backed by back edge {}", edge);

            // Perform depth-first search starting at `from` ending at `to`
            let mut natural_loop = BTreeSet::new();
            natural_loop.insert(edge.to);
            log::trace!("Add {} to natural loop", edge.to);

            let mut eval_stack = Vec::with_capacity(function.basic_blocks().len());
            eval_stack.push(edge.from);

            while let Some(basic_block) = eval_stack.pop() {
                // Otherwise try to insert
                if !natural_loop.insert(basic_block) {
                    continue;
                }
                log::trace!("Add {} to natural loop", basic_block);

                // If basic block was not visited so far, examine its predecessors
                eval_stack.extend(cfg.get_predecessors(basic_block));
            }

            loops
                .natural_loops
                .push(NaturalLoop::new(edge.clone(), natural_loop.into_iter()));
        }

        // Add Loops to JIT
        jit.loops.insert(function.get_idx(), loops);

        return Ok(target);
    }
}
