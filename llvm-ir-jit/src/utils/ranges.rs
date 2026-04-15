//! Ranges Abstraction

use core::ops::Add;

use alloc::vec::Vec;

/// Range Abstraction over different points
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Range<P: PartialEq + Eq + PartialOrd + Ord + Clone + Add<usize, Output = P>> {
    // Sorted list of points without duplicates
    points: Vec<P>,
}

impl<P: PartialEq + Eq + PartialOrd + Ord + Clone + Add<usize, Output = P>> Range<P> {
    /// Create an empty [`Range`].
    pub fn new() -> Self {
        Self { points: Vec::new() }
    }

    fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Check if [`Range`] covers point.
    pub fn covers(&self, point: &P) -> bool {
        match (self.points.first(), self.points.last()) {
            (Some(first), Some(last)) => first <= point && point <= last,
            (None, None) => false,
            _ => panic!(),
        }
    }

    // Add usage (keeps sorted, no duplicates)
    pub fn add(&mut self, point: P) {
        match self.points.binary_search(&point) {
            Ok(_) => { /* Element exists, nothing to do here! */ }
            Err(idx) => self.points.insert(idx, point),
        }
    }

    // Split *before* `usage`
    //
    // Returns the right-hand side
    pub fn split_before(&mut self, point: &P) -> Range<P> {
        let idx = match self.points.binary_search(point) {
            Ok(idx) => idx,
            Err(idx) => idx,
        };

        let right = self.points.split_off(idx);
        Range { points: right }
    }
}

/// List of [`Range`]s.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ranges<P: PartialEq + Eq + PartialOrd + Ord + Clone + Add<usize, Output = P>> {
    // Sorted list of points without duplicates
    ranges: Vec<Range<P>>,
}

impl<P: PartialEq + Eq + PartialOrd + Ord + Clone + Add<usize, Output = P>> Ranges<P> {
    /// Create an empty [`Range`].
    pub fn new() -> Self {
        Self { ranges: Vec::new() }
    }

    fn idx(&self, point: &P) -> Result<usize, usize> {
        self.ranges.binary_search_by(|range| {
            if range.covers(&point) {
                core::cmp::Ordering::Equal
            } else {
                range.points.first().unwrap().cmp(&point)
            }
        })
    }

    /// Check if [`Range`] covers point.
    pub fn covers(&self, point: &P) -> bool {
        match self.idx(point) {
            Ok(_) => true,
            Err(_) => false,
        }
    }

    // Add usage (keeps sorted, no duplicates)
    pub fn add(&mut self, point: P) {
        match self.idx(&point) {
            Ok(idx) => {
                let range = &mut self.ranges[idx];
                range.add(point);
            }

            Err(idx) => {
                match (
                    idx.checked_sub(1).map(|idx| self.ranges.get(idx)),
                    self.ranges.get(idx),
                ) {
                    (Some(_), Some(_)) => {
                        let mut right = self.ranges.remove(idx);
                        let left = &mut self.ranges[idx - 1];
                        left.points.push(point);
                        left.points.append(&mut right.points);
                    }
                    (None, None) => {
                        let mut range = Range::new();
                        range.points.push(point);
                        self.ranges.push(range);
                    }
                    (Some(_), None) => self.ranges[idx - 1].add(point),
                    (None, Some(_)) => self.ranges[idx].add(point),
                }
            }
        };
    }

    // Split *before* `usage`
    pub fn split_before(&mut self, point: &P) {
        match self.idx(&point) {
            Ok(idx) => {
                let mut range = self.ranges.remove(idx);

                let other = range.split_before(point);

                if !other.is_empty() {
                    self.ranges.insert(idx, other);
                }

                if !range.is_empty() {
                    self.ranges.insert(idx, range);
                }
            }
            Err(_) => panic!("Unable to split non-existing range"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_add() {
        let mut range = Range::new();
        assert!(range.points.as_slice() == &[]);

        range.add(1);
        assert!(range.points.as_slice() == &[1]);

        range.add(5);
        assert!(range.points.as_slice() == &[1, 5]);

        range.add(3);
        assert!(range.points.as_slice() == &[1, 3, 5]);

        range.add(1);
        range.add(3);
        range.add(5);
        assert!(range.points.as_slice() == &[1, 3, 5]);
    }

    #[test]
    fn range_split_before() {
        let mut range = Range::new();
        assert!(range.points.as_slice() == &[]);

        range.add(1);
        range.add(3);
        range.add(5);

        // Remove 0
        let mut test = range.clone();
        let other = test.split_before(&0);
        assert!(test.points.as_slice() == &[]);
        assert!(other.points.as_slice() == &[1, 3, 5]);

        // Remove 1
        let mut test = range.clone();
        let other = test.split_before(&1);
        assert!(test.points.as_slice() == &[]);
        assert!(other.points.as_slice() == &[1, 3, 5]);

        // Remove 2
        let mut test = range.clone();
        let other = test.split_before(&2);
        assert!(test.points.as_slice() == &[1]);
        assert!(other.points.as_slice() == &[3, 5]);

        // Remove 3
        let mut test = range.clone();
        let other = test.split_before(&3);
        assert!(test.points.as_slice() == &[1]);
        assert!(other.points.as_slice() == &[3, 5]);

        // Remove 4
        let mut test = range.clone();
        let other = test.split_before(&4);
        assert!(test.points.as_slice() == &[1, 3]);
        assert!(other.points.as_slice() == &[5]);

        // Remove 5
        let mut test = range.clone();
        let other = test.split_before(&5);
        assert!(test.points.as_slice() == &[1, 3]);
        assert!(other.points.as_slice() == &[5]);

        // Remove 6
        let mut test = range.clone();
        let other = test.split_before(&6);
        assert!(test.points.as_slice() == &[1, 3, 5]);
        assert!(other.points.as_slice() == &[]);

        // Remove 7
        let mut test = range.clone();
        let other = test.split_before(&7);
        assert!(test.points.as_slice() == &[1, 3, 5]);
        assert!(other.points.as_slice() == &[]);
    }

    #[test]
    fn ranges() {
        let mut ranges = Ranges::new();

        ranges.add(1);
        assert!(ranges.ranges[0].points.as_slice() == &[1], "{:?}", ranges);

        ranges.add(5);
        assert!(
            ranges.ranges[0].points.as_slice() == &[1, 5],
            "{:?}",
            ranges
        );

        ranges.add(3);
        assert!(
            ranges.ranges[0].points.as_slice() == &[1, 3, 5],
            "{:?}",
            ranges
        );

        let mut test = ranges.clone();
        test.split_before(&1);
        assert!(test.ranges[0].points.as_slice() == &[1, 3, 5], "{:?}", test);

        let mut test = ranges.clone();
        test.split_before(&2);
        assert!(test.ranges[0].points.as_slice() == &[1], "{:?}", test);
        assert!(test.ranges[1].points.as_slice() == &[3, 5], "{:?}", test);

        let mut test = ranges.clone();
        test.split_before(&3);
        assert!(test.ranges[0].points.as_slice() == &[1], "{:?}", test);
        assert!(test.ranges[1].points.as_slice() == &[3, 5], "{:?}", test);

        let mut test = ranges.clone();
        test.split_before(&4);
        assert!(test.ranges[0].points.as_slice() == &[1, 3], "{:?}", test);
        assert!(test.ranges[1].points.as_slice() == &[5], "{:?}", test);

        let mut test = ranges.clone();
        test.split_before(&5);
        assert!(test.ranges[0].points.as_slice() == &[1, 3], "{:?}", test);
        assert!(test.ranges[1].points.as_slice() == &[5], "{:?}", test);

        let mut test = ranges.clone();
        test.split_before(&3);
        test.split_before(&5);
        assert!(test.ranges[0].points.as_slice() == &[1], "{:?}", test);
        assert!(test.ranges[1].points.as_slice() == &[3], "{:?}", test);
        assert!(test.ranges[2].points.as_slice() == &[5], "{:?}", test);

        test.add(2);
        assert!(test.ranges[0].points.as_slice() == &[1, 2, 3], "{:?}", test);
        assert!(test.ranges[1].points.as_slice() == &[5], "{:?}", test);

        test.add(4);
        assert!(
            test.ranges[0].points.as_slice() == &[1, 2, 3, 4, 5],
            "{:?}",
            test
        );
    }
}
