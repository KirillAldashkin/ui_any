//! Re-exports [`zerocopy::big_endian`] and defines new integer types

pub use zerocopy::big_endian::*;

reexport!(crate::byteorder::BigEndian, U24 U40 U48 U56 U72 U80 U88 U96 U104 U112 U120);
