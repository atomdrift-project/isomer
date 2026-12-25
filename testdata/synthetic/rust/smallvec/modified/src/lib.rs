#![doc = include_str!("../README.md")]
#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(feature = "nightly", feature(deref_pure_trait, dropck_eyepatch))]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "borsh")]
mod borsh;
mod comparisons;
mod conversions;
mod error;
mod guards;
mod iterators;
mod locatedlength;
mod macros;
#[cfg(feature = "malloc-size-of")]
mod mallocsizeof;
mod newrange;
mod outlives;
mod rawsmallvec;
mod references;
#[cfg(feature = "rkyv")]
mod rkyv;
#[cfg(feature = "serde")]
mod serde;
#[cfg(feature = "zerocopy")]
mod zerocopy;

#[cfg(any(feature = "internals", feature = "nightly"))]
use add_syntax::prepend;
#[rustfmt::ignore]
use alloc::vec;
#[cfg(feature = "arbitrary")]
use arbitrary::{
    Arbitrary,
    Result as Random,
    Unstructured,
    size_hint::and
};
#[cfg(feature = "bytemuck")]
use bytemuck::Zeroable;
#[cfg(feature = "bytes")]
use bytes::{
    Buf,
    BufMut,
    buf::UninitSlice
};
#[cfg(feature = "defmt")]
use defmt::{
    Format,
    Formatter as DeFormatter,
    write as dewrite
};
#[cfg(feature = "encase")]
use encase::impl_rts_array;
#[cfg(feature = "proptest")]
use proptest::{
    arbitrary::Arbitrary as Proptest,
    collection::{
        SizeRange,
        VecStrategy,
        vec as create_vec
    },
    strategy::{
        Map as StrategyMap,
        Strategy
    }
};
#[cfg(feature = "std")]
use std::io::{
    Result as IoResult,
    Write
};
#[cfg(feature = "zeroize")]
use zeroize::Zeroize;
#[cfg(feature = "schemars")]
use {
    alloc::borrow::Cow,
    schemars::{
        JsonSchema,
        Schema,
        SchemaGenerator
    }
};
use {
    alloc::{
        alloc::Global,
        boxed::Box,
        vec::Vec
    },
    core::{
        alloc::{
            Allocator,
            Layout
        },
        fmt::{
            Debug,
            Formatter,
            Result as Formatted
        },
        hash::{
            Hash,
            Hasher
        },
        mem::{
            ManuallyDrop,
            MaybeUninit
        },
        ops::{
            Range,
            RangeBounds
        },
        ptr::{
            NonNull,
            copy,
            copy_nonoverlapping,
            drop_in_place,
            slice_from_raw_parts_mut,
            swap
        },
        slice::{
            Iter,
            IterMut,
            from_raw_parts,
            from_raw_parts_mut
        }
    },
    guards::{
        deallocate::DeallocateGuard,
        drop::DropGuard,
        retain::RetainGuard,
        setlen::SetLenOnDrop
    },
    newrange::NewRange
};
pub use {
    error::SmallVecError,
    iterators::{
        drain::Drain,
        extractif::ExtractIf,
        intoiter::IntoIter,
        splice::Splice
    }
};
#[cfg_attr(feature = "internals", prepend(pub))]
use {
    locatedlength::LocatedLength,
    outlives::Outlives,
    rawsmallvec::RawSmallVec
};

#[repr(C)]
/// A vector that stores up to `INLINE` elements inline and spills to an
/// allocator-managed buffer when it grows beyond that capacity.
///
/// The vector owns every element in `0..len()`. For non-zero-sized items,
/// `capacity()` is at least `INLINE`; zero-sized items have an effectively
/// unlimited capacity and never spill. The allocator is retained for the
/// lifetime of the vector and is used to grow, shrink, and free its heap
/// buffer.
///
/// # Examples
///
/// ```
/// use smallvec::SmallVec;
///
/// let mut values: SmallVec<_, 4> = SmallVec::from([1, 2, 3]);
/// values.push(4);
/// assert!(!values.spilled());
/// values.push(5);
/// assert!(values.spilled());
/// ```
pub struct SmallVec<Item, const INLINE: usize, Heap: Allocator = Global> {
    length: LocatedLength<Item>,
    raw: RawSmallVec<Item, INLINE>,
    allocator: Heap
}

// SAFETY: moving the vector transfers ownership of its elements and allocator;
// both are `Send` under these bounds.
unsafe impl<Item: Send, const INLINE: usize, Heap: Allocator + Send> Send
    for SmallVec<Item, INLINE, Heap>
{
}
// SAFETY: shared access exposes only shared references to elements, and the
// allocator is shared only when it implements `Sync`.
unsafe impl<Item: Sync, const INLINE: usize, Heap: Allocator + Sync> Sync
    for SmallVec<Item, INLINE, Heap>
{
}

impl<Item, const INLINE: usize> Default for SmallVec<Item, INLINE, Global> {
    #[inline(always)]
    fn default() -> Self { Self::new() }
}

impl<Item, const INLINE: usize> SmallVec<Item, INLINE, Global> {
    /// Creates an empty vector that uses the global allocator if it spills.
    #[inline(always)]
    pub const fn new() -> SmallVec<Item, INLINE, Global> { Self::new_in(Global) }

    /// Tries to create a vector with at least `capacity` slots.
    ///
    /// Capacity up to `INLINE` is provided by inline storage without an
    /// allocation. Returns [`SmallVecError::CapacityOverflow`] if the requested
    /// allocation cannot be represented, or [`SmallVecError::AllocationError`]
    /// if allocation fails.
    #[inline(always)]
    pub fn try_with_capacity(capacity: usize) -> Result<Self, SmallVecError> {
        Self::try_with_capacity_in(capacity, Global)
    }

    /// Creates a vector with at least `capacity` slots.
    ///
    /// Capacity up to `INLINE` is provided by inline storage. Panics or invokes
    /// the allocation error handler if the requested capacity cannot be
    /// obtained.
    #[inline(always)]
    #[track_caller]
    pub fn with_capacity(capacity: usize) -> Self { Self::with_capacity_in(capacity, Global) }

    /// Creates a vector from an array, storing its elements inline.
    ///
    /// # Panics
    ///
    /// Panics at compile time if `S > INLINE`.
    #[inline]
    pub const fn inline<const S: usize>(elements: [Item; S]) -> Self {
        const {
            assert!(S <= INLINE);
        }

        // Although we create a new buffer, since S and INLINE are known at
        // compile time, even with `-C opt-level=1`, it gets optimized
        // as best as it could be. (Checked with <godbolt.org>)
        let mut buf: [MaybeUninit<Item>; INLINE] = [const { MaybeUninit::uninit() }; INLINE];

        // The elements are moved into `buf` and will be dropped by SmallVec.
        let elements = ManuallyDrop::new(elements);

        // SAFETY: `S <= INLINE` (asserted above), so `buf` has room for one
        // `[Item; S]`, with the same alignment as `Item`. `buf` and `elements`
        // are distinct locals, so they do not overlap. `elements` is wrapped
        // in `ManuallyDrop`, so the array is dropped exactly once, by SmallVec.
        unsafe {
            copy_nonoverlapping(
                &raw const elements,
                buf.as_mut_ptr().cast::<ManuallyDrop<[Item; S]>>(),
                1
            );
        }

        // SAFETY: all the members in 0..S are initialized
        Self {
            length: LocatedLength::new(S, false),
            raw: RawSmallVec {
                inline: ManuallyDrop::new(buf)
            },
            allocator: Global
        }
    }

    /// Creates a vector from an initialized inline buffer and a logical length.
    ///
    /// Elements in `buf[..length]` become the vector's contents. Initialized
    /// elements in the remainder of `buf` are dropped before this method
    /// returns.
    ///
    /// # Panics
    ///
    /// Panics if `length > INLINE`.
    #[inline]
    #[track_caller]
    pub fn inline_with_length(buf: [Item; INLINE], length: usize) -> Self {
        assert!(length <= INLINE);
        // SAFETY: all the members in 0..length are initialized
        let mut vec = Self {
            length: LocatedLength::new(length, false),
            raw: RawSmallVec {
                inline: ManuallyDrop::new(buf.map(MaybeUninit::new))
            },
            allocator: Global
        };
        // Deallocate the remaining elements so no memory is leaked.
        unsafe {
            // SAFETY: both the input and output pointers are in range of the
            // stack allocation
            let remainder_ptr = vec.raw.as_mut_ptr_inline().add(length);
            let remainder_len = INLINE - length;

            // SAFETY: the values are initialized, so dropping them here is
            // fine.
            slice_from_raw_parts_mut(remainder_ptr, remainder_len).drop_in_place();
        }

        vec
    }

    /// Constructs a `SmallVec` from an inline buffer without copying elements.
    ///
    /// The first `length` entries become the vector's contents. Any initialized
    /// entries after `length` are not dropped by this method and must not be
    /// treated as initialized vector elements.
    ///
    /// # Examples
    ///
    /// ```
    /// use {
    ///     smallvec::SmallVec,
    ///     std::mem::MaybeUninit
    /// };
    ///
    /// let buf = [
    ///     MaybeUninit::new(1),
    ///     MaybeUninit::new(2),
    ///     MaybeUninit::new(3),
    ///     MaybeUninit::new(4),
    ///     MaybeUninit::new(5),
    ///     MaybeUninit::uninit(),
    ///     MaybeUninit::uninit(),
    ///     MaybeUninit::uninit()
    /// ];
    /// let sv = unsafe { SmallVec::inline_with_length_unchecked(buf, 5) };
    ///
    /// assert_eq!(&*sv, &[1, 2, 3, 4, 5]);
    /// ```
    ///
    /// # Safety
    ///
    /// `length <= INLINE`, and every element in `buf[..length]` must be
    /// initialized. Every slot in `buf[length..]` must be uninitialized, since
    /// this method does not drop values in that range.
    #[inline]
    pub const unsafe fn inline_with_length_unchecked(
        buf: [MaybeUninit<Item>; INLINE],
        length: usize
    ) -> Self {
        Self {
            length: LocatedLength::new(length, false),
            raw: RawSmallVec {
                inline: ManuallyDrop::new(buf)
            },
            allocator: Global
        }
    }

    #[inline(always)]
    /// Creates a `SmallVec` from a standard vector.
    ///
    /// The use of this method is discouraged in favor of `SmallVec::from(vec)`
    pub fn from_vec(vec: Vec<Item, Global>) -> Self { vec.into() }

    #[inline(always)]
    #[deprecated(since = "2.0.0-beta.3", note = "use `From::<&[Item]>::from` instead")]
    /// Copies a slice into a `SmallVec`.
    ///
    /// This deprecated alias is equivalent to `SmallVec::from(slice)`.
    pub fn from_slice_copy(slice: &[Item]) -> Self
    where Item: Clone {
        Self::from(slice)
    }

    /// Decomposes the vector into its complete representation.
    ///
    /// Unlike a `(ptr, len, cap)` triple, this works for inline vectors too:
    /// the `LocatedLength` says which member of `RawSmallVec` is active.
    ///
    /// The parts own the elements and (if spilled) the heap buffer. Dropping
    /// them leaks both; pass them to [`parts`](Self::parts) to get a `SmallVec`
    /// back.
    #[inline(always)]
    #[must_use = "dropping the parts leaks the elements and the heap buffer"]
    #[cfg(feature = "internals")]
    #[deprecated(
        since = "2.0.0-beta.4",
        note = "use `Into::<(LocatedLength<Item>, RawSmallVec<Item, INLINE>)>` instead"
    )]
    pub fn into_parts(self) -> (LocatedLength<Item>, RawSmallVec<Item, INLINE>) { self.into() }

    /// Rebuilds a `SmallVec` from the parts returned by
    /// [`into_parts`](Self::into_parts).
    ///
    /// # Safety
    ///
    /// - `raw` is a valid `RawSmallVec`, and its active member is the one
    ///   `length` says: `heap` if `length.is_spilled()`, otherwise `inline`.
    /// - The first `length.len()` elements of the active buffer are
    ///   initialized, and `length.len()` does not exceed its capacity.
    /// - If `length.is_spilled()`, the capacity is greater than `INLINE` and
    ///   the pointer was allocated by `Global` with
    ///   `Layout::array::<Item>(capacity)`.
    /// - The parts are not used again afterwards.
    #[inline(always)]
    #[cfg(feature = "internals")]
    pub unsafe fn parts(length: LocatedLength<Item>, raw: RawSmallVec<Item, INLINE>) -> Self {
        unsafe { Self::parts_in(length, raw, Global) }
    }
}

impl<Item, const INLINE: usize, Heap: Allocator> SmallVec<Item, INLINE, Heap> {
    const IS_ZST: bool = size_of::<Item>() == 0;

    /// Sets the vector's length without changing its storage.
    ///
    /// This will explicitly set the size of the vector, without actually
    /// modifying its buffers, so it is up to the caller to ensure that the
    /// vector is actually the specified size.
    ///
    /// # Safety
    ///
    /// `new_len <= self.capacity()` and every element in `0..new_len` must be
    /// initialized. When shortening the vector, the caller must arrange for
    /// removed elements to be dropped or otherwise handled before calling this
    /// method; when lengthening it, newly included elements must be initialized
    /// first.
    #[inline(always)]
    pub unsafe fn set_len(&mut self, new_len: usize) {
        self.length = LocatedLength::new(new_len, self.length.is_spilled());
    }

    /// Returns the inline capacity for this item type.
    ///
    /// For zero-sized `Item`, returns `usize::MAX`, because the vector can hold
    /// that many items without allocating.
    #[inline]
    pub const fn inline_size() -> usize {
        if size_of::<Item>() == 0 {
            usize::MAX
        } else {
            INLINE
        }
    }

    /// Returns the number of initialized elements in the vector.
    #[inline(always)]
    pub const fn len(&self) -> usize { self.length.len() }

    /// Returns `true` if the vector contains no elements.
    #[must_use]
    #[inline(always)]
    pub const fn is_empty(&self) -> bool { self.len() == 0 }

    /// Returns the number of elements the vector can hold without reallocating.
    ///
    /// For zero-sized items, this is `usize::MAX`.
    #[inline(always)]
    pub const fn capacity(&self) -> usize {
        // SAFETY: the tag tells which member is active
        unsafe { self.raw.capacity(self.length.is_spilled()) }
    }

    /// Returns whether the vector currently stores its elements in a heap
    /// allocation.
    #[inline(always)]
    pub const fn spilled(&self) -> bool { self.length.is_spilled() }

    /// Removes the elements in `range` and returns them as an iterator.
    ///
    /// The remaining elements are shifted when the iterator is dropped. Any
    /// drained elements that have not been yielded are dropped then as well.
    /// If the iterator is forgotten, the vector's length remains at the start
    /// of `range`; the drained items and tail are then leaked.
    ///
    /// # Panics
    ///
    /// Panics if `range` is out of bounds or its start exceeds its end.
    #[track_caller]
    #[inline]
    pub fn drain<R>(&mut self, range: R) -> Drain<'_, Item, INLINE, Heap>
    where R: RangeBounds<usize> {
        let length = self.len();
        let Range {
            start,
            end
        } = Range::new(range, length);

        unsafe {
            // SAFETY: `start <= length`
            self.set_len(start);

            // SAFETY: all the elements in `start..end` are initialized
            let range_slice = from_raw_parts(self.as_ptr().add(start), end - start);

            // SAFETY: all the elements in `end..length` are initialized
            Drain {
                tail_start: end,
                tail_len: length - end,
                iter: range_slice.iter(),
                // Since self is a &mut, passing it to a function would
                // invalidate the slice iterator.
                vec: NonNull::new_unchecked(self)
            }
        }
    }

    /// Creates an iterator which uses a closure to determine if element in the
    /// range should be removed.
    ///
    /// If the closure returns true, then the element is removed and yielded.
    /// If the closure returns false, the element will remain in the vector and
    /// will not be yielded by the iterator.
    ///
    /// Only elements that fall in the provided range are considered for
    /// extraction, but any elements after the range will still have to be
    /// moved if any element has been extracted.
    ///
    /// If the returned `ExtractIf` is not exhausted, e.g. because it is dropped
    /// without iterating or the iteration short-circuits, then the
    /// remaining elements will be retained. Use [`retain`] with a negated
    /// predicate if you do not need the returned iterator.
    ///
    /// [`retain`]: SmallVec::retain
    ///
    /// Using this method is equivalent to the following code:
    /// ```
    /// # use smallvec::SmallVec;
    /// # use std::cmp::min;
    /// # let some_predicate = |x: &mut i32| { *x == 2 || *x == 3 || *x == 6 };
    /// # let mut vec: SmallVec<i32, 8> = SmallVec::from(&[1i32, 2, 3, 4, 5, 6]);
    /// # let range = 1..4;
    /// let mut i = 0;
    /// while i < min(vec.len(), range.end) {
    ///     if some_predicate(&mut vec[i]) {
    ///         let val = vec.remove(i);
    ///         // your code here
    ///     } else {
    ///         i += 1;
    ///     }
    /// }
    ///
    /// # assert_eq!(vec, SmallVec::<i32, 8>::from(&[1i32, 4, 5]));
    /// ```
    ///
    /// But `extract_if` is easier to use. `extract_if` is also more efficient,
    /// because it can backshift the elements of the array in bulk.
    ///
    /// Note that `extract_if` also lets you mutate the elements passed to the
    /// filter closure, regardless of whether you choose to keep or remove
    /// them.
    ///
    /// # Panics
    ///
    /// If `range` is out of bounds.
    ///
    /// # Examples
    ///
    /// Splitting an array into evens and odds, reusing the original allocation:
    ///
    /// ```
    /// # use smallvec::SmallVec;
    /// let mut numbers: SmallVec<i32, 16> =
    ///     SmallVec::from(&[1i32, 2, 3, 4, 5, 6, 8, 9, 11, 13, 14, 15]);
    ///
    /// let evens = numbers
    ///     .extract_if(.., |x| *x % 2 == 0)
    ///     .collect::<SmallVec<i32, 16>>();
    /// let odds = numbers;
    ///
    /// assert_eq!(evens, SmallVec::<i32, 16>::from(&[2i32, 4, 6, 8, 14]));
    /// assert_eq!(
    ///     odds,
    ///     SmallVec::<i32, 16>::from(&[1i32, 3, 5, 9, 11, 13, 15])
    /// );
    /// ```
    ///
    /// Using the range argument to only process a part of the vector:
    ///
    /// ```
    /// # use smallvec::SmallVec;
    /// let mut items: SmallVec<i32, 16> = SmallVec::from(&[0, 0, 0, 0, 0, 0, 0, 1, 2, 1, 2, 1, 2]);
    /// let ones = items
    ///     .extract_if(7.., |x| *x == 1)
    ///     .collect::<SmallVec<i32, 16>>();
    /// assert_eq!(
    ///     items,
    ///     SmallVec::<i32, 16>::from(&[0, 0, 0, 0, 0, 0, 0, 2, 2, 2])
    /// );
    /// assert_eq!(ones.len(), 3);
    /// ```
    #[inline]
    #[track_caller]
    pub fn extract_if<F, R>(&mut self, range: R, filter: F) -> ExtractIf<'_, Item, INLINE, F, Heap>
    where
        F: FnMut(&mut Item) -> bool,
        R: RangeBounds<usize>
    {
        let old_len = self.len();
        let Range {
            start,
            end
        } = Range::new(range, old_len);

        // Guard against us getting leaked (leak amplification)
        unsafe {
            self.set_len(0);
        }

        ExtractIf {
            vec: self,
            idx: start,
            end,
            del: 0,
            old_len,
            pred: filter
        }
    }

    /// Replaces the elements in `range` with items from `replacement` and
    /// returns an iterator over the removed elements.
    ///
    /// Replacement items are inserted when the returned iterator is dropped.
    /// Any removed items not yielded by then are dropped. If the splice is
    /// forgotten, the vector's length remains at the start of `range` and its
    /// removed items and tail are leaked.
    ///
    /// # Panics
    ///
    /// Panics if `range` is out of bounds or its start exceeds its end.
    #[track_caller]
    #[inline]
    pub fn splice<Range: RangeBounds<usize>, Iterable: IntoIterator<Item = Item>>(
        &mut self,
        range: Range,
        replacement: Iterable
    ) -> Splice<'_, Iterable::IntoIter, INLINE, Heap> {
        Splice {
            drain: self.drain(range),
            replacement: replacement.into_iter()
        }
    }

    /// Appends `value` to the end of the vector.
    ///
    /// May allocate if the vector is at capacity.
    #[inline(always)]
    pub fn push(&mut self, value: Item) { _ = self.push_mut(value); }

    /// Appends `value` and returns a mutable reference to the inserted element.
    ///
    /// May allocate if the vector is at capacity.
    #[inline]
    #[must_use]
    pub fn push_mut(&mut self, value: Item) -> &mut Item {
        let (length, spilled) = self.length.parts();
        // SAFETY: the tag tells which member is active
        let base = if length == unsafe { self.raw.capacity(spilled) } {
            self.grow_one();
            self.as_mut_ptr()
        } else {
            // SAFETY: the tag did not change on this path
            unsafe { self.raw.as_mut_ptr(spilled) }
        };

        // SAFETY: `length < capacity` after the reserve,
        //         so the offset stays in bounds of the allocation.
        let pointer = unsafe { base.add(length) };
        // SAFETY: we allocated enough space in case it wasn't enough, so the
        // address is valid for writes.
        unsafe { pointer.write(value) };

        // LEGAL: all elements in `0..length + 1` are initialized.
        {
            // This block is an exact copy of `self.set_len`.
            // We have to do this so that Miri doesn't report a "Stacked
            // Borrows" rule violation. See PR/406

            // SAFETY: we have wrote the value to the address already
            unsafe {
                self.length.add(1);
            }
        }

        // SAFETY: `pointer` is aligned, non-null and points to the element
        // initialized         above; the borrow is tied to `&mut self`,
        // so it is exclusive.
        unsafe { &mut *pointer }
    }

    /// Removes and returns the last element, or `None` if the vector is empty.
    #[inline]
    pub fn pop(&mut self) -> Option<Item> {
        let length = self.len();
        if length == 0 {
            return None;
        }
        let new_len = length - 1;
        // SAFETY: new_len < length since length is non-zero and
        // we are returning ownership of the current value.
        unsafe {
            self.length.sub(1);
        }
        // SAFETY: this element was initialized and we just gave up ownership of
        // it, so we can give it away
        let value = unsafe { self.as_mut_ptr().add(new_len).read() };
        Some(value)
    }

    /// Removes and returns the last element if `predicate` accepts it.
    ///
    /// The predicate may mutate the element. If it returns `false`, the
    /// possibly modified element remains at the end of the vector.
    #[inline]
    pub fn pop_if(&mut self, predicate: impl FnOnce(&mut Item) -> bool) -> Option<Item> {
        let last = self.last_mut()?;
        if predicate(last) { self.pop() } else { None }
    }

    /// Moves all elements from `other` to the end of this vector, leaving
    /// `other` empty.
    ///
    /// May allocate in this vector. The vectors may have different inline
    /// capacities, but must use the same allocator type.
    #[inline]
    pub fn append<const M: usize>(&mut self, other: &mut SmallVec<Item, M, Heap>) {
        // can't overflow since both are smaller than isize::MAX and 2 *
        // isize::MAX < usize::MAX
        let length = self.len();
        let other_len = other.len();
        let total_len = length + other_len;
        if total_len > self.capacity() {
            self.reserve(other_len);
        }

        // SAFETY: see `Self::push`
        let pointer = unsafe { self.as_mut_ptr().add(length) };
        unsafe { other.set_len(0) }
        // SAFETY: we have a mutable reference to each vector and each uniquely
        // owns its memory. so the ranges can't overlap
        unsafe { copy_nonoverlapping(other.as_ptr(), pointer, other_len) };
        unsafe { self.length.add(other_len) }
    }

    /// Sets the capacity to `new_capacity` when it can hold the current length.
    ///
    /// This may grow or shrink the heap allocation, or move the contents back
    /// into inline storage. If `new_capacity` is smaller than the current
    /// length, the vector is left unchanged. Panics or invokes the allocation
    /// error handler if the requested capacity cannot be obtained.
    #[inline]
    #[track_caller]
    pub fn grow(&mut self, new_capacity: usize) {
        if let Err(error) = self.try_grow(new_capacity) {
            error.handle()
        }
    }

    /// Attempts to set the capacity to `new_capacity`.
    ///
    /// This may grow or shrink the heap allocation, or move the contents back
    /// into inline storage. If `new_capacity` is smaller than the current
    /// length, the vector is left unchanged. Returns an error if allocation or
    /// capacity calculation fails.
    pub fn try_grow(&mut self, new_capacity: usize) -> Result<(), SmallVecError> {
        if Self::IS_ZST {
            return Ok(());
        }

        let (length, spilled) = self.length.parts();
        if new_capacity <= length {
            return Ok(());
        }

        if new_capacity > Self::inline_size() {
            // SAFETY: we checked all the preconditions
            let result = unsafe {
                self.raw
                    .try_grow_raw(self.length, new_capacity, &self.allocator)
            };

            if result.is_ok() {
                // SAFETY: the allocation succeeded, so self.raw.heap is now
                // active
                self.length.set_location::<true>();
            }
            result
        } else {
            // new_capacity <= Self::inline_size()
            if spilled {
                unsafe {
                    // SAFETY: heap member is active
                    let pointer = self.raw.heap;

                    // inline member is now active

                    // SAFETY: length <= new_capacity <= Self::inline_size()
                    // so the copy is within bounds of the inline member
                    copy_nonoverlapping(
                        pointer.as_ptr().cast(),
                        self.raw.as_mut_ptr_inline(),
                        length
                    );
                    drop(DeallocateGuard {
                        pointer: pointer.cast(),
                        size_bytes: pointer.len() * size_of::<Item>(),
                        align: align_of::<Item>(),
                        allocator: &self.allocator
                    });
                    self.length.set_location::<false>();
                }
            }
            Ok(())
        }
    }

    /// Reserves capacity for at least `additional` more elements.
    ///
    /// The capacity may grow geometrically and can exceed the requested
    /// minimum. Panics or invokes the allocation error handler if allocation
    /// or capacity calculation fails.
    #[inline]
    #[track_caller]
    pub fn reserve(&mut self, additional: usize) {
        if additional > self.capacity() - self.len() {
            self.reserve_slow(additional);
        }
    }

    /// Out-of-line slow path of [`reserve`](Self::reserve).
    #[cold]
    #[inline(never)]
    #[track_caller]
    fn reserve_slow(&mut self, additional: usize) {
        if let Err(error) = self.try_reserve_impl(additional) {
            error.handle()
        }
    }

    /// Out-of-line growth of the vector by one slot, used by `push`.
    #[cold]
    #[inline(never)]
    #[track_caller]
    fn grow_one(&mut self) { self.reserve_slow(1); }

    /// Attempts to reserve capacity for at least `additional` more elements.
    ///
    /// The capacity may grow geometrically and can exceed the requested
    /// minimum. Returns an error if allocation or capacity calculation fails.
    #[inline]
    pub fn try_reserve(&mut self, additional: usize) -> Result<(), SmallVecError> {
        if additional > self.capacity() - self.len() {
            self.try_reserve_cold(additional)
        } else {
            Ok(())
        }
    }

    #[cold]
    #[inline(never)]
    fn try_reserve_cold(&mut self, additional: usize) -> Result<(), SmallVecError> {
        self.try_reserve_impl(additional)
    }

    #[inline(always)]
    fn try_reserve_impl(&mut self, additional: usize) -> Result<(), SmallVecError> {
        let required = self
            .len()
            .checked_add(additional)
            .ok_or(SmallVecError::CapacityOverflow)?;

        let double_capacity = self.capacity().saturating_mul(2);

        let new_capacity = required
            .max(double_capacity)
            .checked_next_power_of_two()
            .ok_or(SmallVecError::CapacityOverflow)?;

        self.try_grow(new_capacity)
    }

    /// Reserves capacity for at least `additional` more elements without
    /// geometric over-allocation.
    ///
    /// Panics or invokes the allocation error handler if allocation or
    /// capacity calculation fails.
    #[inline]
    #[track_caller]
    pub fn reserve_exact(&mut self, additional: usize) {
        if let Err(error) = self.try_reserve_exact(additional) {
            error.handle()
        }
    }

    /// Attempts to reserve capacity for at least `additional` more elements
    /// without geometric over-allocation.
    ///
    /// Returns an error if allocation or capacity calculation fails.
    #[inline]
    pub fn try_reserve_exact(&mut self, additional: usize) -> Result<(), SmallVecError> {
        if additional > self.capacity() - self.len() {
            let new_capacity = self
                .len()
                .checked_add(additional)
                .ok_or(SmallVecError::CapacityOverflow)?;
            self.try_grow(new_capacity)
        } else {
            Ok(())
        }
    }

    /// Shrinks the capacity as much as possible while retaining all elements.
    ///
    /// If the contents fit inline, the heap allocation is released. Otherwise,
    /// a spilled vector's capacity is reduced to its length. Panics or invokes
    /// the allocation error handler if the allocator cannot shrink the buffer.
    #[inline]
    pub fn shrink_to_fit(&mut self) {
        let (length, spilled) = self.length.parts();
        if !spilled {
            return;
        }
        if length <= Self::inline_size() {
            // SAFETY: spilled is true, so the heap member is active
            unsafe {
                let pointer = self.raw.heap;
                copy_nonoverlapping(
                    pointer.as_ptr().cast(),
                    self.raw.as_mut_ptr_inline(),
                    length
                );
                self.length.set_location::<false>();
                Allocator::deallocate(
                    &self.allocator,
                    pointer.cast(),
                    Layout::from_size_align_unchecked(
                        pointer.len() * size_of::<Item>(),
                        align_of::<Item>()
                    )
                );
            }
        } else if length < self.capacity() {
            // SAFETY: length > Self::inline_size() >= 0
            // so new capacity is non zero, it is equal to the length
            // Item can't be a ZST because SmallVec<ZST, INLINE, Global> is
            // never spilled.
            unsafe {
                self.raw
                    .try_grow_raw(self.length, length, &self.allocator)
                    .unwrap_or_else(SmallVecError::handle)
            };
        }
    }

    /// Shrinks the capacity to at least `min_capacity` and at least the current
    /// length.
    ///
    /// If the resulting contents fit inline, the heap allocation is released.
    /// Panics or invokes the allocation error handler if shrinking the heap
    /// allocation fails.
    #[inline]
    pub fn shrink_to(&mut self, min_capacity: usize) {
        let (length, spilled) = self.length.parts();
        if !spilled {
            return;
        }
        // SAFETY: the vector is spilled, so the heap member is active
        let capacity = unsafe { self.raw.heap.len() };
        if capacity > min_capacity {
            let target = length.max(min_capacity);
            if target <= Self::inline_size() {
                // SAFETY: spilled is true, so the heap member is active
                unsafe {
                    let pointer = self.raw.heap;
                    copy_nonoverlapping(
                        pointer.as_ptr().cast(),
                        self.raw.as_mut_ptr_inline(),
                        length
                    );
                    self.length.set_location::<false>();
                    Allocator::deallocate(
                        &self.allocator,
                        pointer.cast(),
                        Layout::from_size_align_unchecked(
                            pointer.len() * size_of::<Item>(),
                            align_of::<Item>()
                        )
                    );
                }
            } else if target < capacity {
                // SAFETY: target > Self::inline_size() >= 0
                // so new capacity is non zero, it is equal to the length
                // Item can't be a ZST because SmallVec<ZST, INLINE, Global> is
                // never spilled.
                unsafe {
                    self.raw
                        .try_grow_raw(self.length, target, &self.allocator)
                        .unwrap_or_else(SmallVecError::handle)
                };
            }
        }
    }

    /// Shortens the vector to `length`, dropping any removed elements.
    ///
    /// Does nothing if `length` is greater than or equal to the current length.
    #[inline]
    pub fn truncate(&mut self, length: usize) {
        let old_len = self.len();
        if length < old_len {
            // SAFETY: we set `length` to a smaller value
            // then we drop the previously initialized elements
            unsafe {
                self.set_len(length);
                slice_from_raw_parts_mut(self.as_mut_ptr().add(length), old_len - length)
                    .drop_in_place();
            }
        }
    }

    /// Removes the element at `index` and replaces it with the last element.
    ///
    /// The order of elements is not preserved.
    ///
    /// # Panics
    ///
    /// Panics if `index >= len()`.
    #[inline]
    #[track_caller]
    pub fn swap_remove(&mut self, index: usize) -> Item {
        #[cold]
        #[inline(never)]
        #[track_caller]
        fn assert_failed(index: usize, length: usize) -> ! {
            panic!("swap_remove index (is {index}) should be < length (is {length})");
        }

        let length = self.len();
        if index >= length {
            assert_failed(index, length);
        }
        // This can't overflow since `length > index >= 0`
        let new_len = length - 1;
        unsafe {
            // We replace self[index] with the last element. Note that if the
            // bounds check above succeeds there must be a last element (which
            // can be self[index] itself).
            let value = self.as_ptr().add(index).read();
            let base_ptr = self.as_mut_ptr();
            copy(base_ptr.add(new_len), base_ptr.add(index), 1);
            self.length.sub(1);
            value
        }
    }

    /// Removes all elements from the vector while retaining its capacity.
    #[inline]
    pub fn clear(&mut self) {
        // SAFETY: we set `length` to a smaller value
        // then we drop the previously initialized elements
        unsafe {
            let old_len = self.len();
            self.set_len(0);
            slice_from_raw_parts_mut(self.as_mut_ptr(), old_len).drop_in_place();
        }
    }

    /// Removes and returns the element at `index`, shifting later elements
    /// down to preserve their order.
    ///
    /// # Panics
    ///
    /// Panics if `index >= len()`.
    #[inline]
    #[track_caller]
    pub fn remove(&mut self, index: usize) -> Item {
        #[cold]
        #[inline(never)]
        #[track_caller]
        fn assert_failed(index: usize, length: usize) -> ! {
            panic!("removal index (is {index}) should be < length (is {length})");
        }

        let length = self.len();
        if index >= length {
            assert_failed(index, length);
        }
        let new_len = length - 1;
        unsafe {
            // SAFETY: new_len < length
            self.length.sub(1);
            let pointer = self.as_mut_ptr();
            let ith = pointer.add(index);
            // This item is initialized since index < length
            let ith_item = ith.read();
            copy(ith.add(1), ith, new_len - index);
            ith_item
        }
    }

    /// Inserts `value` at `index`, shifting later elements to the right.
    ///
    /// # Panics
    ///
    /// Panics if `index > len()`.
    #[inline(always)]
    #[track_caller]
    pub fn insert(&mut self, index: usize, value: Item) { _ = self.insert_mut(index, value); }

    /// Inserts `value` at `index` and returns a mutable reference to it.
    ///
    /// Elements at and after `index` are shifted to the right. May allocate if
    /// the vector is at capacity.
    ///
    /// # Panics
    ///
    /// Panics if `index > len()`.
    #[inline]
    #[must_use]
    #[track_caller]
    pub fn insert_mut(&mut self, index: usize, value: Item) -> &mut Item {
        #[cold]
        #[inline(never)]
        #[track_caller]
        fn assert_failed(index: usize, length: usize) -> ! {
            panic!("insertion index (is {index}) should be <= length (is {length})");
        }

        let length = self.len();
        if index > length {
            assert_failed(index, length);
        }
        self.reserve(1);

        // SAFETY: `index <= length <= capacity`,
        //         so the offset stays in bounds of the allocation.
        let pointer = unsafe { self.as_mut_ptr().add(index) };

        if index < length {
            // SAFETY: `reserve(1)` guarantees capacity for `length + 1`
            // elements,         so shifting `length - index`
            // elements one slot up stays in bounds.         Source
            // and destination overlap, hence `copy` instead of
            // `copy_nonoverlapping`.
            unsafe { copy(pointer, pointer.add(1), length - index) };
        }

        // SAFETY: the slot at `index` is free and properly aligned for `Item`.
        unsafe { pointer.write(value) };

        // LEGAL: all elements in `0..length + 1` are initialized.
        {
            // This block is an exact copy of `self.set_len`.
            // We have to do this so that Miri doesn't report a "Stacked
            // Borrows" rule violation. See PR/406

            // SAFETY: we have wrote the value to the address already
            unsafe {
                self.length.add(1);
            }
        }

        // SAFETY: `pointer` is aligned, non-null and points to the element
        // initialized         above; the borrow is tied to `&mut self`,
        // so it is exclusive.
        unsafe { &mut *pointer }
    }

    #[inline(always)]
    /// Returns the vector contents as a slice.
    pub fn as_slice(&self) -> &[Item] { self.as_ref() }

    #[inline(always)]
    /// Returns the vector contents as a mutable slice.
    pub fn as_mut_slice(&mut self) -> &mut [Item] { self.as_mut() }

    /// Returns a pointer to the vector's element buffer.
    ///
    /// The pointer is non-null and aligned, including for an empty vector. It
    /// points to the initialized elements in `0..len()` while the vector is
    /// alive and its allocation remains in place. It may be dangling when the
    /// vector has no allocation. Callers must uphold the usual raw-pointer
    /// aliasing rules when dereferencing it.
    #[inline(always)]
    pub const fn as_ptr(&self) -> *const Item {
        // SAFETY: the tag tells which member is active
        unsafe { self.raw.as_ptr(self.length.is_spilled()) }
    }

    /// Returns a mutable pointer to the vector's element buffer.
    ///
    /// The pointer is non-null and aligned, including for an empty vector. It
    /// is valid for accesses within the allocated capacity while the vector
    /// remains alive and its allocation remains in place. Only the elements in
    /// `0..len()` are initialized; use
    /// [`spare_capacity_mut`](Self::spare_capacity_mut) to initialize
    /// additional slots before increasing the length. Callers must uphold the
    /// usual raw-pointer aliasing rules when dereferencing it.
    #[inline(always)]
    pub const fn as_mut_ptr(&mut self) -> *mut Item {
        // SAFETY: see above
        unsafe { self.raw.as_mut_ptr(self.length.is_spilled()) }
    }

    #[inline(always)]
    /// Converts the vector into a standard vector using the same allocator.
    pub fn into_vec(self) -> Vec<Item, Heap> { self.into() }

    #[inline(always)]
    /// Converts the vector into a boxed slice using the same allocator.
    pub fn into_boxed_slice(self) -> Box<[Item], Heap> { self.into() }

    #[inline]
    /// Converts to an array if the vector contains exactly `INLINE` elements.
    ///
    /// Returns the original vector if its length differs from `INLINE`.
    pub fn into_inner(self) -> Result<[Item; INLINE], Self> {
        if self.len() != INLINE {
            Err(self)
        } else {
            // when `this` is dropped, the buffer is deallocated if it is
            // spilled.
            let mut this = self;
            // SAFETY: we release ownership of the elements we hold
            unsafe {
                this.set_len(0);
            }
            let pointer = this.as_ptr() as *const [Item; INLINE];
            // SAFETY: these elements are initialized since the length was
            // `INLINE`
            unsafe { Ok(pointer.read()) }
        }
    }

    /// Retains only the elements for which `f` returns `true`.
    ///
    /// The predicate receives shared references and is called in order.
    #[inline(always)]
    pub fn retain<F: FnMut(&Item) -> bool>(&mut self, mut f: F) { self.retain_mut(|elem| f(elem)) }

    /// Retains only the elements for which `f` returns `true`.
    ///
    /// The predicate receives mutable references and is called in order. If it
    /// panics, the vector remains valid and elements already rejected by the
    /// predicate are removed.
    #[inline]
    pub fn retain_mut<F: FnMut(&mut Item) -> bool>(&mut self, mut f: F) {
        let original_len = self.len();

        if original_len == 0 {
            // Empty case: explicit return allows better optimization, vs
            // letting compiler infer it
            return;
        }

        let mut read = 0;
        loop {
            // SAFETY: read < original_len
            let cur = unsafe { self.get_unchecked_mut(read) };
            if !f(cur) {
                break;
            }
            read += 1;
            if read == original_len {
                // All elements are kept, return early.
                return;
            }
        }

        // Critical section starts here and at least one element is going to be
        // removed. Advance `g.read` early to avoid double drop if
        // `drop_in_place` panicked.
        let mut g = RetainGuard {
            v: self,
            read: read + 1,
            write: read,
            original_len
        };
        // SAFETY: previous `read` is always less than original_len.
        unsafe { drop_in_place(g.v.as_mut_ptr().add(read)) }

        let pointer = g.v.as_mut_ptr();
        while g.read < g.original_len {
            // SAFETY: `read` is always less than original_len.
            let cur = unsafe { &mut *pointer.add(g.read) };
            if !f(cur) {
                // Advance `read` early to avoid double drop if `drop_in_place`
                // panicked.
                g.read += 1;
                // SAFETY: We never touch this element again after dropped.
                unsafe { drop_in_place(cur) };
            } else {
                // SAFETY: `read` > `write`, so the slots don't overlap.
                // We use copy for move, and never touch the source element
                // again.
                unsafe {
                    let hole = pointer.add(g.write);
                    copy_nonoverlapping(cur, hole, 1);
                }
                g.write += 1;
                g.read += 1;
            }
        }

        // We are leaving the critical section and no panic happened,
        // Commit the length change and defuse the guard.
        // SAFETY: `write` is always less than or equal to original_len.
        unsafe { g.v.set_len(g.write) };
        _ = ManuallyDrop::new(g);
    }

    /// Removes consecutive duplicate elements, keeping the first of each run.
    #[inline(always)]
    pub fn dedup(&mut self)
    where Item: PartialEq {
        self.dedup_by(|a, b| a == b);
    }

    /// Removes consecutive elements with equal keys, keeping the first of each
    /// run.
    ///
    /// The key function may mutate each element it receives.
    #[inline(always)]
    pub fn dedup_by_key<F, K>(&mut self, mut key: F)
    where
        F: FnMut(&mut Item) -> K,
        K: PartialEq<K>
    {
        self.dedup_by(|a, b| key(a) == key(b));
    }

    /// Removes consecutive elements for which `same_bucket` returns `true`,
    /// keeping the first element in each run.
    ///
    /// The closure receives the later element first and the previous retained
    /// element second. It may mutate both elements.
    #[inline]
    pub fn dedup_by<F>(&mut self, mut same_bucket: F)
    where F: FnMut(&mut Item, &mut Item) -> bool {
        // See the implementation of Vec::dedup_by in the
        // standard library for an explanation of this algorithm.
        let length = self.len();
        if length <= 1 {
            return;
        }

        let pointer = self.as_mut_ptr();
        let mut w: usize = 1;

        unsafe {
            for r in 1..length {
                let p_r = pointer.add(r);
                let p_wm1 = pointer.add(w - 1);
                if !same_bucket(&mut *p_r, &mut *p_wm1) {
                    if r != w {
                        let p_w = p_wm1.add(1);
                        swap(p_r, p_w);
                    }
                    w += 1;
                }
            }
        }

        self.truncate(w);
    }

    /// Resizes the vector to `new_len`, using `f` to create each new element.
    ///
    /// If shrinking, removed elements are dropped. If growing, `f` is called
    /// once per new element and the vector may allocate.
    #[inline]
    pub fn resize_with<F>(&mut self, new_len: usize, f: F)
    where F: FnMut() -> Item {
        let old_len = self.len();
        if old_len < new_len {
            let count = new_len - old_len;
            self.reserve(count);
            let mut f = f;
            // SAFETY: `reserve` guarantees room for `count` more elements; the
            // guard commits the length even if `f` panics.
            unsafe {
                let (_, spilled) = self.length.parts();
                let pointer = self.raw.as_mut_ptr(spilled);
                let mut guard = SetLenOnDrop::new(&mut self.length);
                for _ in 0..count {
                    pointer.add(guard.len).write(f());
                    guard.len += 1;
                }
            }
        } else if old_len > new_len {
            self.truncate(new_len);
        }
    }

    /// Leaks a spilled vector and returns its contents as a mutable slice.
    ///
    /// The allocation and its elements are intentionally never freed. This
    /// operation panics if the vector is still inline, since returning a slice
    /// into the consumed stack value would be invalid.
    #[track_caller]
    #[inline]
    pub fn leak<'valid>(self) -> &'valid mut [Item]
    where Heap: Outlives<'valid> {
        let (length, spilled) = self.length.parts();
        if !spilled {
            panic!(
                "SmallVec::leak() called on inline (stack) SmallVec, which cannot be safely leaked"
            );
        }
        let mut me = ManuallyDrop::new(self);
        unsafe { from_raw_parts_mut(me.raw.as_mut_ptr(true), length) }
    }

    /// Returns the remaining spare capacity of the vector as a slice of
    /// `MaybeUninit<Item>`.
    ///
    /// The returned slice can be used to fill the vector with data (e.g. by
    /// reading from a file) before marking the data as initialized using the
    /// [`set_len`](Self::set_len) method.
    /// Returns the uninitialized portion of the vector's allocated storage.
    ///
    /// Write values into this slice, then use [`set_len`](Self::set_len) to
    /// include the initialized prefix in the vector. The slice begins at the
    /// current length and extends to `capacity()`.
    #[inline]
    pub fn spare_capacity_mut(&mut self) -> &mut [MaybeUninit<Item>] {
        let (length, spilled) = self.length.parts();
        unsafe {
            let capacity = self.raw.capacity(spilled);
            from_raw_parts_mut(
                self.raw.as_mut_ptr(spilled).add(length) as *mut MaybeUninit<Item>,
                capacity - length
            )
        }
    }

    #[inline]
    /// Appends a copy of every element in `other` to the vector.
    ///
    /// May allocate if the current capacity is insufficient.
    #[track_caller]
    pub fn extend_from_slice_copy(&mut self, other: &[Item])
    where Item: Copy {
        let length = other.len();
        let source = other.as_ptr();

        let l = self.len();
        self.reserve(length);

        // SAFETY: Additional memory has been reserved,
        // therefore the pointer access is valid.
        unsafe {
            let destination = self.as_mut_ptr().add(l);
            copy_nonoverlapping(source, destination, length);
            self.length.add(length);
        }
    }

    /// Appends a copy of the selected range of this vector to its end.
    ///
    /// The source range is interpreted against the vector's length before any
    /// elements are appended. May allocate if the current capacity is
    /// insufficient.
    ///
    /// # Panics
    ///
    /// Panics if `source` is out of bounds or its start exceeds its end.
    #[track_caller]
    #[inline]
    pub fn extend_from_within_copy<R>(&mut self, source: R)
    where
        R: RangeBounds<usize>,
        Item: Copy
    {
        let source = Range::new(source, self.len());
        let Range {
            start,
            end
        } = source;
        let length = end - start;
        self.reserve(length);

        // SAFETY: The call to `reserve` ensures that the capacity is large
        // enough. The range is within bounds through the use of
        // `core::slice::range`.
        unsafe {
            let l = self.len();
            let pointer = self.as_mut_ptr();
            copy_nonoverlapping(pointer.add(start), pointer.add(l), length);
            self.length.add(length);
        }
    }

    /// Inserts copies of `other` at `index`, shifting existing elements to the
    /// right.
    ///
    /// # Panics
    ///
    /// Panics if `index > len()`.
    #[track_caller]
    #[inline]
    pub fn insert_from_slice_copy(&mut self, index: usize, other: &[Item])
    where Item: Copy {
        let l = self.len();
        let length = other.len();
        assert!(index <= l);
        self.reserve(length);
        unsafe {
            let base_ptr = self.as_mut_ptr();
            let ith_ptr = base_ptr.add(index);
            let shifted_ptr = base_ptr.add(index + length);
            // elements at `index + other_len..length + other_len` are now
            // initialized
            copy(ith_ptr, shifted_ptr, l - index);
            // elements at `index..index + other_len` are now initialized
            copy_nonoverlapping(other.as_ptr(), ith_ptr, length);

            // SAFETY: all the elements are initialized
            self.length.add(length);
        }
    }

    /// Creates an empty vector that uses `allocator` if it spills.
    #[inline]
    pub const fn new_in(allocator: Heap) -> SmallVec<Item, INLINE, Heap> {
        Self {
            length: LocatedLength::new(0, false),
            raw: RawSmallVec::new(),
            allocator
        }
    }

    /// Tries to create a vector with at least `capacity` slots using
    /// `allocator` for heap storage.
    ///
    /// Capacity up to `INLINE` is provided inline without allocating. Returns
    /// an error if the requested capacity cannot be represented or allocated.
    pub fn try_with_capacity_in(capacity: usize, allocator: Heap) -> Result<Self, SmallVecError> {
        let mut this = Self::new_in(allocator);
        if capacity > Self::inline_size() && !Self::IS_ZST {
            // SAFETY: we checked all the preconditions
            unsafe {
                this.raw
                    .try_grow_raw(LocatedLength::new(0, false), capacity, &this.allocator)
            }?;

            // SAFETY: the allocation succeeded, so self.raw.heap is now active
            this.length.set_location::<true>();
        }
        Ok(this)
    }

    /// Creates a vector with at least `capacity` slots using `allocator` for
    /// heap storage.
    ///
    /// Capacity up to `INLINE` is provided inline. Panics or invokes the
    /// allocation error handler if the requested capacity cannot be obtained.
    #[track_caller]
    #[inline]
    pub fn with_capacity_in(capacity: usize, allocator: Heap) -> Self {
        match Self::try_with_capacity_in(capacity, allocator) {
            Ok(vec) => vec,
            Err(error) => error.handle()
        }
    }

    #[inline(always)]
    #[must_use = "dropping the parts leaks the elements and the heap buffer"]
    #[cfg(feature = "internals")]
    #[deprecated(
        since = "2.0.0-beta.4",
        note = "use `Into::<(LocatedLength<Item>, RawSmallVec<Item, INLINE>, Heap)>::into` instead"
    )]
    /// Decomposes the vector into its representation and allocator.
    ///
    /// Deprecated low-level API. Dropping the returned parts leaks the
    /// elements and any heap allocation; reconstruct them with
    /// [`parts_in`](Self::parts_in).
    pub fn into_parts_with_allocator(
        self
    ) -> (LocatedLength<Item>, RawSmallVec<Item, INLINE>, Heap) {
        self.into()
    }

    /// Rebuilds a vector from raw parts and its allocator.
    ///
    /// # Safety
    ///
    /// Same contract as [`SmallVec::parts`], except that a heap buffer
    /// must have been allocated by `allocator` (or an equivalent one).
    #[inline]
    #[cfg(feature = "internals")]
    pub unsafe fn parts_in(
        length: LocatedLength<Item>,
        raw: RawSmallVec<Item, INLINE>,
        allocator: Heap
    ) -> Self {
        Self {
            length,
            raw,
            allocator
        }
    }
}

impl<Item: Clone, const INLINE: usize, Heap: Allocator> SmallVec<Item, INLINE, Heap> {
    /// Resizes the vector to `length`, cloning `value` to create new elements.
    ///
    /// If shrinking, removed elements are dropped. If growing, `value` is
    /// cloned for all but the final new slot, which takes ownership of `value`.
    /// The vector may allocate when it grows.
    #[inline]
    pub fn resize(&mut self, length: usize, value: Item) {
        let old_len = self.len();
        if length > old_len {
            self.extend_with(length - old_len, value);
        } else {
            self.truncate(length);
        }
    }

    /// Appends `count` elements: `count - 1` clones of `value`, then `value`
    /// itself. Like `Vec::extend_with`.
    fn extend_with(&mut self, count: usize, value: Item) {
        self.reserve(count);
        // SAFETY: `reserve` guarantees room for `count` more elements; the
        // guard commits the length even if `clone` panics.
        unsafe {
            let (_, spilled) = self.length.parts();
            let pointer = self.raw.as_mut_ptr(spilled);
            let mut guard = SetLenOnDrop::new(&mut self.length);
            for _ in 1..count {
                pointer.add(guard.len).write(value.clone());
                guard.len += 1;
            }
            if count > 0 {
                pointer.add(guard.len).write(value);
                guard.len += 1;
            }
        }
    }

    #[inline(always)]
    #[deprecated(since = "2.0.0-beta.3", note = "use `Extend::<&Item>::extend` instead")]
    /// Appends a copy of each item in `other`.
    ///
    /// Deprecated alias for extending from `other.iter()`.
    pub fn extend_from_slice(&mut self, other: &[Item]) { self.extend_from_slice_cloned(other) }

    /// Appends clones of the selected range of this vector to its end.
    ///
    /// The source range is interpreted against the vector's length before any
    /// elements are appended. May allocate if the current capacity is
    /// insufficient.
    ///
    /// # Panics
    ///
    /// Panics if `source` is out of bounds or its start exceeds its end.
    #[track_caller]
    #[inline]
    pub fn extend_from_within<R>(&mut self, source: R)
    where R: RangeBounds<usize> {
        let source = Range::new(source, self.len());
        self.reserve(source.len());

        // SAFETY: The call to `reserve` ensures that the capacity is large
        // enough. The range is within bounds through the use of
        // `core::slice::range`.
        unsafe {
            self.extend_from_within_fallback(source);
        }
    }
}

impl<Item, const INLINE: usize, Heap: Allocator + Clone> SmallVec<Item, INLINE, Heap> {
    /// Splits the collection into two at the given index.
    ///
    /// Returns a new vector containing the elements in the range `[at,
    /// length)`. The allocator is cloned for the returned vector. After the
    /// call, the original vector contains the elements `[0, at)` with its
    /// previous capacity unchanged.
    ///
    /// - If you want to take ownership of the entire contents and capacity of
    ///   the vector, see [`core::mem::take`] or [`core::mem::replace`].
    /// - If you don't need the returned vector at all, see
    ///   [`SmallVec::truncate`].
    /// - If you want to take ownership of an arbitrary subslice, or you don't
    ///   necessarily want to store the removed items in a vector, see
    ///   [`SmallVec::drain`].
    ///
    /// # Panics
    ///
    /// Panics if `at > length`.
    #[inline]
    #[track_caller]
    pub fn split_off(&mut self, at: usize) -> Self {
        let length = self.len();
        assert!(at <= length);

        let other_len = length - at;
        let mut other = Self::with_capacity_in(other_len, self.allocator.clone());

        // Unsafely `set_len` and copy items to `other`.
        unsafe {
            self.set_len(at);
            other.set_len(other_len);

            copy_nonoverlapping(self.as_ptr().add(at), other.as_mut_ptr(), other_len);
        }
        other
    }
}

#[cfg_attr(feature = "nightly", prepend(unsafe))]
impl<#[cfg_attr(feature = "nightly", may_dangle)] Item, const INLINE: usize, Heap: Allocator> Drop
    for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn drop(&mut self) {
        let (length, spilled) = self.length.parts();
        // SAFETY: the tag tells which member is active
        let pointer = unsafe { self.raw.as_mut_ptr(spilled) };
        // SAFETY: see above
        unsafe {
            let _drop_dealloc = if spilled {
                let capacity = self.raw.heap.len();
                Some(DeallocateGuard {
                    pointer: NonNull::new_unchecked(pointer as *mut u8),
                    size_bytes: capacity * size_of::<Item>(),
                    align: align_of::<Item>(),
                    allocator: &self.allocator
                })
            } else {
                None
            };
            slice_from_raw_parts_mut(pointer, length).drop_in_place();
        }
    }
}

/// This function is used in the [`smallvec`] macro.
/// It is recommended to use the macro instead of using this function.
#[doc(hidden)]
#[track_caller]
#[inline]
pub fn from_elem<Item: Clone, const INLINE: usize>(
    elem: Item,
    n: usize
) -> SmallVec<Item, INLINE, Global> {
    if n > SmallVec::<Item, INLINE>::inline_size() {
        // Standard Rust vectors are already specialized.
        vec![elem; n].into()
    } else {
        unsafe { SmallVec::<Item, INLINE>::from_elem_fallback(elem, n) }
    }
}

/// Fallback functions for various specialized methods. These are kept in
/// a separate implementation block for easy access whenever specialization is
/// disabled.
impl<Item, const INLINE: usize> SmallVec<Item, INLINE, Global> {
    /// Creates a `Smallvec` value where `elem` is repeated `n` times.
    /// This will use the inline storage, not the heap.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `n <= Self::inline_size()`.
    unsafe fn from_elem_fallback(elem: Item, n: usize) -> Self
    where Item: Clone {
        let mut result = Self::new();

        if n > 0 {
            let pointer = result.raw.as_mut_ptr_inline();
            let mut guard = DropGuard {
                pointer,
                length: 0
            };

            // SAFETY: The caller ensures that the first `n`
            // is smaller than the inline size.
            unsafe {
                for i in 0..(n - 1) {
                    pointer.add(i).write(elem.clone());
                    guard.length += 1;
                }
                _ = ManuallyDrop::new(guard);
                pointer.add(n - 1).write(elem);
            }
        }

        // SAFETY: The first `n` elements of the vector
        // have been initialized in the loop above.
        unsafe {
            result.set_len(n);
        }

        result
    }

    fn from_iter_fallback<I>(iter: I) -> Self
    where I: Iterator<Item = Item> {
        let (size, _) = iter.size_hint();
        let mut v = Self::with_capacity(size);
        v.extend_fallback(iter);
        v
    }

    /// Creates a `SmallVec` value based on the contents of `slice`.
    /// This will use the inline storage, not the heap.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `slice.len() <= Self::inline_size()`.
    unsafe fn from_slice_fallback(slice: &[Item]) -> Self
    where Item: Clone {
        let mut v = Self::new();

        let source = slice.as_ptr();
        let length = slice.len();
        let destination = v.as_mut_ptr();

        // SAFETY: The caller ensures that the slice length is smaller
        // than or equal to the inline length.
        unsafe {
            let mut guard = DropGuard {
                pointer: destination,
                length: 0
            };
            for i in 0..length {
                let val = (*source.add(i)).clone();
                destination.add(i).write(val);
                guard.length += 1;
            }
            _ = ManuallyDrop::new(guard);
        }

        // SAFETY: The elements were initialized in the loop above.
        unsafe {
            v.set_len(length);
        }

        v
    }
}

impl<Item, const INLINE: usize, Heap: Allocator> SmallVec<Item, INLINE, Heap> {
    fn extend_fallback<I>(&mut self, iter: I)
    where I: IntoIterator<Item = Item> {
        let mut iterator = iter.into_iter();
        let (lower, _) = iterator.size_hint();
        self.reserve(lower);

        if self.fill_spare_capacity(&mut iterator)
            && let Some(element) = iterator.next()
        {
            // Slow path: the iterator yielded more than its lower size bound.
            self.extend_after_growth(element, iterator);
        }
    }

    /// Fills the spare capacity from `iterator`, keeping the length and the
    /// base pointer in registers. The guard commits the length even if
    /// `next()` panics. Returns `false` when the iterator is exhausted.
    #[inline(always)]
    fn fill_spare_capacity<I>(&mut self, iterator: &mut I) -> bool
    where I: Iterator<Item = Item> {
        let (_, spilled) = self.length.parts();
        // SAFETY: the tag tells which member is active, and it cannot
        // change while the guard below is alive.
        let capacity = unsafe { self.raw.capacity(spilled) };
        let pointer = unsafe { self.raw.as_mut_ptr(spilled) };
        let mut guard = SetLenOnDrop::new(&mut self.length);
        while guard.len < capacity {
            match iterator.next() {
                Some(element) => {
                    // SAFETY: `guard.len < capacity`, and the slot is
                    // uninitialized.
                    unsafe { pointer.add(guard.len).write(element) };
                    guard.len += 1;
                }
                None => return false
            }
        }
        true
    }

    /// Pushes each element that does not fit, then fills the grown buffer
    /// again without a capacity check per element.
    #[inline(never)]
    fn extend_after_growth<I>(&mut self, mut element: Item, mut iterator: I)
    where I: Iterator<Item = Item> {
        loop {
            self.push(element);
            if !self.fill_spare_capacity(&mut iterator) {
                return;
            }
            match iterator.next() {
                Some(next) => element = next,
                None => return
            }
        }
    }

    /// Main worker for [`extend_from_within`].
    ///
    /// # Safety
    ///
    /// * The length of the vector is larger than or equal to `source.len()`.
    /// * The spare capacity of the vector is larger than or equal to
    ///   `source.len()`.
    ///
    /// [`extend_from_within`]: SmallVec::extend_from_within
    unsafe fn extend_from_within_fallback(&mut self, source: Range<usize>)
    where Item: Clone {
        let old_len = self.len();

        let start = source.start;
        let length = source.len();

        // SAFETY: The caller ensures that the vector has spare capacity
        // for at least `source.len()` elements. This implies that the loop
        // operates on valid memory.
        unsafe {
            let pointer = self.as_mut_ptr();
            let destination = pointer.add(old_len);
            let source = pointer.add(start);

            let mut guard = DropGuard {
                pointer: destination,
                length: 0
            };
            for i in 0..length {
                let val = (*source.add(i)).clone();
                destination.add(i).write(val);
                guard.length += 1;
            }
            _ = ManuallyDrop::new(guard);
        }

        // SAFETY: The elements were initialized in the loop above.
        unsafe {
            self.length.add(length);
        }
    }

    /// Appends clones of every element of `source`, reserving once up front.
    ///
    /// The loop has a simple counted shape, so for `Copy`-like items the
    /// optimizer turns it into a single `memcpy`.
    fn extend_from_slice_cloned(&mut self, source: &[Item])
    where Item: Clone {
        let count = source.len();
        if count == 0 {
            return;
        }
        self.reserve(count);
        // SAFETY: `reserve` guarantees room for `count` more elements.
        unsafe {
            let destination = self.as_mut_ptr().add(self.len());
            let mut guard = DropGuard {
                pointer: destination,
                length: 0
            };
            for i in 0..count {
                destination.add(i).write(source.get_unchecked(i).clone());
                guard.length += 1;
            }
            _ = ManuallyDrop::new(guard);
            self.length.add(count);
        }
    }

    fn clone_from_fallback(&mut self, source: &[Item])
    where Item: Clone {
        // Inspired from `impl Clone for Vec`.

        // Drop anything that will not be overwritten.
        self.truncate(source.len());

        // SAFETY: self.length <= other.length due to the truncate above, so the
        // slices here are always in-bounds.
        let (init, tail) = unsafe { source.split_at_unchecked(self.len()) };

        // Reuse the contained values' allocations/resources.
        self.clone_from_slice(init);
        self.extend_from_slice_cloned(tail);
    }
}

impl<Item: Clone, const INLINE: usize, Heap: Allocator + Clone> Clone
    for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn clone(&self) -> SmallVec<Item, INLINE, Heap> {
        let mut vec = SmallVec {
            length: LocatedLength::new(0, false),
            raw: RawSmallVec::new(),
            allocator: self.allocator.clone()
        };

        vec.extend_from_slice_cloned(self.as_ref());

        vec
    }

    #[inline(always)]
    fn clone_from(&mut self, source: &Self) { self.clone_from_fallback(source); }
}

impl<Item, const INLINE: usize, Heap: Allocator> Extend<Item> for SmallVec<Item, INLINE, Heap> {
    #[inline(always)]
    fn extend<I: IntoIterator<Item = Item>>(&mut self, iter: I) { self.extend_fallback(iter); }
}

impl<'valid, Item: Clone + 'valid, const INLINE: usize, Heap: Allocator> Extend<&'valid Item>
    for SmallVec<Item, INLINE, Heap>
{
    #[inline(always)]
    fn extend<I: IntoIterator<Item = &'valid Item>>(&mut self, iter: I) {
        self.extend_fallback(iter.into_iter().cloned());
    }
}

impl<Item, const INLINE: usize> FromIterator<Item> for SmallVec<Item, INLINE, Global> {
    #[inline(always)]
    fn from_iter<I: IntoIterator<Item = Item>>(iter: I) -> Self {
        Self::from_iter_fallback(iter.into_iter())
    }
}

impl<'valid, Item, const INLINE: usize, Heap: Allocator> IntoIterator
    for &'valid SmallVec<Item, INLINE, Heap>
{
    type IntoIter = Iter<'valid, Item>;
    type Item = &'valid Item;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}

impl<'valid, Item, const INLINE: usize, Heap: Allocator> IntoIterator
    for &'valid mut SmallVec<Item, INLINE, Heap>
{
    type IntoIter = IterMut<'valid, Item>;
    type Item = &'valid mut Item;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.iter_mut() }
}

impl<Item: Hash, const INLINE: usize, Heap: Allocator> Hash for SmallVec<Item, INLINE, Heap> {
    fn hash<H: Hasher>(&self, state: &mut H) { self.as_ref().hash(state) }
}

impl<Item: Debug, const INLINE: usize, Heap: Allocator> Debug for SmallVec<Item, INLINE, Heap> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Formatted {
        f.debug_list().entries(self.iter()).finish()
    }
}

#[cfg(feature = "zeroize")]
impl<Item: Zeroize, const INLINE: usize, Heap: Allocator> Zeroize for SmallVec<Item, INLINE, Heap> {
    #[inline]
    fn zeroize(&mut self) {
        self.iter_mut().for_each(Zeroize::zeroize);
        self.clear();
        // SAFETY: we create the uninitialized slice after dropping the elements
        // to zero them out. if it was on the heap, we also zero the inline
        // contents and rewrite the heap pointer
        unsafe {
            slice_from_raw_parts_mut(
                self.as_mut_ptr().cast::<MaybeUninit<Item>>(),
                self.capacity()
            )
            .as_mut_unchecked()
            .zeroize();
            if self.spilled() {
                let heap = self.raw.heap;
                self.raw
                    .as_mut_ptr_inline()
                    .cast::<[MaybeUninit<Item>; INLINE]>()
                    .as_mut_unchecked()
                    .zeroize();
                self.raw.heap = heap;
            }
        }
    }
}

#[cfg(feature = "arbitrary")]
#[cfg_attr(docsrs, doc(cfg(feature = "arbitrary")))]
impl<'valid, Item, const INLINE: usize> Arbitrary<'valid> for SmallVec<Item, INLINE, Global>
where Item: Arbitrary<'valid>
{
    fn arbitrary(u: &mut Unstructured<'valid>) -> Random<Self> { u.arbitrary_iter()?.collect() }

    fn arbitrary_take_rest(u: Unstructured<'valid>) -> Random<Self> {
        u.arbitrary_take_rest_iter()?.collect()
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        and(<usize as Arbitrary>::size_hint(depth), (0, None))
    }
}

#[cfg(feature = "proptest")]
#[cfg_attr(docsrs, doc(cfg(feature = "proptest")))]
impl<Item, const INLINE: usize> Proptest for SmallVec<Item, INLINE, Global>
where Item: Proptest + Debug
{
    type Parameters = SizeRange;
    type Strategy = StrategyMap<VecStrategy<Item::Strategy>, fn(std::vec::Vec<Item>) -> Self>;

    #[inline]
    fn arbitrary_with(args: Self::Parameters) -> Self::Strategy {
        create_vec(Item::arbitrary(), args)
            .prop_map(|v: std::vec::Vec<Item>| SmallVec::from_iter(v))
    }
}

#[cfg(feature = "std")]
#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
impl<const INLINE: usize, Heap: Allocator> Write for SmallVec<u8, INLINE, Heap> {
    #[inline]
    fn write(&mut self, buf: &[u8]) -> IoResult<usize> {
        self.extend(buf);
        Ok(buf.len())
    }

    #[inline]
    fn write_all(&mut self, buf: &[u8]) -> IoResult<()> {
        self.extend(buf);
        Ok(())
    }

    #[inline(always)]
    fn flush(&mut self) -> IoResult<()> { Ok(()) }
}

#[cfg(feature = "bytes")]
// SAFETY: `chunk_mut` exposes only uninitialized capacity, `advance_mut` checks
// that the caller does not advance past the allocation, and length changes
// follow the `BufMut` contract that the advanced bytes have been initialized.
unsafe impl<const INLINE: usize, Heap: Allocator> BufMut for SmallVec<u8, INLINE, Heap> {
    #[inline(always)]
    fn remaining_mut(&self) -> usize {
        // A vector can never have more than isize::MAX bytes
        isize::MAX as usize - self.len()
    }

    #[inline]
    unsafe fn advance_mut(&mut self, cnt: usize) {
        let length = self.len();
        let remaining = self.capacity() - length;

        if remaining < cnt {
            panic!("advance out of bounds: the length is {remaining} but advancing by {cnt}");
        }

        // Addition will not overflow since the sum is at most the capacity.
        unsafe { self.length.add(cnt) };
    }

    #[inline]
    fn chunk_mut(&mut self) -> &mut UninitSlice {
        if self.capacity() == self.len() {
            self.reserve(64); // Grow the smallvec
        }

        let (length, spilled) = self.length.parts();
        // SAFETY: the tag tells which member is active
        let capacity = unsafe { self.raw.capacity(spilled) };
        let pointer = unsafe { self.raw.as_mut_ptr(spilled) };
        // SAFETY: Since `pointer` is valid for `capacity` bytes,
        // `pointer.add(length)` must be valid for `capacity - length` bytes.
        // The subtraction will not underflow since `length <= capacity`.
        unsafe { UninitSlice::from_raw_parts_mut(pointer.add(length), capacity - length) }
    }

    // Specialize these methods so they can skip checking `remaining_mut`
    // and `advance_mut`.
    #[inline]
    fn put<Item: Buf>(&mut self, mut source: Item)
    where Self: Sized {
        // In case the source isn't contiguous, reserve upfront.
        self.reserve(source.remaining());

        while source.has_remaining() {
            let s = source.chunk();
            let l = s.len();
            self.extend(s);
            source.advance(l);
        }
    }

    #[inline(always)]
    fn put_slice(&mut self, source: &[u8]) { self.extend(source); }

    #[inline]
    fn put_bytes(&mut self, val: u8, cnt: usize) {
        // If the addition overflows, then the `resize` will fail.
        let new_len = self.len().saturating_add(cnt);
        self.resize(new_len, val);
    }
}

#[cfg(feature = "defmt")]
impl<Item: Format, const INLINE: usize, Heap: Allocator> Format for SmallVec<Item, INLINE, Heap> {
    fn format(&self, fmt: DeFormatter<'_>) {
        dewrite!(fmt, "{=[?]}", self.as_ref());
    }
}

#[cfg(feature = "encase")]
// The encase macro requires the element type parameter to be named `T`.
impl_rts_array!(
    SmallVec<T, INLINE, Heap>;
    (T, const INLINE: usize, Heap: Allocator);
    using len truncate
);

#[cfg(feature = "schemars")]
#[cfg_attr(docsrs, doc(cfg(feature = "schemars")))]
impl<Item: JsonSchema, const INLINE: usize, Heap: Allocator> JsonSchema
    for SmallVec<Item, INLINE, Heap>
{
    fn inline_schema() -> bool { <alloc::vec::Vec<Item> as JsonSchema>::inline_schema() }

    fn schema_name() -> Cow<'static, str> { <alloc::vec::Vec<Item> as JsonSchema>::schema_name() }

    fn schema_id() -> Cow<'static, str> { <alloc::vec::Vec<Item> as JsonSchema>::schema_id() }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        <alloc::vec::Vec<Item> as JsonSchema>::json_schema(generator)
    }
}

#[cfg(feature = "bytemuck")]
#[cfg_attr(docsrs, doc(cfg(feature = "bytemuck")))]
// SAFETY: the all-zero bit pattern is a valid empty, inline `SmallVec`.
// - `LocatedLength::new(0, false)` is `0`: length 0, not spilled.
// - `RawSmallVec`'s inline member is `MaybeUninit`, so any bytes are valid, and
//   the heap member is never read while inline.
// - `Global` is a zero-sized type in all three allocator backends.
// `Item: Zeroable` is not needed: no `Item` is read from zeroed storage.
unsafe impl<Item, const INLINE: usize> Zeroable for SmallVec<Item, INLINE, Global> {}
