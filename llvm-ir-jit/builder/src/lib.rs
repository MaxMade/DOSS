//! Helpers for *Build System*.

#![warn(missing_docs)]

use std::{
    error::Error,
    fmt::Display,
    path::{Path, PathBuf},
};

use llvm_ir_parser::{
    bitcode::bitcode::Bitcode,
    error::ParserError,
    parser::{bit_reader::BitReader, bitcode_reader::BitcodeReader},
};

use crate::{bitcode::Library, env::Env, flat_call_graph::FlatCallGraph};

pub mod bitcode;
pub mod env;
pub mod flat_call_graph;

/// [`Builder`]-related [`Error`s](Error).
#[derive(Debug)]
pub enum BuilderError {
    /// [`IO`](std::io)-related [`Error`s](Error).
    IO(std::io::Error),
    /// [`Parser`](BitcodeReader)-related [`Error`s](Error).
    Parser(ParserError),
}

impl Display for BuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuilderError::IO(error) => write!(f, "{}", error),
            BuilderError::Parser(error) => write!(f, "{}", error),
        }
    }
}

impl Error for BuilderError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}

/// Helper for build system.
#[derive(Debug)]
pub struct Builder<'a, P: AsRef<Path>> {
    bitcode: Option<Bitcode>,
    bitcode_file: Option<&'a P>,
    output_dir: &'a P,
    project_root_dir: &'a P,
}

impl<'a, P: AsRef<Path>> Builder<'a, P> {
    /// Create a new [`Builder`].
    pub fn new(
        bitcode_file: Option<&'a P>,
        output_dir: &'a P,
        project_root_dir: &'a P,
    ) -> Result<Self, BuilderError> {
        let bitcode = match bitcode_file {
            Some(bitcode_file) => {
                log::info!(
                    "Prepare build system for {:?} (Output directory: {:?}, Root directory: {:?})",
                    bitcode_file.as_ref(),
                    output_dir.as_ref(),
                    project_root_dir.as_ref()
                );

                // Read bitcode file
                let bitcode = match std::fs::read(bitcode_file.as_ref()) {
                    Ok(bitcode) => bitcode,
                    Err(error) => {
                        log::error!("Unable to read {:?}: {}", bitcode_file.as_ref(), error);
                        return Err(BuilderError::IO(error));
                    }
                };

                // Create Bit Reader
                let bitreader = BitReader::new(&bitcode[..]);

                // Create Bitcode Reader
                let mut bitcode_reader = BitcodeReader::new(bitreader, true);
                match bitcode_reader.parse() {
                    Ok(bitcode) => Some(bitcode),
                    Err(error) => {
                        log::error!("Unable to parse {:?}: {}", bitcode_file.as_ref(), error);
                        return Err(BuilderError::Parser(error));
                    }
                }
            }
            None => {
                log::info!(
                    "Prepare unitialized build system for (Output directory: {:?}, Root directory: {:?})",
                    output_dir.as_ref(),
                    project_root_dir.as_ref()
                );

                None
            }
        };

        Ok(Self {
            bitcode,
            output_dir,
            project_root_dir,
            bitcode_file: bitcode_file,
        })
    }

    /// Generate required files for build system and return static library.
    pub fn generate(&self) -> Result<PathBuf, BuilderError> {
        // Generate bitcode library
        let library = Library::new(self.bitcode_file, &self.output_dir);
        let output = library.generate()?;

        // Generate env bindings
        let mut env = Env::new(self.bitcode.as_ref(), self.project_root_dir);
        env.generate()?;

        // Generate flat call graph
        let mut flat_call_graph = match &self.bitcode {
            Some(bitcode) => FlatCallGraph::new(bitcode),
            None => FlatCallGraph::empty(),
        };

        if let Err(error) = flat_call_graph.to_file(Path::join(
            self.project_root_dir.as_ref(),
            "src/env/flat_call_graph.rs",
        )) {
            return Err(BuilderError::IO(error));
        }

        Ok(output)
    }
}
