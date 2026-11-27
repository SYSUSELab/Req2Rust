use std::marker::PhantomData;

/// Safe wrapper around a raw pointer to a mutable slice, providing disjoint
/// mutable references to elements by index. The caller (the executor) must
/// guarantee that each index is used at most once concurrently. The wrapper
/// is `Send` and `Sync` under the same safety contract.
pub struct ParallelStates<'a, S> {
    ptr: *mut S,
    len: usize,
    _phantom: PhantomData<&'a mut S>,
}

impl<'a, S> ParallelStates<'a, S> {
    /// Create a new `ParallelStates` from a mutable slice.
    pub fn new(states: &'a mut [S]) -> Self {
        ParallelStates {
            ptr: states.as_mut_ptr(),
            len: states.len(),
            _phantom: PhantomData,
        }
    }

    /// Get a mutable reference to the element at `index`. The caller must
    /// ensure that each index is used at most once per parallel task.
    pub fn get_mut(&self, index: usize) -> &'a mut S {
        assert!(index < self.len);
        // SAFETY: The executor guarantees that each column index is handled in a
        // distinct task, so the returned references are not aliased.
        unsafe { &mut *self.ptr.add(index) }
    }
}

// SAFETY: The pointer is not aliased across threads because each column index
// is assigned to a single task, making the mutable access exclusive.
unsafe impl<'a, S: Send> Send for ParallelStates<'a, S> {}
unsafe impl<'a, S: Sync> Sync for ParallelStates<'a, S> {}
