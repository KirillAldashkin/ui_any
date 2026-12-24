//! Re-exports [`zerocopy::byteorder`] and defines new integer types.

use core::{
    cmp::Ordering,
    fmt,
    marker::PhantomData,
    ops::*,
};

pub use zerocopy::byteorder::*;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

use crate::{ByteInteger, ByteIntegerUnsigned, Overflow};

macro_rules! define_unsigned {
    ($doc:literal; $name:ident; $byte_size:literal; $upper_primitive:ty; $($from:ident)*; $($prim_less:ident)*; $($prim_more:ident)*) => {
        #[doc = $doc]
        #[repr(transparent)]
        #[derive(
            Clone,
            Copy,
            PartialEq,
            Eq,
            Hash,
            Unaligned,
            FromBytes,
            IntoBytes,
            KnownLayout,
            Immutable,
        )]
        pub struct $name<O: ByteOrder>([u8; $byte_size], PhantomData<O>);

        // TODO remove these impls once `ByteOrder` implenents them
        unsafe impl<O: ByteOrder> Send for $name<O> {}
        unsafe impl<O: ByteOrder> Sync for $name<O> {}
        impl<O: ByteOrder> Unpin for $name<O> {}

        impl<O: ByteOrder> $name<O> {
            /// Constructs a new value from bytes which are already in `O` byte order.
            pub const fn from_bytes(bytes: [u8; $byte_size]) -> Self {
                Self(bytes, PhantomData)
            }

            /// Extracts the bytes of self without swapping the byte order.
            ///
            /// The returned bytes will be in `O` byte order.
            pub const fn to_bytes(self) -> [u8; $byte_size] {
                self.0
            }

            /// Returns the value as a smallest fitting primitive type, padding
            /// to keep value the same and possibly performing an endianness
            /// swap to guarantee that the return value has the endianness
            /// of the native platform.
            pub const fn get(self) -> $upper_primitive {
                const BYTES: usize = <$upper_primitive>::BITS as usize / 8;
                let mut buf = [0u8; BYTES];
                match O::ORDER {
                    Order::BigEndian => {
                        let mut i = 0;
                        while i < $byte_size {
                            buf[BYTES - $byte_size + i] = self.0[i];
                            i += 1;
                        }
                        <$upper_primitive>::from_be_bytes(buf)
                    },
                    Order::LittleEndian => {
                        let mut i = 0;
                        while i < $byte_size {
                            buf[i] = self.0[i];
                            i += 1;
                        }
                        <$upper_primitive>::from_le_bytes(buf)
                    },
                }
            }

            /// Constructs a new value, trimming overflow and possibly
            /// performing an endianness swap to guarantee that the returned
            /// value has endianness `O`.
            pub const fn new(n: $upper_primitive) -> Self {
                const BYTES: usize = <$upper_primitive>::BITS as usize / 8;
                let mut out = [0u8; $byte_size];
                match O::ORDER {
                    Order::BigEndian => {
                        let n = n.to_be_bytes();
                        let mut i = 0;
                        while i < $byte_size {
                            out[i] = n[BYTES - $byte_size + i];
                            i += 1;
                        }
                    },
                    Order::LittleEndian => {
                        let n = n.to_le_bytes();
                        let mut i = 0;
                        while i < $byte_size {
                            out[i] = n[i];
                            i += 1;
                        }
                    },
                }
                Self(out, PhantomData)
            }

            /// Updates the value in place as a primitive type, trimming
            /// overflow and possibly performing an endianness swap to guarantee
            /// that the stored value has the endianness `O`.
            pub const fn set(&mut self, n: $upper_primitive) {
                *self = Self::new(n);
            }

            /// Wrapping (modular) addition. Computes `self + rhs`, wrapping
            /// around at the boundary of the type.
            pub const fn wrapping_add(self, rhs: Self) -> Self {
                // SAFETY: these padded values have some zeros in MSBs,
                // therefore can't overflow on addition
                Self::new(unsafe { self.get().unchecked_add(rhs.get()) })
            }

            /// Calculates `self + rhs`.
            ///
            /// Returns a tuple of the addition along with a boolean indicating
            /// whether an arithmetic overflow would occur. If an overflow would
            /// have occurred then the wrapped value is returned.
            pub const fn overflowing_add(self, rhs: Self) -> (Self, bool) {
                // SAFETY: these padded values have some zeros in MSBs,
                // therefore can't overflow on addition
                let raw = unsafe { self.get().unchecked_add(rhs.get()) };
                (Self::new(raw), raw > Self::MAX_VALUE.get())
            }

            /// Checked integer addition. Computes `self + rhs`, returning
            /// `None` if overflow occurred.
            pub const fn checked_add(self, rhs: Self) -> Option<Self> {
                match self.overflowing_add(rhs) {
                    (ret, false) => Some(ret),
                    (_, true) => None,
                }
            }

            /// Strict integer addition. Computes `self + rhs`, panicking if
            /// overflow occurred.
            pub const fn strict_add(self, rhs: Self) -> Self {
                self.checked_add(rhs).expect("overflow on add")
            }

            /// Wrapping (modular) subtraction. Computes `self - rhs`, wrapping
            /// around at the boundary of the type.
            pub const fn wrapping_sub(self, rhs: Self) -> Self {
                Self::new(self.get().wrapping_sub(rhs.get()))
            }

            /// Calculates `self - rhs`.
            ///
            /// Returns a tuple of the subtraction along with a boolean
            /// indicating whether an arithmetic overflow would occur. If an
            /// overflow would have occurred then the wrapped value is returned.
            pub const fn overflowing_sub(self, rhs: Self) -> (Self, bool) {
                // these padded types have some zeros in MSBs, therefore
                // there will be some ones in them on overflow
                let raw = self.get().wrapping_sub(rhs.get());
                (Self::new(raw), raw > Self::MAX_VALUE.get())
            }

            /// Checked integer subtraction. Computes `self - rhs`, returning
            /// `None` if overflow occurred.
            pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
                match self.overflowing_sub(rhs) {
                    (ret, false) => Some(ret),
                    (_, true) => None,
                }
            }

            /// Strict integer subtraction. Computes `self - rhs`, panicking if
            /// overflow occurred.
            pub const fn strict_sub(self, rhs: Self) -> Self {
                self.checked_sub(rhs).expect("overflow on sub")
            }

            /// Wrapping (modular) multiplication. Computes `self * rhs`,
            /// wrapping around at the boundary of the type.
            pub const fn wrapping_mul(self, rhs: Self) -> Self {
                Self::new(self.get().wrapping_mul(rhs.get()))
            }

            /// Calculates the multiplication of `self` and `rhs`.
            ///
            /// Returns a tuple of the multiplication along with a boolean
            /// indicating whether an arithmetic overflow would occur. If an
            /// overflow would have occurred then the wrapped value is returned.
            pub const fn overflowing_mul(self, rhs: Self) -> (Self, bool) {
                let (raw, overflow) = self.get().overflowing_mul(rhs.get());
                (Self::new(raw), overflow || raw > Self::MAX_VALUE.get())
            }

            /// Checked integer multiplication. Computes `self * rhs`, returning
            /// `None` if overflow occurred.
            pub const fn checked_mul(self, rhs: Self) -> Option<Self> {
                match self.overflowing_mul(rhs) {
                    (ret, false) => Some(ret),
                    (_, true) => None,
                }
            }

            /// Strict integer multiplication. Computes `self * rhs`, panicking
            /// if overflow occurred.
            pub const fn strict_mul(self, rhs: Self) -> Self {
                self.checked_mul(rhs).expect("overflow on mul")
            }

            /// Wrapping (modular) division. Computes `self / rhs`.
            ///
            /// Wrapped division on unsigned types is just normal division.
            /// There's no way wrapping could ever happen. This function exists
            /// so that all operations are accounted for in the wrapping
            /// operations.
            pub const fn wrapping_div(self, rhs: Self) -> Self {
                self.strict_div(rhs)
            }

            /// Calculates the divisor when `self` is divided by `rhs`.
            ///
            /// Returns a tuple of the divisor along with a boolean indicating
            /// whether an arithmetic overflow would occur. Note that for
            /// unsigned integers overflow never occurs, so the second value is
            /// always `false`.
            pub const fn overflowing_div(self, rhs: Self) -> (Self, bool) {
                (self.strict_div(rhs), false)
            }

            /// Checked integer division. Computes `self / rhs`, returning
            /// `None` if `rhs == 0`.
            pub const fn checked_div(self, rhs: Self) -> Option<Self> {
                let mut i = 0;
                while i < $byte_size {
                    if rhs.0[i] != 0 {
                        // SAFETY: this loop checked that `rhs != 0`
                        let rem = unsafe { self.get().checked_div(rhs.get()).unwrap_unchecked() };
                        return Some(Self::new(rem));
                    }
                    i += 1;
                }
                None
            }

            /// Strict integer division. Computes `self / rhs`.
            ///
            /// Strict division on unsigned types is just normal division.
            /// There's no way overflow could ever happen. This function exists
            /// so that all operations are accounted for in the strict
            /// operations.
            pub const fn strict_div(self, rhs: Self) -> Self {
                self.checked_div(rhs).expect("division by zero")
            }

            /// Wrapping (modular) remainder. Computes `self % rhs`.
            /// 
            /// Wrapped remainder calculation on unsigned types is just the
            /// regular remainder calculation. There's no way wrapping could
            /// ever happen. This function exists so that all operations are
            /// accounted for in the wrapping operations.
            pub const fn wrapping_rem(self, rhs: Self) -> Self {
                self.strict_rem(rhs)
            }

            /// Calculates the remainder when `self` is divided by `rhs`.
            /// 
            /// Returns a tuple of the remainder after dividing along with a
            /// boolean indicating whether an arithmetic overflow would occur.
            /// Note that for unsigned integers overflow never occurs, so the
            /// second value is always `false`.
            pub const fn overflowing_rem(self, rhs: Self) -> (Self, bool) {
                (self.strict_rem(rhs), false)
            }

            /// Checked integer remainder. Computes `self % rhs`, returning
            /// `None` if `rhs == 0`.
            pub const fn checked_rem(self, rhs: Self) -> Option<Self> {
                let mut i = 0;
                while i < $byte_size {
                    if rhs.0[i] != 0 {
                        // SAFETY: this loop checked that `rhs != 0`
                        let rem = unsafe { self.get().checked_rem(rhs.get()).unwrap_unchecked() };
                        return Some(Self::new(rem));
                    }
                    i += 1;
                }
                None
            }

            /// Strict integer remainder. Computes `self % rhs`.
            /// 
            /// Strict remainder calculation on unsigned types is just the
            /// regular remainder calculation. There's no way overflow could
            /// ever happen. This function exists so that all operations are
            /// accounted for in the strict operations.
            pub const fn strict_rem(self, rhs: Self) -> Self {
                self.checked_rem(rhs).expect("remainder by zero")
            }
        }

        impl<O: ByteOrder> Default for $name<O> {
            fn default() -> Self {
                Self::ZERO
            }
        }

        impl<O: ByteOrder> Ord for $name<O> {
            fn cmp(&self, other: &Self) -> Ordering {
                self.get().cmp(&other.get())
            }
        }

        impl<O: ByteOrder> PartialOrd for $name<O> {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        impl From<$name<LittleEndian>> for $name<BigEndian> {
            fn from(mut value: $name<LittleEndian>) -> Self {
                value.0.reverse();
                Self(value.0, PhantomData)
            }
        }

        impl From<$name<BigEndian>> for $name<LittleEndian> {
            fn from(mut value: $name<BigEndian>) -> Self {
                value.0.reverse();
                Self(value.0, PhantomData)
            }
        }

        impl<O: ByteOrder> Add for $name<O> {
            type Output = Self;

            fn add(self, rhs: Self) -> Self::Output {
                cfg_select! {
                    debug_assertions => self.strict_add(rhs),
                    _ => self.wrapping_add(rhs),
                }
            }
        }

        impl<O: ByteOrder> Sub for $name<O> {
            type Output = Self;

            fn sub(self, rhs: Self) -> Self::Output {
                cfg_select! {
                    debug_assertions => self.strict_sub(rhs),
                    _ => self.wrapping_sub(rhs),
                }
            }
        }

        impl<O: ByteOrder> Mul for $name<O> {
            type Output = Self;

            fn mul(self, rhs: Self) -> Self::Output {
                cfg_select! {
                    debug_assertions => self.strict_mul(rhs),
                    _ => self.wrapping_mul(rhs),
                }
            }
        }

        impl<O: ByteOrder> Div for $name<O> {
            type Output = Self;

            fn div(self, rhs: Self) -> Self::Output {
                cfg_select! {
                    debug_assertions => self.strict_div(rhs),
                    _ => self.wrapping_div(rhs),
                }
            }
        }

        impl<O: ByteOrder> Rem for $name<O> {
            type Output = Self;

            fn rem(self, rhs: Self) -> Self::Output {
                cfg_select! {
                    debug_assertions => self.strict_rem(rhs),
                    _ => self.wrapping_rem(rhs),
                }
            }
        }

        impl<O: ByteOrder> AddAssign for $name<O> {
            fn add_assign(&mut self, rhs: Self) {
                *self = *self + rhs;
            }
        }

        impl<O: ByteOrder> SubAssign for $name<O> {
            fn sub_assign(&mut self, rhs: Self) {
                *self = *self - rhs;
            }
        }

        impl<O: ByteOrder> MulAssign for $name<O> {
            fn mul_assign(&mut self, rhs: Self) {
                *self = *self * rhs;
            }
        }

        impl<O: ByteOrder> DivAssign for $name<O> {
            fn div_assign(&mut self, rhs: Self) {
                *self = *self / rhs;
            }
        }

        impl<O: ByteOrder> RemAssign for $name<O> {
            fn rem_assign(&mut self, rhs: Self) {
                *self = *self % rhs;
            }
        }

        impl<O: ByteOrder> BitAnd for $name<O> {
            type Output = Self;

            fn bitand(self, rhs: Self) -> Self::Output {
                Self(core::array::from_fn(|i| self.0[i] & rhs.0[i]), PhantomData)
            }
        }

        impl<O: ByteOrder> BitOr for $name<O> {
            type Output = Self;

            fn bitor(self, rhs: Self) -> Self::Output {
                Self(core::array::from_fn(|i| self.0[i] | rhs.0[i]), PhantomData)
            }
        }

        impl<O: ByteOrder> BitXor for $name<O> {
            type Output = Self;

            fn bitxor(self, rhs: Self) -> Self::Output {
               Self(core::array::from_fn(|i| self.0[i] ^ rhs.0[i]), PhantomData)
            }
        }

        impl<O: ByteOrder> BitAndAssign for $name<O> {
            fn bitand_assign(&mut self, rhs: Self) {
                *self = *self & rhs;
            }
        }

        impl<O: ByteOrder> BitOrAssign for $name<O> {
            fn bitor_assign(&mut self, rhs: Self) {
                *self = *self | rhs;
            }
        }

        impl<O: ByteOrder> BitXorAssign for $name<O> {
            fn bitxor_assign(&mut self, rhs: Self) {
                *self = *self ^ rhs;
            }
        }

        impl<O: ByteOrder> Not for $name<O> {
            type Output = Self;

            fn not(self) -> Self::Output {
                Self(core::array::from_fn(|i| !self.0[i]), PhantomData)
            }
        }

        impl<O: ByteOrder> fmt::Debug for $name<O> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                <$upper_primitive>::fmt(&self.get(), f)
            }
        }

        impl<O: ByteOrder> fmt::Display for $name<O> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                <$upper_primitive>::fmt(&self.get(), f)
            }
        }

        impl<O: ByteOrder> ByteInteger for $name<O> {
            const BYTES: usize = $byte_size;

            const ZERO: Self = Self([0; $byte_size], PhantomData);

            const MIN_VALUE: Self = Self([0; $byte_size], PhantomData);

            const MAX_VALUE: Self = Self([0xFF; $byte_size], PhantomData);

            type Primitive = $upper_primitive;
        }

        impl<O: ByteOrder> ByteIntegerUnsigned for $name<O> {}

        $(
            impl<O1: ByteOrder, O2: ByteOrder> From<$from<O1>> for $name<O2> {
                fn from(value: $from<O1>) -> Self {
                    Self::new(value.get() as _)
                }
            }

            impl<O1: ByteOrder, O2: ByteOrder> TryFrom<$name<O2>> for $from<O1> {
                type Error = Overflow;

                fn try_from(value: $name<O2>) -> Result<Self, Self::Error> {
                    let raw = value.get().try_into().map_err(|_| Overflow)?;
                    if raw > Self::MAX_VALUE.get() {
                        return Err(Overflow)
                    }
                    Ok(Self::new(raw))
                }
            }
        )*

        $(
            impl<O: ByteOrder> From<$prim_less> for $name<O> {
                fn from(value: $prim_less) -> Self {
                    Self::new(value as _)
                }
            }

            impl<O: ByteOrder> TryFrom<$name<O>> for $prim_less {
                type Error = Overflow;

                fn try_from(value: $name<O>) -> Result<Self, Self::Error> {
                    value.get().try_into().map_err(|_| Overflow)
                }
            }
        )*

        $(
            impl<O: ByteOrder> From<$name<O>> for $prim_more {
                fn from(value: $name<O>) -> Self {
                    value.get() as $prim_more
                }
            }

            impl<O: ByteOrder> TryFrom<$prim_more> for $name<O> {
                type Error = Overflow;

                fn try_from(value: $prim_more) -> Result<Self, Self::Error> {
                    if value > Self::MAX_VALUE.get() as $prim_more {
                        return Err(Overflow);
                    }
                    Ok(Self::new(value as $upper_primitive))
                }
            }
        )*
    };
}

macro_rules! update_unsigned {
    ($name:ident; $primitive:ident) => {
        impl<O: ByteOrder + Sync + Send> ByteInteger for $name<O> {
            const BYTES: usize = size_of::<Self>();

            const ZERO: Self = Self::ZERO;

            const MIN_VALUE: Self = Self::ZERO;

            const MAX_VALUE: Self = Self::MAX_VALUE;

            type Primitive = $primitive;
        }

        // TODO remove these bounds once `ByteOrder` implenents them
        impl<O: ByteOrder + Sync + Send> ByteIntegerUnsigned for $name<O> {}
    }
}

update_unsigned!(U16; u16);
define_unsigned!(
    "A 24-bit unsigned integer stored in a given byte order."; U24; 3; u32;
    U16;
    u8 u16;
    u32 u64 u128
);
update_unsigned!(U32; u32);
define_unsigned!(
    "A 40-bit unsigned integer stored in a given byte order."; U40; 5; u64;
    U16 U24 U32;
    u8 u16 u32;
    u64 u128
);
define_unsigned!(
    "A 48-bit unsigned integer stored in a given byte order."; U48; 6; u64;
    U16 U24 U32 U40;
    u8 u16 u32;
    u64 u128
);
define_unsigned!(
    "A 56-bit unsigned integer stored in a given byte order."; U56; 7; u64;
    U16 U24 U32 U40 U48;
    u8 u16 u32;
    u64 u128
);
update_unsigned!(U64; u64);
define_unsigned!(
    "A 72-bit unsigned integer stored in a given byte order."; U72; 9; u128;
    U16 U24 U32 U40 U48 U56 U64;
    u8 u16 u32 u64;
    u128
);
define_unsigned!(
    "A 80-bit unsigned integer stored in a given byte order."; U80; 10; u128;
    U16 U24 U32 U40 U48 U56 U64 U72;
    u8 u16 u32 u64;
    u128
);
define_unsigned!(
    "A 88-bit unsigned integer stored in a given byte order."; U88; 11; u128;
    U16 U24 U32 U40 U48 U56 U64 U72 U80;
    u8 u16 u32 u64;
    u128
);
define_unsigned!(
    "A 96-bit unsigned integer stored in a given byte order."; U96; 12; u128;
    U16 U24 U32 U40 U48 U56 U64 U72 U80 U88;
    u8 u16 u32 u64;
    u128
);
define_unsigned!(
    "A 104-bit unsigned integer stored in a given byte order."; U104; 13; u128;
    U16 U24 U32 U40 U48 U56 U64 U72 U80 U88 U96;
    u8 u16 u32 u64;
    u128
);
define_unsigned!(
    "A 112-bit unsigned integer stored in a given byte order."; U112; 14; u128;
    U16 U24 U32 U40 U48 U56 U64 U72 U80 U88 U96 U104;
    u8 u16 u32 u64;
    u128
);
define_unsigned!(
    "A 120-bit unsigned integer stored in a given byte order."; U120; 15; u128;
    U16 U24 U32 U40 U48 U56 U64 U72 U80 U88 U96 U104 U112;
    u8 u16 u32 u64;
    u128
);
update_unsigned!(U128; u128);
