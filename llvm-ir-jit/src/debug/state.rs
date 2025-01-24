//! Debugging State.

use core::fmt::Display;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::collections::btree_map::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::sync::Arc;

use crate::debug::location::Location;

/// File number used by DWARF debugging format.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct FileNo(usize);

impl FileNo {
    /// Invalid [`FileNo`].
    pub const INVALID: Self = Self(usize::MAX);

    /// Get raw underlying value.
    pub fn raw(&self) -> usize {
        self.0
    }
}

impl Display for FileNo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Shared [`Seed`] between each [`State`] instance.
#[derive(Debug, Clone)]
pub struct Seed(Arc<AtomicUsize>);

impl Seed {
    /// Create a new [`Seed`].
    pub fn new() -> Seed {
        Self(Arc::new(AtomicUsize::new(0)))
    }

    /// Create a new [`FileNo`] based on given [`Seed`].
    pub fn create(&self) -> FileNo {
        FileNo(self.0.fetch_add(1, AtomicOrdering::Relaxed))
    }
}

/// State of the Debugging Information.
#[derive(Debug, Clone)]
pub struct State {
    seed: Seed,
    name_to_file_no: BTreeMap<Rc<String>, FileNo>,
    file_no_to_name: BTreeMap<FileNo, Rc<String>>,
}

impl State {
    /// Create new empty [`State`]
    pub const fn new(seed: Seed) -> Self {
        Self {
            seed,
            name_to_file_no: BTreeMap::new(),
            file_no_to_name: BTreeMap::new(),
        }
    }

    /// Create a [`Location`] based on `file_name`, `line` and `column`.
    ///
    /// # Parameters
    /// - `file_name`: Relative file path
    /// - `line`: Zero-indexed line number
    /// - `column`: Zero-indexed column number (pass `0` if unknown)
    pub fn create_location(&mut self, file_name: String, line: usize, col: usize) -> Location {
        // Use already cached entry (if possible)
        if let Some(file_no) = self.name_to_file_no.get(&file_name) {
            let file_no = *file_no;
            return Location {
                file_no,
                line,
                col: Some(col),
            };
        }

        // Otherwise: Create a new entry
        let name = Rc::new(file_name);
        let file_no = self.seed.create();

        self.name_to_file_no.insert(name.clone(), file_no);
        self.file_no_to_name.insert(file_no, name);

        return Location {
            file_no,
            line,
            col: Some(col),
        };
    }

    /// Move content of `self` to `target`.
    pub fn move_to(&mut self, target: &mut Self) {
        for (name, file_no) in self.name_to_file_no.iter() {
            let previous = target.name_to_file_no.insert(name.clone(), file_no.clone());
            if let Some(previous) = previous {
                assert!(previous == *file_no);
            }
        }

        for (file_no, name) in self.file_no_to_name.iter() {
            let previous = target.file_no_to_name.insert(file_no.clone(), name.clone());
            if let Some(previous) = previous {
                assert!(previous == *name);
            }
        }
    }

    /// Get an [`Iterator`] over all file names and associated [`FileNo`]s.
    pub fn files(
        &self,
    ) -> alloc::collections::btree_map::Iter<'_, Rc<alloc::string::String>, FileNo> {
        self.name_to_file_no.iter()
    }
}
