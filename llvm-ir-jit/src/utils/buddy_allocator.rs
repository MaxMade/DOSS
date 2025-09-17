//! (Generic) Buddy Allocator used for Buffer Management.

use alloc::collections::btree_map::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::alloc::Layout;
use core::ffi::c_void;
use core::fmt::Display;
use core::ptr::NonNull;

use crate::assembler::assembler::AssemblerError;

#[derive(Debug, Clone)]
struct StartEndEntry {
    start: NonNull<c_void>,
    end: NonNull<c_void>,
}

impl StartEndEntry {
    fn size(&self) -> usize {
        unsafe { usize::try_from(self.end.offset_from(self.start)).unwrap() }
    }
}

impl Display for StartEndEntry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "[{:p}:{:p}]", self.start, self.end)
    }
}

impl PartialEq for StartEndEntry {
    fn eq(&self, other: &Self) -> bool {
        if self.start.eq(&other.start) {
            assert!(self.end.eq(&other.end));
            return true;
        }

        return false;
    }
}

impl Eq for StartEndEntry {}

impl PartialOrd for StartEndEntry {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        match self.start.partial_cmp(&other.start) {
            Some(start_ordering) => {
                assert!(
                    matches!(self.end.partial_cmp(&other.end), Some(end_ordering) if start_ordering == end_ordering)
                );
                return Some(start_ordering);
            }
            None => None,
        }
    }
}

impl Ord for StartEndEntry {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        let start_ordering = self.start.cmp(&other.start);
        assert!(self.end.cmp(&other.end) == start_ordering);
        return start_ordering;
    }
}

impl PartialEq<EndStartEntry> for StartEndEntry {
    fn eq(&self, other: &EndStartEntry) -> bool {
        if self.start == other.start {
            assert!(self.end == other.end);
            return true;
        }

        return false;
    }
}

#[derive(Debug, Clone)]
struct EndStartEntry {
    start: NonNull<c_void>,
    end: NonNull<c_void>,
}

impl EndStartEntry {
    fn size(&self) -> usize {
        unsafe { usize::try_from(self.end.offset_from(self.start)).unwrap() }
    }
}

impl Display for EndStartEntry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "[{:p}:{:p}]", self.end, self.start)
    }
}

impl PartialEq for EndStartEntry {
    fn eq(&self, other: &Self) -> bool {
        if self.end.eq(&other.end) {
            assert!(self.start.eq(&other.start));
            return true;
        }

        return false;
    }
}

impl Eq for EndStartEntry {}

impl PartialOrd for EndStartEntry {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        match self.end.partial_cmp(&other.end) {
            Some(end_ordering) => {
                assert!(
                    matches!(self.start.partial_cmp(&other.start), Some(start_ordering) if end_ordering == start_ordering)
                );
                return Some(end_ordering);
            }
            None => None,
        }
    }
}

impl Ord for EndStartEntry {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        let end_ordering = self.end.cmp(&other.end);
        assert!(self.start.cmp(&other.start) == end_ordering);
        return end_ordering;
    }
}

impl PartialEq<StartEndEntry> for EndStartEntry {
    fn eq(&self, other: &StartEndEntry) -> bool {
        if self.start == other.start {
            assert!(self.end == other.end);
            return true;
        }

        return false;
    }
}

/// Generic buddy allocator which stores its metadata outside of the managed memory.
///
/// # Generics
/// - `MIN_LOG_SIZE`: Binary logarithm of the minimal allocation size.
/// - `MAX_LOG_SIZE`: Binary logarithm of the maximal allocation size.
#[derive(Debug)]
pub struct BuddyAllocator<const MIN_LOG_SIZE: usize, const MAX_LOG_SIZE: usize> {
    buckets_index_by_start: Vec<BTreeSet<StartEndEntry>>,
    buckets_index_by_end: Vec<BTreeSet<EndStartEntry>>,
    allocated: BTreeMap<NonNull<c_void>, (NonNull<c_void>, usize)>,
    mem: Option<NonNull<c_void>>,
    available: usize,
    unavailable: usize,

    cur_consumption: usize,
    max_consumption: usize,
}

impl<const MIN_LOG_SIZE: usize, const MAX_LOG_SIZE: usize>
    BuddyAllocator<MIN_LOG_SIZE, MAX_LOG_SIZE>
{
    /// Minimal allocation size in bytes.
    pub const MIN_SIZE: usize = 1 << MIN_LOG_SIZE;

    /// Maximal allocation size in bytes.
    pub const MAX_SIZE: usize = 1 << MAX_LOG_SIZE;

    const NUM_BUCKETS: usize = MAX_LOG_SIZE - MIN_LOG_SIZE + 1;

    /// Create a new, empty [`BuddyAllocator`].
    ///
    /// # Panics
    /// If `MIN_LOG_SIZE` is greater than `MAX_LOG_SIZE`, [`new`](BuddyAllocator::new) will
    /// [`panic`].
    pub fn new() -> Self {
        // Check generics
        if MIN_LOG_SIZE > MAX_LOG_SIZE {
            panic!("Invalid size configuartion: Minimal alllocation size ({}) must be less than maximal size ({})", 1 << MIN_LOG_SIZE, 1 << MAX_LOG_SIZE);
        }

        // Create allocator and initialize its buckets
        let mut allocator = Self {
            buckets_index_by_start: Vec::with_capacity(Self::NUM_BUCKETS),
            buckets_index_by_end: Vec::with_capacity(Self::NUM_BUCKETS),
            allocated: BTreeMap::new(),
            mem: None,
            available: 0,
            unavailable: 0,
            cur_consumption: 0,
            max_consumption: 0,
        };
        allocator
            .buckets_index_by_start
            .resize(Self::NUM_BUCKETS, BTreeSet::new());
        allocator
            .buckets_index_by_end
            .resize(Self::NUM_BUCKETS, BTreeSet::new());

        return allocator;
    }

    /// Get maximal allocation size in bytes.
    pub const fn max_alloc_size(&self) -> usize {
        Self::MAX_SIZE
    }

    /// Get minimal allocation size in bytes.
    pub const fn min_alloc_size(&self) -> usize {
        Self::MIN_SIZE
    }

    fn round_up(value: usize) -> usize {
        if value.is_power_of_two() {
            return value;
        }
        1 << (value.ilog2() + 1)
    }

    fn round_down(value: usize) -> usize {
        1 << value.ilog2()
    }

    fn validate_bucket(bucket: usize) -> bool {
        if bucket >= Self::NUM_BUCKETS {
            log::error!(
                "Bucket ({}) is out of bounds [0:{}]",
                bucket,
                Self::NUM_BUCKETS
            );
            return false;
        }

        return true;
    }

    fn validate_size(size: usize) -> bool {
        if !size.is_power_of_two() {
            log::error!("Size ({:#x}) is not a power of two!", size);
            return false;
        }

        if size < Self::MIN_SIZE {
            log::error!(
                "Size ({:#x}) is less than minimal allocation size ({:#x})!",
                size,
                Self::MIN_SIZE
            );
            return false;
        }

        if size > Self::MAX_SIZE {
            log::error!(
                "Size ({:#x}) is greater than maximal allocation size ({:#x})!",
                size,
                Self::MAX_SIZE
            );
            return false;
        }

        return true;
    }

    fn validate_ptr_size(&self, ptr: NonNull<c_void>, size: usize) -> bool {
        let mem = match self.mem {
            Some(mem) => mem,
            None => {
                log::error!("Allocator does not seem to be initialized!");
                return false;
            }
        };
        let mem_start = mem;
        let mem_end = unsafe { mem_start.byte_add(self.available + self.unavailable) };

        let start = ptr;
        let end = unsafe { ptr.byte_add(size) };

        if !Self::validate_size(size) {
            log::error!("Size ({}) is invalid", size);
            return false;
        }

        let offset = unsafe { ptr.offset_from(mem_start) };
        match usize::try_from(offset) {
            Ok(offset) if offset % Self::MIN_SIZE == 0 => { /* Nothing to do here! */ }
            _ => {
                log::error!("Pointer ({:p}) has invalid offset ({:#x})", ptr, offset);
                return false;
            }
        }

        if start < mem_start || start > mem_end {
            log::error!(
                "Pointer ({:p}) is out of bounds: [{:p}:{:p}]",
                start,
                mem_start,
                mem_end
            );
            return false;
        }

        if end < mem_start || end > mem_end {
            log::error!(
                "Pointer ({:p}) is out of bounds: [{:p}:{:p}]",
                end,
                mem_start,
                mem_end
            );
            return false;
        }

        return true;
    }

    fn validate_metadata(&self) -> bool {
        let mut available_by_start = 0;
        for bucket in self.buckets_index_by_start.iter() {
            for entry in bucket.iter() {
                if !self.validate_ptr_size(entry.start, entry.size()) {
                    log::error!("Invalid Start-End entry: {}", entry);
                    return false;
                }
                available_by_start += entry.size();
            }
        }

        let mut available_by_end = 0;
        for bucket in self.buckets_index_by_end.iter() {
            for entry in bucket.iter() {
                if !self.validate_ptr_size(entry.start, entry.size()) {
                    log::error!("Invalid End-Start entry: {}", entry);
                    return false;
                }
                available_by_end += entry.size();
            }
        }

        if available_by_start != self.available {
            log::error!("Amount of available memory differs between Start-End Entries ({}) and the expected value ({})!", available_by_start, self.available);
            return false;
        }

        if available_by_end != self.available {
            log::error!("Amount of available memory differs between End-Start Entries ({}) and the expected value ({})!", available_by_end, self.available);
            return false;
        }

        let mut unavailable = 0;
        for (ret, (ptr, size)) in self.allocated.iter() {
            let start = *ptr;
            let end = unsafe { start.byte_add(*size) };
            if !self.validate_ptr_size(*ptr, *size) {
                log::error!("Invalid allocated entry: [{:?}:{:?}]", start, end);
                return false;
            }

            if *ret < start || end <= *ret {
                log::error!(
                    "Returned pointer ({:p}) is out of bounds ([{:p}{:p}])",
                    ret,
                    start,
                    end
                );
                return false;
            }

            unavailable += size;
        }

        if unavailable != self.unavailable {
            log::error!(
                "Amount of unavailable memory ({}) does not match the expected value ({})!",
                unavailable,
                self.unavailable
            );
            return false;
        }

        return true;
    }

    fn validate_entries(
        &self,
        start_end_entry: &StartEndEntry,
        end_start_entry: &EndStartEntry,
    ) -> bool {
        if start_end_entry != end_start_entry {
            log::error!(
                "Start-End Entry ({}) does not match End-Start Entry ({})!",
                start_end_entry,
                end_start_entry
            );
            return false;
        }

        if !self.validate_ptr_size(start_end_entry.start, start_end_entry.size()) {
            log::error!(
                "Start-End Entry ({}) has a invalid pointer/size combination!",
                start_end_entry
            );
            return false;
        }

        if !self.validate_ptr_size(end_start_entry.start, end_start_entry.size()) {
            log::error!(
                "End-Start Entry ({}) has a invalid pointer/size combination!",
                end_start_entry
            );
            return false;
        }

        true
    }

    fn split(
        &mut self,
        start_end_entry: StartEndEntry,
        end_start_entry: EndStartEntry,
    ) -> (StartEndEntry, EndStartEntry) {
        // Input Sanity Check
        assert!(self.validate_entries(&start_end_entry, &end_start_entry));

        let size = start_end_entry.size() / 2;
        let (start_end_entry_a, end_start_entry_a) =
            self.create_entries(start_end_entry.start, size);
        let (start_end_entry_b, end_start_entry_b) =
            self.create_entries(unsafe { start_end_entry.start.byte_add(size) }, size);

        self.insert_entries(start_end_entry_b, end_start_entry_b);

        // Output Sanity Check
        assert!(self.validate_entries(&start_end_entry_a, &end_start_entry_a));

        return (start_end_entry_a, end_start_entry_a);
    }

    fn try_merge(
        &mut self,
        start_end_entry: StartEndEntry,
        end_start_entry: EndStartEntry,
    ) -> Result<(StartEndEntry, EndStartEntry), (StartEndEntry, EndStartEntry)> {
        // Input Sanity Check
        assert!(self.validate_entries(&start_end_entry, &end_start_entry));

        let start_end_entry_a = start_end_entry;
        let end_start_entry_a = end_start_entry;

        // Early out: Reached last bucket
        if start_end_entry_a.size() == Self::MAX_SIZE {
            // Ouput Sanity Check
            assert!(self.validate_entries(&start_end_entry_a, &end_start_entry_a));
            return Err((start_end_entry_a, end_start_entry_a));
        }

        let (start_end_entry_b, end_start_entry_b) =
            self.buddy(&start_end_entry_a, &end_start_entry_a);
        if self.try_remove_entries(&start_end_entry_b, &end_start_entry_b) {
            let ptr_a = start_end_entry_a.start;
            let ptr_b = start_end_entry_b.start;
            let ptr = NonNull::min(ptr_a, ptr_b);

            assert!(start_end_entry_a.size() == start_end_entry_b.size());
            let size = start_end_entry_a.size() + start_end_entry_b.size();

            let (start_end_entry, end_start_entry) = self.create_entries(ptr, size);

            // Output Sanity Check
            assert!(self.validate_entries(&start_end_entry, &end_start_entry));
            return Ok((start_end_entry, end_start_entry));
        }

        // Ouput Sanity Check
        assert!(self.validate_entries(&start_end_entry_a, &end_start_entry_a));
        return Err((start_end_entry_a, end_start_entry_a));
    }

    fn insert_entries(&mut self, start_end_entry: StartEndEntry, end_start_entry: EndStartEntry) {
        // Input Sanity Check
        assert!(self.validate_entries(&start_end_entry, &end_start_entry));

        let size = start_end_entry.size();
        let bucket = Self::bucket(size);

        let unique = self.buckets_index_by_start[bucket].insert(start_end_entry);
        assert!(unique);

        let unique = self.buckets_index_by_end[bucket].insert(end_start_entry);
        assert!(unique);
    }

    fn try_remove_entries(
        &mut self,
        start_end_entry: &StartEndEntry,
        end_start_entry: &EndStartEntry,
    ) -> bool {
        // Input Sanity Check
        assert!(self.validate_entries(&start_end_entry, &end_start_entry));

        let size = start_end_entry.size();
        let bucket = Self::bucket(size);

        if self.buckets_index_by_start[bucket].remove(start_end_entry) {
            if self.buckets_index_by_end[bucket].remove(end_start_entry) {
                return true;
            }
            panic!("Did not found expected End-Start Value {}", end_start_entry);
        }

        return false;
    }

    fn create_entries(&self, ptr: NonNull<c_void>, size: usize) -> (StartEndEntry, EndStartEntry) {
        // Input Sanity Check
        assert!(self.validate_ptr_size(ptr, size));

        let start = ptr;
        let end = unsafe { ptr.byte_add(size) };

        let start_end_entry = StartEndEntry { start, end };
        let end_start_entry = EndStartEntry { start, end };

        // Output Sanity Check
        assert!(self.validate_entries(&start_end_entry, &end_start_entry));

        return (start_end_entry, end_start_entry);
    }

    fn bucket(size: usize) -> usize {
        // Input Sanity Check
        assert!(Self::validate_size(size));

        size.ilog2() as usize - MIN_LOG_SIZE
    }

    fn remove_by_bucket(&mut self, bucket: usize) -> Option<(StartEndEntry, EndStartEntry)> {
        // Input Sanity Check
        assert!(Self::validate_bucket(bucket));

        if let Some(start_end_entry) = self.buckets_index_by_start[bucket].pop_first() {
            let (start_end_entry, end_start_entry) =
                self.create_entries(start_end_entry.start, start_end_entry.size());
            let success = self.buckets_index_by_end[bucket].remove(&end_start_entry);
            assert!(success);

            // Output Sanity Check
            assert!(self.validate_entries(&start_end_entry, &end_start_entry));

            return Some((start_end_entry, end_start_entry));
        }

        None
    }

    fn buddy(
        &self,
        start_end_entry: &StartEndEntry,
        end_start_entry: &EndStartEntry,
    ) -> (StartEndEntry, EndStartEntry) {
        // Input Sanity Check
        assert!(self.validate_entries(&start_end_entry, &end_start_entry));

        let mem = self.mem.unwrap();

        let start_a = start_end_entry.start;
        let size_a = start_end_entry.size();
        let offset_a = unsafe { usize::try_from(start_a.offset_from(mem)).unwrap() };

        let offset_b = offset_a ^ size_a;
        let start_b = unsafe { mem.byte_add(offset_b) };
        let size_b = size_a;

        let (start_end_entry, end_start_entry) = self.create_entries(start_b, size_b);

        // Input Sanity Check
        assert!(self.validate_entries(&start_end_entry, &end_start_entry));

        return (start_end_entry, end_start_entry);
    }

    /// Initialize allocator
    ///
    /// # Panics
    ///
    /// [`initialize`](BuddyAllocator::initialize) must only invoked once! Otherwise, [`panic`]
    /// will be triggered!.
    pub unsafe fn initialize(&mut self, ptr: NonNull<c_void>, size: usize) {
        if self.mem.is_some() {
            panic!("Detected duplicate initialization of allocator: The allocator must not be initialized more than onced!");
        }

        // Save pointer to memory
        self.mem = Some(ptr);

        // Update size information
        self.available = Self::round_down(size);
        self.unavailable = size - self.available;

        // Insert manually
        if self.available > Self::MAX_SIZE {
            let num_splits = self.available / Self::MAX_SIZE;
            assert!(self.available % Self::MAX_SIZE == 0);

            let bucket = Self::bucket(Self::MAX_SIZE);

            for i in 0..num_splits {
                let ptr = unsafe { ptr.byte_add(i * Self::MAX_SIZE) };
                let (start_end_entry, end_start_entry) = self.create_entries(ptr, Self::MAX_SIZE);

                let unique = self.buckets_index_by_start[bucket].insert(start_end_entry);
                assert!(unique);

                let unique = self.buckets_index_by_end[bucket].insert(end_start_entry);
                assert!(unique);
            }
        } else {
            let bucket = Self::bucket(self.available);

            let (start_end_entry, end_start_entry) = self.create_entries(ptr, self.available);

            let unique = self.buckets_index_by_start[bucket].insert(start_end_entry);
            assert!(unique);

            let unique = self.buckets_index_by_end[bucket].insert(end_start_entry);
            assert!(unique);
        }
    }

    /// Attempts to allocate a block of memory.
    ///
    /// On success, returns a [`NonNull<[u8]>`](NonNull) meeting the size and alignment guarantees
    /// of layout. Otherwise, a [`AssemblerError`] is returned.
    pub fn allocate(&mut self, layout: Layout) -> Result<NonNull<c_void>, AssemblerError> {
        self.cur_consumption = self.cur_consumption + layout.size();
        self.max_consumption = usize::max(self.max_consumption, self.cur_consumption);

        // Calculate the required size/alignment
        let required_size = usize::max(
            Self::round_up(layout.size() + layout.align() - 1),
            Self::MIN_SIZE,
        );
        let required_alignment = layout.align();

        // Early out: Required size exceeds maximal allocation size
        if required_size > Self::MAX_SIZE {
            return Err(AssemblerError::OutOfMemory);
        }

        // Try to find suitable memory block
        let optimal_bucket = Self::bucket(required_size);
        for bucket in optimal_bucket..Self::NUM_BUCKETS {
            // Found suitable memory block
            if let Some((mut start_end_entry, mut end_start_entry)) = self.remove_by_bucket(bucket)
            {
                // Split memory block
                for _ in optimal_bucket..bucket {
                    (start_end_entry, end_start_entry) =
                        self.split(start_end_entry, end_start_entry);
                }
                assert!(start_end_entry.size() == required_size);
                assert!(end_start_entry.size() == required_size);

                // Prepare memory block
                let mut ptr = start_end_entry.start;
                let remainder = ptr.as_ptr() as usize % required_alignment;
                if remainder != 0 {
                    ptr = unsafe { ptr.byte_add(required_alignment - remainder) };
                }

                // Update metadata
                self.available -= start_end_entry.size();
                self.unavailable += start_end_entry.size();
                let previous = self
                    .allocated
                    .insert(ptr, (start_end_entry.start, start_end_entry.size()));
                assert!(previous.is_none());
                assert!(self.validate_metadata());

                return Ok(ptr);
            }
        }

        return Err(AssemblerError::OutOfMemory);
    }

    /// Deallocates the memory referenced by `ptr`.
    pub fn deallocate(&mut self, ptr: NonNull<c_void>, layout: Layout) {
        self.cur_consumption = self.cur_consumption - layout.size();

        // Ignore layout as we are checking `ptr` ourself!
        let _ = layout;

        let (ptr, size) = &match self.allocated.remove(&ptr) {
            Some(entry) => entry,
            None => panic!("Invalid pointer {:?}", ptr),
        };

        // Try to merge with other entries
        let (mut start_end_entry, mut end_start_entry) = self.create_entries(*ptr, *size);
        let (start_end_entry, end_start_entry) = loop {
            (start_end_entry, end_start_entry) =
                match self.try_merge(start_end_entry, end_start_entry) {
                    Ok(entries) => entries,
                    Err(entries) => break entries,
                };
        };

        // Insert final entries
        let bucket = Self::bucket(start_end_entry.size());

        let unique = self.buckets_index_by_start[bucket].insert(start_end_entry);
        assert!(unique);

        let unique = self.buckets_index_by_end[bucket].insert(end_start_entry);
        assert!(unique);

        // Update metadata
        self.available += size;
        self.unavailable -= size;
        assert!(self.validate_metadata());
    }

    /// Get current memory consumptions.
    pub fn current_mem_consumption(&self) -> usize {
        self.cur_consumption
    }

    /// Get maximum memory consumptions.
    pub fn maximum_mem_consumption(&self) -> usize {
        self.max_consumption
    }

    /// Cleanup of initialized allocator.
    ///
    /// # Panics
    /// [`cleanup`](BuddyAllocator::cleanup) [`panic`]s if
    /// - there are some outstanding allocations
    /// - the [`BuddyAllocator`] was not [`initialize`](BuddyAllocator::initialize)d.
    #[must_use]
    pub fn cleanup(self) -> (NonNull<c_void>, usize) {
        if !self.allocated.is_empty() {
            panic!("Allocator has some outstanding allocations!");
        }

        let mem = self.mem.unwrap();
        let size = self.available + self.unavailable;

        (mem, size)
    }
}

unsafe impl<const MIN_LOG_SIZE: usize, const MAX_LOG_SIZE: usize> Send
    for BuddyAllocator<MIN_LOG_SIZE, MAX_LOG_SIZE>
{
}

unsafe impl<const MIN_LOG_SIZE: usize, const MAX_LOG_SIZE: usize> Sync
    for BuddyAllocator<MIN_LOG_SIZE, MAX_LOG_SIZE>
{
}
