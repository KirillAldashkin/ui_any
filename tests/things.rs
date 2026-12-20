use ui_any::byteorder::U24;
use zerocopy::{BigEndian, ByteOrder, LittleEndian};

#[test]
fn wrapping_math() {
    fn core<O: ByteOrder>() {
        let x = U24::<O>::new(0x800010);
        let y = U24::<O>::new(0x900002);
        assert_eq!(x.wrapping_add(y).get(), 0x100012);
        assert_eq!(x.wrapping_sub(y).get(), 0xF0000E);
        assert_eq!(x.wrapping_mul(y).get(), 0x000020);
    }

    core::<BigEndian>();
    core::<LittleEndian>();
}

#[test]
fn byte_order() {
    assert_eq!(
        U24::<LittleEndian>::new(0x123456).to_bytes(),
        [0x56, 0x34, 0x12]
    );
    assert_eq!(
        U24::<BigEndian>::new(0x123456).to_bytes(),
        [0x12, 0x34, 0x56]
    );

    assert_eq!(
        U24::<LittleEndian>::from_bytes([0xAB, 0xCD, 0xEF]).get(),
        0xEFCDAB
    );
    assert_eq!(
        U24::<BigEndian>::from_bytes([0xAB, 0xCD, 0xEF]).get(),
        0xABCDEF
    );
}

#[test]
fn math_order() {
    fn core<O: ByteOrder>() {
        let x = U24::<O>::new(0x800010);
        let y = U24::<O>::new(0x900002);
        assert!(x <= y);
        assert!(x < y);
        assert!(y >= x);
        assert!(y > x);
        assert!(y != x);
    }

    core::<BigEndian>();
    core::<LittleEndian>();
    assert_eq!(
        U24::<LittleEndian>::new(0x123456),
        U24::<BigEndian>::new(0x123456).into()
    );
}
