//! Analysis pass to identify natural loops.

use core::cmp::Ordering;
use core::fmt::Display;

use alloc::collections::BTreeSet;

use crate::instructions::basic_block::BasicBlockID;
use crate::jit::JITCompiler;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;
use crate::passes::pass::PassIdentifier;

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

/// Abstraction of natural loops for one particular function.
#[derive(Debug)]
pub struct Loops {
    retreating_edges: BTreeSet<Edge>,
    back_edges: BTreeSet<Edge>,
}

impl Loops {
    /// Create a empty Loops.
    pub fn new() -> Self {
        Self {
            retreating_edges: BTreeSet::new(),
            back_edges: BTreeSet::new(),
        }
    }
}

/// Pass to construct control flow graph of every function known to bitcode module.
#[derive(Debug)]
pub struct LoopsPass {}

impl LoopsPass {
    /// Create a new Loops pass.
    pub fn new() -> Self {
        Self {}
    }
}

impl Pass for LoopsPass {
    fn pass_identifiers(&self) -> &[PassIdentifier] {
        return &[PassIdentifier::LOOPS];
    }

    fn required_passes(&self) -> &[PassIdentifier] {
        &[
            PassIdentifier::Lowering,
            PassIdentifier::CFG,
            PassIdentifier::DFS,
            PassIdentifier::DOM,
        ]
    }

    fn requires_invalidation(&self) -> bool {
        false
    }

    fn run_pass(&mut self, jit: &mut JITCompiler) -> Result<(), PassError> {
        for func in &jit.lowered_functions {
            log::debug!("Running Loops pass on function '{}'", func.identifier);

            // Get CFG
            let cfg = jit.cfgs.get(&func.identifier).unwrap();

            // Get DFS numbering
            let dfs = jit.dfs.get(&func.identifier).unwrap();

            // Get DOM
            let dom = jit.doms.get(&func.identifier).unwrap();

            // Create an empty Loops
            let mut loops = Loops::new();

            // Step 1: Identify all retreating edges
            for (pred, succs) in cfg.successors.iter() {
                for succ in succs {
                    let dfs_pred = dfs.get_in_order_num(*pred);
                    let dfs_succ = dfs.get_in_order_num(*succ);

                    if dfs_succ <= dfs_pred {
                        let edge = Edge::new(*pred, *succ);
                        log::trace!("Found retreating edge: {}", edge);
                        loops.retreating_edges.insert(edge);
                    }
                }
            }

            // Step 1: Identify all back edges
            for edge in loops.retreating_edges.iter() {
                if dom.doms.get(&edge.from).unwrap().contains(&edge.to) {
                    log::trace!("Found back edge: {}", edge);
                    loops.back_edges.insert(edge.clone());
                }
            }

            assert!(
                loops.retreating_edges == loops.retreating_edges,
                "Function \"{}\" is not reducible!",
                func.identifier
            );

            // Add Loops to JIT
            jit.loops.insert(func.identifier.clone(), loops);
        }

        return Ok(());
    }
}
