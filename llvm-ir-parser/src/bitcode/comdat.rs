//! Comdat Entry

use core::fmt::Display;

use alloc::string::String;

use crate::bitcode::reference;
use crate::parser::codes::comdat_selection_kind_code;

/// Comdat Entry
///
/// Comdat IR provides access to object file COMDAT/section group functionality which represents interrelated sections.
///
/// See [Comdats](https://llvm.org/docs/LangRef.html#comdats).
#[derive(Debug, PartialEq, Eq)]
pub struct Comdat {
    /// Name of comdat.
    pub name: String,
    /// Selection kind.
    pub kind: comdat_selection_kind_code::ComdatSelectionKindCode,
}

impl Comdat {
    /// Set name of `Comdat`.
    ///
    /// * `name`: Target name
    pub(crate) fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

impl Display for Comdat {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "${} = comdat {}", self.name, self.kind)
    }
}

/// Type alias for shared (mutable) comdat references.
pub type ComdatRef = reference::Reference<Comdat>;
