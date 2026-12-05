//! Exhaustive checks of the field types and of the register address table.

use es8311_registers::{
    AdcDataSelect, PreMultiplier, RegisterAddress, SerialFormat, VmidSelect, WordLength,
};

/// Checks `from_bits` then `into_bits` for every byte, against the field mask.
macro_rules! assert_round_trips {
    ($($name:ident: $mask:expr),+ $(,)?) => {
        $(
            for byte in u8::MIN..=u8::MAX {
                assert_eq!(
                    $name::from_bits(byte).into_bits(),
                    byte & $mask,
                    "{} must keep the field bits of {byte:#04x}",
                    stringify!($name),
                );
            }
        )+
    };
}

/// Checks every field type.
#[test]
fn field_types_round_trip_every_byte() {
    assert_round_trips!(
        SerialFormat: 0b11,
        WordLength: 0b111,
        PreMultiplier: 0b11,
        VmidSelect: 0b11,
        AdcDataSelect: 0b111,
    );
}

/// Checks that the table lists every register once, in address order, and that the address
/// lookup is its inverse.
#[test]
fn register_table_is_ordered_and_invertible() {
    let mut previous = None;

    for register in RegisterAddress::ALL {
        let address = register.addr();

        assert!(previous < Some(address), "{register:?} is out of order");
        assert_eq!(RegisterAddress::from_addr(address), Some(register));
        previous = Some(address);
    }

    for address in u8::MIN..=u8::MAX {
        let known = RegisterAddress::from_addr(address).is_some();
        let listed = RegisterAddress::ALL
            .iter()
            .any(|register| register.addr() == address);

        assert_eq!(known, listed, "address {address:#04x} must match the table");
    }
}

/// Checks that the multiplication factor is the power of two of the field value.
#[test]
fn pre_multiplier_factor_is_a_power_of_two() {
    for bits in 0..4_u8 {
        assert_eq!(
            PreMultiplier::from_bits(bits).factor(),
            1_u32 << u32::from(bits)
        );
    }
}
