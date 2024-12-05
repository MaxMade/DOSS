//! Unique instruction positions.

use core::fmt::Display;

use crate::lowered::basic_block::BasicBlockID;
use crate::lowered::function::FunctionIndex;
use crate::lowered::instruction::InstructionIndex;

/// Unique instruction positions.
#[derive(Debug, Clone, Copy, Hash)]
pub struct Position {
    function: FunctionIndex,
    basic_block: BasicBlockID,
    instruction: InstructionIndex,
}

impl Eq for Position {}

impl PartialEq for Position {
    fn eq(&self, other: &Self) -> bool {
        if self.function.eq(&other.function) {
            if self.basic_block.eq(&other.basic_block) {
                if self.instruction.eq(&other.instruction) {
                    return true;
                }
            }
        }
        return false;
    }
}

impl Ord for Position {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        match self.function.cmp(&other.function) {
            core::cmp::Ordering::Less => return core::cmp::Ordering::Less,
            core::cmp::Ordering::Greater => return core::cmp::Ordering::Greater,
            core::cmp::Ordering::Equal => { /* Let's compare basic block ID */ }
        }

        match self.basic_block.cmp(&other.basic_block) {
            core::cmp::Ordering::Less => return core::cmp::Ordering::Less,
            core::cmp::Ordering::Greater => return core::cmp::Ordering::Greater,
            core::cmp::Ordering::Equal => { /* Let's compare instruction index */ }
        }

        self.instruction.cmp(&other.instruction)
    }
}

impl PartialOrd for Position {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        match self.function.partial_cmp(&other.function) {
            Some(core::cmp::Ordering::Less) => return Some(core::cmp::Ordering::Less),
            Some(core::cmp::Ordering::Greater) => return Some(core::cmp::Ordering::Greater),
            Some(core::cmp::Ordering::Equal) => { /* Let's compare basic block ID */ }
            None => return None,
        }

        match self.basic_block.partial_cmp(&other.basic_block) {
            Some(core::cmp::Ordering::Less) => return Some(core::cmp::Ordering::Less),
            Some(core::cmp::Ordering::Greater) => return Some(core::cmp::Ordering::Greater),
            Some(core::cmp::Ordering::Equal) => { /* Let's compare instruction index */ }
            None => return None,
        }

        self.instruction.partial_cmp(&other.instruction)
    }
}

impl Display for Position {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}:{}:{}",
            self.function, self.basic_block, self.instruction
        )
    }
}

impl core::ops::Add<usize> for Position {
    type Output = Self;

    fn add(self, rhs: usize) -> Self::Output {
        let mut ret = self;
        ret.instruction += rhs;
        ret
    }
}

impl core::ops::Add<isize> for Position {
    type Output = Self;

    fn add(self, rhs: isize) -> Self::Output {
        let mut ret = self;
        ret.instruction += rhs;
        ret
    }
}

impl core::ops::AddAssign<usize> for Position {
    fn add_assign(&mut self, rhs: usize) {
        self.instruction += rhs;
    }
}

impl core::ops::AddAssign<isize> for Position {
    fn add_assign(&mut self, rhs: isize) {
        self.instruction += rhs;
    }
}

impl core::ops::Sub<usize> for Position {
    type Output = Self;

    fn sub(self, rhs: usize) -> Self::Output {
        let mut ret = self;
        ret.instruction -= isize::try_from(rhs).unwrap();
        ret
    }
}

impl core::ops::Sub<isize> for Position {
    type Output = Self;

    fn sub(self, rhs: isize) -> Self::Output {
        let mut ret = self;
        ret.instruction -= isize::try_from(rhs).unwrap();
        ret
    }
}

impl core::ops::Add<u32> for Position {
    type Output = Self;

    fn add(self, rhs: u32) -> Self::Output {
        let mut ret = self;
        ret.instruction += usize::try_from(rhs).unwrap();
        ret
    }
}

impl core::ops::Add<i32> for Position {
    type Output = Self;

    fn add(self, rhs: i32) -> Self::Output {
        let mut ret = self;
        ret.instruction += isize::try_from(rhs).unwrap();
        ret
    }
}

impl core::ops::AddAssign<u32> for Position {
    fn add_assign(&mut self, rhs: u32) {
        self.instruction += usize::try_from(rhs).unwrap();
    }
}

impl core::ops::AddAssign<i32> for Position {
    fn add_assign(&mut self, rhs: i32) {
        self.instruction += isize::try_from(rhs).unwrap();
    }
}

impl core::ops::Sub<u32> for Position {
    type Output = Self;

    fn sub(self, rhs: u32) -> Self::Output {
        let mut ret = self;
        ret.instruction -= usize::try_from(rhs).unwrap();
        ret
    }
}

impl core::ops::Sub<i32> for Position {
    type Output = Self;

    fn sub(self, rhs: i32) -> Self::Output {
        let mut ret = self;
        ret.instruction -= isize::try_from(rhs).unwrap();
        ret
    }
}

impl core::ops::SubAssign<u32> for Position {
    fn sub_assign(&mut self, rhs: u32) {
        self.instruction -= usize::try_from(rhs).unwrap();
    }
}

impl core::ops::SubAssign<isize> for Position {
    fn sub_assign(&mut self, rhs: isize) {
        self.instruction -= rhs;
    }
}

impl Position {
    /// Minimal [`Position`] possible.
    pub const MIN: Self = Self {
        function: FunctionIndex::MIN,
        basic_block: BasicBlockID::MIN,
        instruction: InstructionIndex::MIN,
    };

    /// Maximal [`Position`] possible
    pub const MAX: Self = Self {
        function: FunctionIndex::MAX,
        basic_block: BasicBlockID::MAX,
        instruction: InstructionIndex::MAX,
    };

    /// Create a new [`Position`].
    pub const fn new(
        function: FunctionIndex,
        basic_block: BasicBlockID,
        instruction: InstructionIndex,
    ) -> Self {
        Self {
            function,
            basic_block,
            instruction,
        }
    }

    /// Get associated [`FunctionIndex`]
    pub fn function(&self) -> FunctionIndex {
        self.function
    }

    /// Get associated [`BasicBlockID`]
    pub fn basic_block(&self) -> BasicBlockID {
        self.basic_block
    }

    /// Get associated [`InstructionIndex`]
    pub fn instruction(&self) -> InstructionIndex {
        self.instruction
    }
}
