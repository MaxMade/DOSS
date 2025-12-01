//! Create complete (but flat) call graph.

use std::{
    borrow::Borrow,
    collections::{BTreeMap, BTreeSet},
    fmt::Display,
    fs::OpenOptions,
    io::Write,
    path::Path,
};

use llvm_ir_parser::bitcode::{
    bitcode::Bitcode, constant::Constant, function::FunctionRef,
    instructions::instruction::Instruction, operand::Operand, r#type::TypeRef,
};

/// Abstraction of a function.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
struct Function(String);

impl Display for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<String> for Function {
    fn as_ref(&self) -> &String {
        &self.0
    }
}

impl Borrow<str> for Function {
    fn borrow(&self) -> &str {
        self.0.as_str()
    }
}

impl From<FunctionRef> for Function {
    fn from(value: FunctionRef) -> Self {
        Self(value.identifier.clone())
    }
}

impl From<String> for Function {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for Function {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

/// Abstraction of a Type
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
struct Type(String);

impl Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<TypeRef> for Type {
    fn from(value: TypeRef) -> Self {
        Self(value.to_string())
    }
}

/// Flat Call Graph.
#[derive(Debug)]
pub struct FlatCallGraph {
    functions: Vec<Function>,

    memory: Option<BTreeSet<Function>>,
    non_preemptable: Option<BTreeSet<Function>>,

    direct_called_fns: BTreeMap<Function, BTreeSet<Function>>,
    indirect_called_fns: BTreeMap<Function, BTreeSet<Type>>,
    indirect_reachable_fns: BTreeSet<Function>,
    non_preemptable_fns: BTreeSet<Function>,

    calls: BTreeMap<Function, BTreeSet<Function>>,
    direct_calls: BTreeMap<Function, BTreeSet<Function>>,

    types: BTreeMap<Type, BTreeSet<Function>>,
    direct_non_preemptable: Option<BTreeSet<Function>>,
    direct_memory: Option<BTreeSet<Function>>,
}

impl FlatCallGraph {
    /// Create a new [`CallGraph`]
    pub fn new(bitcode: &Bitcode) -> Self {
        let mut call_graph = Self::empty();

        // Save list of all functions
        call_graph.functions = bitcode
            .declared_functions
            .iter()
            .map(|function| Function::from(function.clone()))
            .collect();

        // Analzye function types
        log::debug!("Analyze function types");
        call_graph.analyze_types(bitcode);

        // Analzye calls
        log::debug!("Analyze call instructions");
        call_graph.analyze_calls(bitcode);

        // Analzye calls
        log::debug!("Analyze indirect-reachable functions");
        call_graph.analyze_indirect_reachable(bitcode);

        // Analzye non-preemptable functions
        log::debug!("Analyze non-preemptable functions");
        call_graph.analyze_non_preemptable(bitcode);

        call_graph
    }

    /// Create an empty [`CallGraph`].
    pub const fn empty() -> Self {
        Self {
            functions: Vec::new(),
            memory: None,
            non_preemptable: None,
            direct_non_preemptable: None,
            direct_memory: None,

            direct_called_fns: BTreeMap::new(),
            indirect_called_fns: BTreeMap::new(),
            indirect_reachable_fns: BTreeSet::new(),
            non_preemptable_fns: BTreeSet::new(),
            calls: BTreeMap::new(),
            direct_calls: BTreeMap::new(),
            types: BTreeMap::new(),
        }
    }

    fn analyze_types(&mut self, bitcode: &Bitcode) {
        for llvm_function in bitcode.functions.iter() {
            let ty = Type::from(llvm_function.fn_ty.clone());
            let function = Function::from(llvm_function.clone());

            log::trace!("Found {}: {}", function, ty);

            match self.types.get_mut(&ty) {
                Some(functions) => {
                    functions.insert(function);
                }
                None => {
                    let mut functions = BTreeSet::new();
                    functions.insert(function);
                    self.types.insert(ty, functions);
                }
            };
        }
    }

    fn analyze_calls(&mut self, bitcode: &Bitcode) {
        for llvm_function in bitcode.functions.iter() {
            let function = Function::from(llvm_function.clone());
            let mut direct_calls = BTreeSet::new();
            let mut indirect_calls = BTreeSet::new();

            for llvm_instruction in llvm_function.instructions.iter() {
                let call = match llvm_instruction.as_ref() {
                    Instruction::Call(call) => call,
                    _ => {
                        // Nothing to do here
                        continue;
                    }
                };

                match &call.func {
                    Operand::Function(llvm_operand) => {
                        let operand = Function::from(llvm_operand.upgrade().unwrap());
                        log::trace!("Found direct call: {} -> {}", function, operand);
                        direct_calls.insert(operand);
                    }
                    Operand::Constant(_)
                    | Operand::GlobalVariable(_)
                    | Operand::LocalVariable(_) => {
                        let operand = Type::from(call.ty.clone());
                        log::trace!("Found indirect call: {} -> {}", function, operand);
                        indirect_calls.insert(operand);
                    }
                    Operand::Metadata(_) => {
                        // Nothing to do here
                        continue;
                    }
                };
            }

            self.direct_called_fns
                .insert(function.clone(), direct_calls);
            self.indirect_called_fns
                .insert(function.clone(), indirect_calls);
        }
    }

    fn analyze_indirect_reachable(&mut self, bitcode: &Bitcode) {
        let mut try_insert_operand = |operand: &Operand| {
            if let Operand::Function(weak_reference) = operand {
                let function = weak_reference.upgrade().unwrap();
                let function = Function::from(function);
                if !self.indirect_reachable_fns.contains(&function) {
                    log::trace!("Found indirect reachable function: {}", function);
                    self.indirect_reachable_fns.insert(function);
                }
            }
        };

        let mut working_list = Vec::new();
        for global_var in bitcode.global_variables.iter() {
            let initializer = match &global_var.initializer {
                Some(initializer) => initializer,
                None => continue,
            };
            working_list.push(initializer);
        }

        while let Some(operand) = working_list.pop() {
            try_insert_operand(operand);

            let constant = match operand {
                Operand::Constant(constant) => constant,
                _ => continue,
            };

            match constant.as_ref() {
                Constant::Aggregate { values, .. } => {
                    for value in values.iter() {
                        working_list.push(value);
                    }
                }
                Constant::CeCast { operand, .. } => {
                    working_list.push(operand);
                }
                _ => continue,
            }
        }

        for function in bitcode.functions.iter() {
            for instruction in function.instructions.iter() {
                match instruction.as_ref() {
                    Instruction::Store(store) => {
                        try_insert_operand(&store.src_operand);
                    }
                    Instruction::Ret(ret) => {
                        if let Some(operand) = &ret.operand {
                            try_insert_operand(operand);
                        }
                    }
                    Instruction::Call(call) => {
                        for operand in call.parameters.iter() {
                            try_insert_operand(operand);
                        }
                    }
                    Instruction::CastOp(cast_op) => {
                        try_insert_operand(&cast_op.src_operand);
                    }
                    Instruction::Phi(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::Select(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::AtomicStore(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::Gep(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::ICmp(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::Br(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::Alloca(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::Load(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::BinOp(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::Switch(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::Unreachable(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::ExtractValue(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::CompareExchange(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::AtomicRMW(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::AtomicFence(_) => {
                        // Nothing to do here!
                        continue;
                    }
                    Instruction::AtomicLoad(_) => {
                        // Nothing to do here!
                        continue;
                    }
                }
            }
        }
    }

    fn analyze_non_preemptable(&mut self, bitcode: &Bitcode) {
        for function in bitcode.functions.iter() {
            let section = match &function.section {
                Some(section) => section,
                _ => continue,
            };

            if section.as_ref().name != ".preemption.text" {
                continue;
            }

            self.non_preemptable_fns
                .insert(Function::from(function.clone()));
        }
    }

    /// Execute `callback` on each `callee` for given `identifier`.
    fn for_each_callee<T: AsRef<str>, CB: FnMut(&Function)>(
        &mut self,
        identifier: &T,
        callback: CB,
    ) {
        let mut callback = callback;

        // Try to use cached results
        if let Some(callees) = self.calls.get(identifier.as_ref()) {
            for callee in callees.iter() {
                callback(callee);
            }
            return;
        }

        // Early out: no function available
        if self.functions.is_empty() {
            return;
        }

        let caller = Function::from(identifier.as_ref().to_string());
        let mut callees = BTreeSet::new();

        let mut working_stack = Vec::new();

        // Add direct callees to working stack
        if let Some(callees) = self.direct_called_fns.get(&caller) {
            for function in callees.iter() {
                log::trace!("Adding {} due to direct call from {}", function, caller);
                working_stack.push(function);
            }
        }

        // Add indirect callees to working stack
        if let Some(tys) = self.indirect_called_fns.get(&caller) {
            for ty in tys.iter() {
                if let Some(functions) = self.types.get(ty) {
                    for function in functions {
                        if self.indirect_reachable_fns.contains(function) {
                            log::trace!(
                                "Adding {} due to indirect call from {} ({})",
                                function,
                                caller,
                                ty
                            );
                            working_stack.push(function);
                        }
                    }
                }
            }
        }

        // Prepare set of visisted callees
        let mut visited_set = BTreeSet::new();

        while let Some(callee) = working_stack.pop() {
            // Early out: callee was already processed
            if !visited_set.insert(callee) {
                continue;
            }

            // Add callee to set of callees
            if !callees.contains(callee) {
                log::trace!("Found call relationship: {} -> {}", caller, callee);
                callees.insert(callee.clone());
            }

            // Add direct callees of callee to working stack
            if let Some(caller_callees) = self.direct_called_fns.get(callee) {
                for callee_callee in caller_callees.iter() {
                    if !visited_set.contains(callee_callee) {
                        log::trace!(
                            "Adding {} due to direct call from {}",
                            callee_callee,
                            callee
                        );
                        working_stack.push(callee_callee);
                    }
                }
            }

            // Add indirect callees of callee to working stack
            if let Some(caller_callee_tys) = self.indirect_called_fns.get(callee) {
                for callee_callee_ty in caller_callee_tys.iter() {
                    if let Some(callee_callees) = self.types.get(callee_callee_ty) {
                        for callee_callee in callee_callees.iter() {
                            if self.indirect_reachable_fns.contains(callee_callee) {
                                if !visited_set.contains(callee_callee) {
                                    log::trace!(
                                        "Adding {} due to indirect call from {} ({})",
                                        callee_callee,
                                        callee,
                                        callee_callee_ty
                                    );
                                    working_stack.push(callee_callee);
                                }
                            }
                        }
                    }
                }
            }
        }

        for callee in callees.iter() {
            callback(callee);
        }

        self.calls.insert(caller, callees);
    }

    /// Execute `callback` on each direct `callee` for given `identifier`.
    fn for_each_direct_callee<T: AsRef<str>, CB: FnMut(&Function)>(
        &mut self,
        identifier: &T,
        callback: CB,
    ) {
        let mut callback = callback;

        // Try to use cached results
        if let Some(callees) = self.direct_calls.get(identifier.as_ref()) {
            for callee in callees.iter() {
                callback(callee);
            }
            return;
        }

        // Early out: no function available
        if self.functions.is_empty() {
            return;
        }

        let caller = Function::from(identifier.as_ref().to_string());
        let mut callees = BTreeSet::new();

        let mut working_stack = Vec::new();

        // Add direct callees to working stack
        if let Some(callees) = self.direct_called_fns.get(&caller) {
            for function in callees.iter() {
                log::trace!("Adding {} due to direct call from {}", function, caller);
                working_stack.push(function);
            }
        }

        // Prepare set of visisted callees
        let mut visited_set = BTreeSet::new();

        while let Some(callee) = working_stack.pop() {
            // Early out: callee was already processed
            if !visited_set.insert(callee) {
                continue;
            }

            // Add callee to set of callees
            if !callees.contains(callee) {
                log::trace!("Found direct call: {} -> {}", caller, callee);
                callees.insert(callee.clone());
            }

            // Add direct callees of callee to working stack
            if let Some(caller_callees) = self.direct_called_fns.get(callee) {
                for callee_callee in caller_callees.iter() {
                    if !visited_set.contains(callee_callee) {
                        log::trace!(
                            "Adding {} due to direct call from {}",
                            callee_callee,
                            callee
                        );
                        working_stack.push(callee_callee);
                    }
                }
            }
        }

        for callee in callees.iter() {
            callback(callee);
        }

        self.direct_calls.insert(caller, callees);
    }

    /// Execute `callback` on each function reachable from `doss_malloc` and `doss_free`.
    fn for_each_memory<CB: FnMut(&Function)>(&mut self, callback: CB) {
        let mut callback = callback;

        if let Some(memory) = &self.memory {
            for function in memory.iter() {
                callback(function);
            }
            return;
        }

        // Early out: no function available
        if self.functions.is_empty() {
            return;
        }

        let mut results = BTreeSet::new();

        results.insert(Function::from("doss_malloc"));
        self.for_each_callee(&"doss_malloc", |function| {
            results.insert(function.clone());
        });

        results.insert(Function::from("doss_free"));
        self.for_each_callee(&"doss_free", |function| {
            results.insert(function.clone());
        });

        for function in results.iter() {
            callback(function);
        }

        self.memory = Some(results);
    }

    /// Execute `callback` on each non-preemptable function.
    fn for_each_non_preemptable<CB: FnMut(&Function)>(&mut self, callback: CB) {
        let mut callback = callback;

        if let Some(non_preemptable) = &self.non_preemptable {
            for function in non_preemptable.iter() {
                callback(function);
            }
            return;
        }

        let mut results = BTreeSet::new();

        let non_preemptable_fns: Vec<_> = self.non_preemptable_fns.iter().cloned().collect();

        for function in non_preemptable_fns {
            results.insert(function.clone());
            self.for_each_callee(&function.as_ref(), |function| {
                results.insert(function.clone());
            });
        }

        for function in results.iter() {
            callback(function);
        }

        self.non_preemptable = Some(results);
    }

    /// Execute `callback` on each function directly reachable from `doss_malloc` and `doss_free`.
    fn for_each_direct_memory<CB: FnMut(&Function)>(&mut self, callback: CB) {
        let mut callback = callback;

        if let Some(memory) = &self.direct_memory {
            for function in memory.iter() {
                callback(function);
            }
            return;
        }

        // Early out: no function available
        if self.functions.is_empty() {
            return;
        }

        let mut results = BTreeSet::new();

        results.insert(Function::from("doss_malloc"));
        self.for_each_direct_callee(&"doss_malloc", |function| {
            results.insert(function.clone());
        });

        results.insert(Function::from("doss_free"));
        self.for_each_direct_callee(&"doss_free", |function| {
            results.insert(function.clone());
        });

        for function in results.iter() {
            callback(function);
        }

        self.direct_memory = Some(results);
    }

    /// Execute `callback` on each non-preemptable function.
    fn for_each_direct_non_preemptable<CB: FnMut(&Function)>(&mut self, callback: CB) {
        let mut callback = callback;

        if let Some(non_preemptable) = &self.direct_non_preemptable {
            for function in non_preemptable.iter() {
                callback(function);
            }
            return;
        }

        // Early out: no function available
        if self.functions.is_empty() {
            return;
        }

        let mut results = BTreeSet::new();

        let non_preemptable_fns: Vec<_> = self.non_preemptable_fns.iter().cloned().collect();

        for function in non_preemptable_fns {
            results.insert(function.clone());
            self.for_each_direct_callee(&function.as_ref(), |function| {
                results.insert(function.clone());
            });
        }

        for function in results.iter() {
            callback(function);
        }

        self.direct_non_preemptable = Some(results);
    }

    /// Perform analysis (if necessary) and write to results to file
    pub fn to_file<P: AsRef<Path>>(&mut self, path: P) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path.as_ref())?;

        // Perform analysis if necessary
        self.for_each_memory(|_| {});
        self.for_each_direct_memory(|_| {});
        self.for_each_non_preemptable(|_| {});
        self.for_each_direct_non_preemptable(|_| {});

        let mut setup = BTreeSet::new();
        self.for_each_callee(&"setup", |function| {
            setup.insert(function.clone());
        });
        let mut direct_setup = BTreeSet::new();
        self.for_each_direct_callee(&"setup", |function| {
            direct_setup.insert(function.clone());
        });

        // Sort functions
        let mut functions: Vec<_> = self
            .functions
            .iter()
            .map(|function| function.to_string())
            .collect();
        functions.sort();

        // Process results
        let mut memory = match &self.memory {
            Some(memory) => memory
                .iter()
                .map(|function| functions.binary_search(&function.0).unwrap())
                .collect(),
            None => Vec::new(),
        };
        memory.sort();
        let mut direct_memory = match &self.direct_memory {
            Some(direct_memory) => direct_memory
                .iter()
                .map(|function| functions.binary_search(&function.0).unwrap())
                .collect(),
            None => Vec::new(),
        };
        direct_memory.sort();
        let mut non_preemptable = match &self.non_preemptable {
            Some(non_preemptable) => non_preemptable
                .iter()
                .map(|function| functions.binary_search(&function.0).unwrap())
                .collect(),
            None => Vec::new(),
        };
        non_preemptable.sort();
        let mut direct_non_preemptable = match &self.direct_non_preemptable {
            Some(direct_non_preemptable) => direct_non_preemptable
                .iter()
                .map(|function| functions.binary_search(&function.0).unwrap())
                .collect(),
            None => Vec::new(),
        };
        direct_non_preemptable.sort();
        let mut setup: Vec<_> = setup
            .iter()
            .map(|function| functions.binary_search(&function.0).unwrap())
            .collect();
        setup.sort();

        let mut direct_setup: Vec<_> = direct_setup
            .iter()
            .map(|function| functions.binary_search(&function.0).unwrap())
            .collect();
        direct_setup.sort();

        let mut indirect_callers: Vec<_> = self.indirect_called_fns.iter().filter(|(_, types)| !types.is_empty()).map(|(function, _)| functions.binary_search(&function.0).unwrap()).collect();
        indirect_callers.sort();

        // Write definition of call-graph structure
        writeln!(
            file,
            "\
//! The complete (but flat) call graph.
//!
//! Caution: This is file is autogenerated during the build process

type FunctionID = u16;

/// The complete (but flat) call graph.
#[derive(Debug)]
pub struct FlatCallGraph {{
    // List of reachable functions in the memory subsystem (sorted by their ID)
    memory: [FunctionID; {}],
    // List of reachable non-preemptable functions (sorted by their ID)
    non_preemptable: [FunctionID; {}],
    // List of reachable functions used during setup (sorted by their ID)
    setup: [FunctionID; {}],

    // List of directly reachable functions in the memory subsystem (sorted by their ID)
    direct_memory: [FunctionID; {}],
    // List of directly reachable non-preemptable functions (sorted by their ID)
    direct_non_preemptable: [FunctionID; {}],
    // List of directly reachable functions used during setup (sorted by their ID)
    direct_setup: [FunctionID; {}],

    // List of functions indirectly calling another function (sorted by their ID)
    indirect_callers: [FunctionID; {}],

    // List of all functions (sorted by their identifier)
    functions: [&'static str; {}],
}}",
            memory.len(),
            non_preemptable.len(),
            setup.len(),
            direct_memory.len(),
            direct_non_preemptable.len(),
            direct_setup.len(),
            indirect_callers.len(),
            self.functions.len(),
        )?;

        // Write initialized call graph
        writeln!(
            file,
            "\
/// Flat call graph
pub const FLATCALLGRAPH: FlatCallGraph = FlatCallGraph {{
    memory: {:?},
    non_preemptable: {:?},
    setup: {:?},
    direct_memory: {:?},
    direct_non_preemptable: {:?},
    direct_setup: {:?},
    indirect_callers: {:?},
    functions: {:?},
}};",
            memory,
            non_preemptable,
            setup,
            direct_memory,
            direct_non_preemptable,
            direct_setup,
            indirect_callers,
            functions
        )?;

        // Write methods of call graph
        writeln!(
            file,
            "\
impl FlatCallGraph {{
    /// Execute `callback` for each function identifier reachable in the memory subsystem.
    pub fn for_each_memory<CB: FnMut(&'static str)>(&self, callback: CB) {{
        let mut callback = callback;
        for function_id in self.memory.iter() {{
            let function = self.functions[*function_id as usize];
            callback(function);
        }}
    }}

    /// Execute `callback` for each function identifier directly reachable in the memory subsystem.
    pub fn for_each_directly_memory<CB: FnMut(&'static str)>(&self, callback: CB) {{
        let mut callback = callback;
        for function_id in self.direct_memory.iter() {{
            let function = self.functions[*function_id as usize];
            callback(function);
        }}
    }}

    /// Check if function is reachble in the memory subsystem
    pub fn is_memory(&self, identifier: &str) -> bool {{
        let id = match self.functions.binary_search(&identifier) {{
            Ok(id) => id as u16,
            Err(_) => return false,
        }};

        self.memory.binary_search(&id).is_ok()
    }}

    /// Check if function is reachble in the memory subsystem
    pub fn is_directly_memory(&self, identifier: &str) -> bool {{
        let id = match self.functions.binary_search(&identifier) {{
            Ok(id) => id as u16,
            Err(_) => return false,
        }};

        self.direct_memory.binary_search(&id).is_ok()
    }}

    /// Execute `callback` for each function identifier reachable from a non-preemptable function.
    pub fn for_each_non_preemptable<CB: FnMut(&'static str)>(&self, callback: CB) {{
        let mut callback = callback;
        for function_id in self.non_preemptable.iter() {{
            let function = self.functions[*function_id as usize];
            callback(function);
        }}
    }}

    /// Execute `callback` for each function identifier directly reachable non-preemptable function.
    pub fn for_each_directly_non_preemptable<CB: FnMut(&'static str)>(&self, callback: CB) {{
        let mut callback = callback;
        for function_id in self.direct_non_preemptable.iter() {{
            let function = self.functions[*function_id as usize];
            callback(function);
        }}
    }}

    /// Check if function is reachable from  a non-preemptable function.
    pub fn is_non_preemptable(&self, identifier: &str) -> bool {{
        let id = match self.functions.binary_search(&identifier) {{
            Ok(id) => id as u16,
            Err(_) => return false,
        }};

        self.non_preemptable.binary_search(&id).is_ok()
    }}

    /// Check if function is directly reachable from  a non-preemptable function.
    pub fn is_direclty_non_preemptable(&self, identifier: &str) -> bool {{
        let id = match self.functions.binary_search(&identifier) {{
            Ok(id) => id as u16,
            Err(_) => return false,
        }};

        self.direct_non_preemptable.binary_search(&id).is_ok()
    }}

    /// Execute `callback` for each function identifier reachable from the `setup` function.
    pub fn for_each_setup<CB: FnMut(&'static str)>(&self, callback: CB) {{
        let mut callback = callback;
        for function_id in self.setup.iter() {{
            let function = self.functions[*function_id as usize];
            callback(function);
        }}
    }}

    /// Execute `callback` for each function identifier directly reachable from the `setup` function.
    pub fn for_each_directly_setup<CB: FnMut(&'static str)>(&self, callback: CB) {{
        let mut callback = callback;
        for function_id in self.direct_setup.iter() {{
            let function = self.functions[*function_id as usize];
            callback(function);
        }}
    }}

    /// Execute `callback` for each function identifier calling another function indirectly.
    pub fn for_each_indirect_caller<CB: FnMut(&'static str)>(&self, callback: CB) {{
        let mut callback = callback;
        for function_id in self.indirect_callers.iter() {{
            let function = self.functions[*function_id as usize];
            callback(function);
        }}
    }}
}}"
        )?;

        Ok(())
    }
}
