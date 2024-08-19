//! Checksum kind codes.

use core::fmt::Display;

use crate::error;

/// Checksum kind codes.
///
/// See [`DebugInfoMetadata.h`](https://github.com/llvm/llvm-project/blob/fac26edae504555e383032fafd7921cb9d9a2022/llvm/include/llvm/IR/DebugInfoMetadata.h#L536)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChecksumKind {
    /// MD4 Sum.
    MD5 = 1,
    /// SHA1 Sum.
    SHA1 = 2,
    /// SHA256 Sum.
    SHA256 = 3,
}

impl Display for ChecksumKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ChecksumKind::MD5 => write!(f, "CSK_MD5"),
            ChecksumKind::SHA1 => write!(f, "CSK_SHA1"),
            ChecksumKind::SHA256 => write!(f, "CSK_SHA256"),
        }
    }
}

impl TryFrom<usize> for ChecksumKind {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::MD5 as usize {
            return Ok(Self::MD5);
        } else if value == Self::SHA1 as usize {
            return Ok(Self::SHA1);
        } else if value == Self::SHA256 as usize {
            return Ok(Self::SHA256);
        } else {
            let error = error::ParserError::InvalidChecksumKindCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
