//! Helper to generate `libbitcode.a` and `bitcode.rs`.

use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

use crate::BuilderError;

/// Helper to generate `libbitcode.a`.
pub struct Library<'a, P: AsRef<Path>> {
    bitcode_file: Option<&'a P>,
    output_dir: &'a P,
}

impl<'a, P: AsRef<Path>> Library<'a, P> {
    /// Create a new [`Library`].
    pub fn new(bitcode_file: Option<&'a P>, output_dir: &'a P) -> Self {
        Self {
            bitcode_file,
            output_dir,
        }
    }

    fn helper_create_asm(&self) -> Result<(PathBuf, File), BuilderError> {
        let path: PathBuf = Path::join(self.output_dir.as_ref(), "bitcode.S");

        log::debug!("Creating {:?}", path);

        let file = match OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(error) => {
                log::error!("Unable to create file {:?}: {}", path, error);
                return Err(BuilderError::IO(error));
            }
        };

        Ok((path, file))
    }

    /// Create `bitcode.S` containing bitcode.
    fn create_asm(&self) -> Result<PathBuf, BuilderError> {
        let (path, mut file) = self.helper_create_asm()?;

        if let Err(error) = write!(
            file,
            "\
.global RAW_BITCODE
.global RAW_BITCODE_SIZE

.section .rodata

.align 8
RAW_BITCODE:
.incbin {:?}
RAW_BITCODE_END:


.align 8
RAW_BITCODE_SIZE:
.quad RAW_BITCODE_END - RAW_BITCODE
",
            self.bitcode_file.unwrap().as_ref()
        ) {
            log::error!("Unable to write file {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        Ok(path)
    }

    /// Create empty `bitcode.S`.
    fn create_empty_asm(&self) -> Result<PathBuf, BuilderError> {
        let (path, mut file) = self.helper_create_asm()?;

        if let Err(error) = write!(
            file,
            "\
.global RAW_BITCODE
.global RAW_BITCODE_SIZE

.section .rodata

.align 8
RAW_BITCODE:
RAW_BITCODE_END:


.align 8
RAW_BITCODE_SIZE:
.quad RAW_BITCODE_END - RAW_BITCODE
"
        ) {
            log::error!("Unable to write file {:?}: {}", path, error);
            return Err(BuilderError::IO(error));
        }

        Ok(path)
    }

    /// Create `bitcode.o` from `bitcode.S`.
    fn create_object(&self, input: PathBuf) -> Result<PathBuf, BuilderError> {
        let output: PathBuf = Path::join(self.output_dir.as_ref(), "bitcode.o");

        log::debug!("Creating {:?}", output);

        const AS: &str = "as";
        let mut cmd = Command::new(AS);
        cmd.arg(&input).arg("-o").arg(&output);

        match cmd.status() {
            Ok(exit_code) => {
                if !exit_code.success() {
                    panic!(
                        "Unexpected exit code of assembler invocation: {}",
                        exit_code
                    );
                }
            }
            Err(error) => {
                log::error!("Unable to generate {:?}: {}", output, error);
                return Err(BuilderError::IO(error));
            }
        }

        Ok(output)
    }

    /// Create `libbitcode.a` from `bitcode.o`.
    fn create_library(&self, input: PathBuf) -> Result<PathBuf, BuilderError> {
        let output: PathBuf = Path::join(self.output_dir.as_ref(), "libbitcode.a");

        log::debug!("Creating {:?}", output);

        const AR: &str = "ar";
        let mut cmd = Command::new(AR);
        cmd.arg("rcs").arg(&output).arg(&input);

        match cmd.status() {
            Ok(exit_code) => {
                if !exit_code.success() {
                    panic!(
                        "Unexpected exit code of archiving utility invocation: {}",
                        exit_code
                    );
                }
            }
            Err(error) => {
                log::error!("Unable to generate {:?}: {}", output, error);
                return Err(BuilderError::IO(error));
            }
        }

        Ok(output)
    }

    /// Try to generate `libbitcode.a` and `bitcode.rs`.
    pub fn generate(&self) -> Result<PathBuf, BuilderError> {
        let path: PathBuf = Path::join(self.output_dir.as_ref(), "libbitcode.a");
        log::debug!("Creating {:?}", path);

        // Create bitcode.S
        let asm = match self.bitcode_file {
            Some(_) => self.create_asm()?,
            None => self.create_empty_asm()?,
        };

        // Create bitcode.o
        let obj = self.create_object(asm)?;

        // Create libbitcode.a
        let lib = self.create_library(obj)?;

        Ok(lib)
    }
}
