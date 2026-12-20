//! Re-exports [`zerocopy::little_endian`] and defines new integer types.

pub use zerocopy::little_endian::*;

reexport!(crate::byteorder::LittleEndian, U24 U40 U48 U56 U72 U80 U88 U96 U104 U112 U120);
