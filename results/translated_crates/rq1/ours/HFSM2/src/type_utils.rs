use crate::*;

// Compile-time type list utilities mirroring C++ TL_ and TypeList operations.
// Provides Find (returns zero-based index or INVALID_LONG) and Merge (concatenation).
// Lower/Upper are stubs for API completeness.

use crate::Long;
use crate::INVALID_LONG;
use std::marker::PhantomData;

// -----------------------------------------------------------------------------
// Type identity for compile-time comparison
// -----------------------------------------------------------------------------

pub trait IsType<U> {
    type Result: Bool;
}

pub trait Bool {}
pub struct True;
pub struct False;
impl Bool for True {}
impl Bool for False {}

// -----------------------------------------------------------------------------
// Peano numbers (Nat) for type-level index accumulation
// -----------------------------------------------------------------------------

pub trait Nat {
    const VALUE: usize;
}

pub struct Z;
impl Nat for Z {
    const VALUE: usize = 0;
}

pub struct S<N: Nat>(PhantomData<N>);
impl<N: Nat> Nat for S<N> {
    const VALUE: usize = N::VALUE + 1;
}

// -----------------------------------------------------------------------------
// Index trait and concrete result types
// -----------------------------------------------------------------------------

pub trait Index {
    const INDEX: usize;
}

pub struct TypeNotFound;
impl Index for TypeNotFound {
    const INDEX: usize = crate::INVALID_LONG as usize;
}

/// Result of a successful Find: holds the Peano number of the position.
pub struct Found<N: Nat>(PhantomData<N>);
impl<N: Nat> Index for Found<N> {
    const INDEX: usize = N::VALUE;
}

// -----------------------------------------------------------------------------
// Type list representation: Nil and TL (recursive)
// -----------------------------------------------------------------------------

/// End-of-list marker.
pub struct Nil;

/// Non-empty recursive type list: a head type and a tail list.
pub struct TL<Head, Tail = Nil> {
    _marker: PhantomData<(Head, Tail)>,
}

/// Convenience macro to construct a type list.
/// Empty list is Nil; one or more elements produce TL<A, TL<B, Nil>> chain.
#[macro_export]
macro_rules! tl {
    () => { $crate::type_utils::Nil };
    ($head:ty $(, $rest:ty)* $(,)?) => {
        $crate::type_utils::TL<$head, tl!($($rest),*)>
    };
}

// -----------------------------------------------------------------------------
// Core TypeList trait (without Find; Find is provided by the separate FindTrait)
// -----------------------------------------------------------------------------

pub trait TypeList {
    const LENGTH: crate::Long;
    type Merge<Other: TypeList>: TypeList;
    type Lower<Idx: TypeList>: TypeList;
    type Upper<Idx: TypeList>: TypeList;
}

pub type Merge<L1, L2> = <L1 as TypeList>::Merge<L2>;
pub type Lower<TList, Idx> = <TList as TypeList>::Lower<Idx>;
pub type Upper<TList, Idx> = <TList as TypeList>::Upper<Idx>;

// -----------------------------------------------------------------------------
// Implement TypeList for Nil and TL
// -----------------------------------------------------------------------------

impl TypeList for Nil {
    const LENGTH: Long = 0;
    type Merge<Other: TypeList> = Other;
    type Lower<Idx: TypeList> = Nil;
    type Upper<Idx: TypeList> = Nil;
}

impl<H, T: TypeList> TypeList for TL<H, T> {
    const LENGTH: Long = 1 + T::LENGTH;
    type Merge<Other: TypeList> = TL<H, <T as TypeList>::Merge<Other>>;
    type Lower<Idx: TypeList> = Nil;   // stub
    type Upper<Idx: TypeList> = Self;  // stub
}

// -----------------------------------------------------------------------------
// Find trait (separate to avoid blanket IsType requirement)
// -----------------------------------------------------------------------------

pub trait FindTrait<T> {
    type Index: Index;
}

pub type Find<TList, T> = <TList as FindTrait<T>>::Index;

// -----------------------------------------------------------------------------
// Private helper trait FindImpl for recursive index computation
// -----------------------------------------------------------------------------

pub trait FindImpl<T, N: Nat> {
    type Index: Index;
}

// -----------------------------------------------------------------------------
// Base case: Nil always returns TypeNotFound
// -----------------------------------------------------------------------------

impl<T, N: Nat> FindImpl<T, N> for Nil {
    type Index = TypeNotFound;
}

// -----------------------------------------------------------------------------
// BoolDispatch: route computation based on IsType result (True/False)
// -----------------------------------------------------------------------------

pub trait BoolDispatch<TrueOut, FalseOut> {
    type Output: Index;
}

impl<TrueOut: Index, FalseOut> BoolDispatch<TrueOut, FalseOut> for True {
    type Output = TrueOut;
}

impl<TrueOut, FalseOut: Index> BoolDispatch<TrueOut, FalseOut> for False {
    type Output = FalseOut;
}

// -----------------------------------------------------------------------------
// Recursive case for non-empty type lists
// -----------------------------------------------------------------------------

impl<T, H, Tail, N: Nat> FindImpl<T, N> for TL<H, Tail>
where
    H: IsType<T>,
    Tail: TypeList + FindImpl<T, S<N>>,
    <H as IsType<T>>::Result: BoolDispatch<Found<N>, <Tail as FindImpl<T, S<N>>>::Index>,
{
    type Index = <<H as IsType<T>>::Result as BoolDispatch<
        Found<N>,
        <Tail as FindImpl<T, S<N>>>::Index,
    >>::Output;
}

// -----------------------------------------------------------------------------
// Blanket implementation of FindTrait for any type implementing FindImpl<T, Z>
// -----------------------------------------------------------------------------

impl<TList, T> FindTrait<T> for TList
where
    TList: FindImpl<T, Z>,
{
    type Index = <TList as FindImpl<T, Z>>::Index;
}

// -----------------------------------------------------------------------------
// Convenience macro for implementing IsType for multiple target types
// -----------------------------------------------------------------------------

/// Implements `IsType<U>` for a given type `$ty` with the specified result (`True` or `False`).
/// Usage: `impl_is_type!(A, { B => True, C => False });`
#[macro_export]
macro_rules! impl_is_type {
    ($ty:ty, { $($t:ty => $res:ident),* $(,)? }) => {
        $( impl $crate::type_utils::IsType<$t> for $ty { type Result = $crate::type_utils::$res; } )*
    };
}

// -----------------------------------------------------------------------------
// Compile-time equality witness (for tests)
// -----------------------------------------------------------------------------

pub trait Expect<L, R> {}
impl<T> Expect<T, T> for () {}

/// Helper function: compiles only if L == R.
pub fn assert_type_eq<L, R>()
where
    (): Expect<L, R>,
{
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    struct A;
    struct B;
    struct C;
    struct D;  // additional type for missing-type test

    // Implement IsType for test types (all pairs, including D).
    impl IsType<A> for A { type Result = True; }
    impl IsType<B> for A { type Result = False; }
    impl IsType<C> for A { type Result = False; }
    impl IsType<D> for A { type Result = False; }

    impl IsType<A> for B { type Result = False; }
    impl IsType<B> for B { type Result = True; }
    impl IsType<C> for B { type Result = False; }
    impl IsType<D> for B { type Result = False; }

    impl IsType<A> for C { type Result = False; }
    impl IsType<B> for C { type Result = False; }
    impl IsType<C> for C { type Result = True; }
    impl IsType<D> for C { type Result = False; }

    impl IsType<A> for D { type Result = False; }
    impl IsType<B> for D { type Result = False; }
    impl IsType<C> for D { type Result = False; }
    impl IsType<D> for D { type Result = True; }

    // Aliases for convenience.
    type TL_A = tl!(A);
    type TL_B = tl!(B);
    type TL_C = tl!(C);
    type TL_AB = tl!(A, B);
    type TL_BC = tl!(B, C);
    type TL_CA = tl!(C, A);
    type TL_ABA = tl!(A, B, A);
    type TL_ABCA = tl!(A, B, C, A);
    // An explicitly constructed list with three elements.
    type TL_ABC = tl!(A, B, C);

    // -------------------------------------------------------------------------
    // Tests
    // -------------------------------------------------------------------------

    #[test]
    fn find_known_type() {
        assert_eq!(<Find<TL_AB, A> as Index>::INDEX, 0);
        assert_eq!(<Find<TL_AB, B> as Index>::INDEX, 1);
    }

    #[test]
    fn find_missing_returns_invalid() {
        assert_eq!(<Find<TL_AB, C> as Index>::INDEX, crate::INVALID_LONG as usize);
        // Verify the result type is TypeNotFound (compile-time check).
        assert_type_eq::<Find<TL_AB, C>, TypeNotFound>();
    }

    #[test]
    fn merge_concat_no_dedup() {
        type AB = Merge<TL_A, TL_B>;
        assert_type_eq::<AB, TL_AB>();

        type ABCA = Merge<TL_AB, TL_CA>;
        assert_type_eq::<ABCA, TL_ABCA>();

        // Check LENGTH.
        const ABCA_LEN: Long = <ABCA as TypeList>::LENGTH;
        assert_eq!(ABCA_LEN, 4);

        // Merge with Nil leaves list unchanged.
        type AN = Merge<TL_A, Nil>;
        assert_type_eq::<AN, TL_A>();
        type NA = Merge<Nil, TL_A>;
        assert_type_eq::<NA, TL_A>();
    }

    #[test]
    fn first_occurrence_index() {
        assert_eq!(<Find<TL_ABA, A> as Index>::INDEX, 0);
        assert_eq!(<Find<TL_ABA, B> as Index>::INDEX, 1);
    }

    #[test]
    fn compile_time_assertions() {
        const INVALID: usize = <Find<TL_AB, C> as Index>::INDEX;
        const INDEX_OF_B: usize = <Find<TL_AB, B> as Index>::INDEX;
        const MERGE_LENGTH: Long = <Merge<TL_AB, TL_CA> as TypeList>::LENGTH;

        assert_eq!(INVALID, crate::INVALID_LONG as usize);
        assert_eq!(INDEX_OF_B, 1);
        assert_eq!(MERGE_LENGTH, 4);
    }

    /// Tests that Find works with a user-defined type list without any per-list impl blocks.
    #[test]
    fn user_defined_list_find() {
        // Known type B should be at index 1 (zero-based).
        const INDEX_OF_B: usize = <Find<TL_ABC, B> as Index>::INDEX;
        assert_eq!(INDEX_OF_B, 1);

        // Known type C should be at index 2.
        const INDEX_OF_C: usize = <Find<TL_ABC, C> as Index>::INDEX;
        assert_eq!(INDEX_OF_C, 2);

        // Missing type D should yield INVALID_LONG and type TypeNotFound.
        const INDEX_OF_D_MISSING: usize = <Find<TL_ABC, D> as Index>::INDEX;
        assert_eq!(INDEX_OF_D_MISSING, crate::INVALID_LONG as usize);
        assert_type_eq::<Find<TL_ABC, D>, TypeNotFound>();
    }
}
