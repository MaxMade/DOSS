//! Debugging Information.

pub mod location;

use core::fmt::Display;

use alloc::collections::btree_map::BTreeMap;
use alloc::rc::Rc;
use alloc::string::String;
use llvm_ir_parser::bitcode::metadata::MetadataRef;

/// File number used by DWARF debugging format.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct FileNo(usize);

impl Display for FileNo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// State of the Debugging Information.
#[derive(Debug)]
pub struct State {
    name_to_file_no: BTreeMap<Rc<String>, FileNo>,
    file_no_to_name: BTreeMap<FileNo, Rc<String>>,
}

impl State {
    /// Register a [`Metadata::File`](llvm_ir_parser::bitcode::metadata::Metadata::File) and get
    /// the associated [`FileNo`].
    pub fn register_file(&mut self, di_file: MetadataRef) -> FileNo {
        let name = match &*di_file.as_ref() {
            llvm_ir_parser::bitcode::metadata::Metadata::File {
                file, directory, ..
            } => {
                alloc::format!("{}/{}", file, directory)
            }
            _ => panic!("Expected DIFile entry, got: {}", di_file),
        };

        // Use already cached entry (if possible)
        if let Some(file_no) = self.name_to_file_no.get(&name) {
            return *file_no;
        }

        let name = Rc::new(name);
        let file_no = FileNo(self.name_to_file_no.len());

        self.name_to_file_no.insert(name.clone(), file_no);
        self.file_no_to_name.insert(file_no, name);

        file_no
    }
}
