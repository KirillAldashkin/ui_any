#![doc = include_str!("../README.md")]
#![no_std]

use core::{hash::Hash, ops::*};

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

macro_rules! reexport {
    ($order:ty, $($name:ident)*) => {
        $(pub type $name = crate::byteorder::$name<$order>;)*
    };
}

pub mod big_endian;
pub mod byteorder;
pub mod little_endian;
pub mod native_endian;
pub mod network_endian;

/// Integer type of possibly non-standard size.
pub trait ByteInteger:
    Sized
    + Clone
    + Copy
    + Into<Self>
    + Send
    + Sync
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
    + RemAssign
    + BitAnd<Output = Self>
    + BitOr<Output = Self>
    + BitXor<Output = Self>
    + BitAndAssign
    + BitOrAssign
    + BitXorAssign
    + Not
    + PartialEq
    + Eq
    + PartialOrd
    + Ord
    + Default
    + Hash
    + FromBytes
    + IntoBytes
    + KnownLayout
    + Immutable
    + Unaligned
{
    /// Size of this type.
    const BYTES: usize;

    /// The value zero.
    const ZERO: Self;

    /// The minimum value.
    const MIN_VALUE: Self;

    /// The maximum value.
    const MAX_VALUE: Self;

    /// Minimal primitive type that can store this type.
    type Primitive: Sized
        + Clone
        + Copy
        + TryInto<Self>
        + Send
        + Sync
        + Add<Output = Self::Primitive>
        + Sub<Output = Self::Primitive>
        + Mul<Output = Self::Primitive>
        + Div<Output = Self::Primitive>
        + Rem<Output = Self::Primitive>
        + AddAssign
        + SubAssign
        + MulAssign
        + DivAssign
        + RemAssign
        + BitAnd<Output = Self::Primitive>
        + BitOr<Output = Self::Primitive>
        + BitXor<Output = Self::Primitive>
        + BitAndAssign
        + BitOrAssign
        + BitXorAssign
        + Not
        + PartialEq
        + Eq
        + PartialOrd
        + Ord
        + Default
        + Hash
        + FromBytes
        + IntoBytes
        + KnownLayout
        + Immutable;
}

/// Unsigned integer type of possibly non-standard size.
pub trait ByteIntegerUnsigned: ByteInteger {}

/// Error marker for failed type convertsions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Overflow;
