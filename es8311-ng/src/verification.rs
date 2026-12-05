//! Kani proof harnesses. Built only under `cargo kani`.
//!
//! The bus harnesses run the driver against [`ModelI2c`], a bus whose answers are free
//! (`kani::any()`): every register value, and a bus error on any transfer. A proof therefore
//! covers every device behavior, not one scripted run.

use crate::{Config, ES8311_CHIP_ID, Error, Es8311};
use embedded_hal::delay::DelayNs;
use embedded_hal::i2c::{ErrorKind, ErrorType, I2c, Operation};
use es8311_registers::RegisterAddress;

/// A bus that answers every read with free bytes and may fail any transfer.
#[derive(Default)]
struct ModelI2c {
    /// The register address and value of the last successful register write.
    last_write: Option<(u8, u8)>,
}

impl ErrorType for ModelI2c {
    type Error = ErrorKind;
}

impl I2c for ModelI2c {
    fn transaction(
        &mut self,
        _address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), ErrorKind> {
        if kani::any() {
            return Err(ErrorKind::Other);
        }

        for operation in operations {
            match operation {
                Operation::Read(buffer) => {
                    for byte in buffer.iter_mut() {
                        *byte = kani::any();
                    }
                }
                Operation::Write([address, value]) => self.last_write = Some((*address, *value)),
                Operation::Write(_) => {}
            }
        }

        Ok(())
    }
}

/// A delay that returns at once.
struct NoDelay;

impl DelayNs for NoDelay {
    fn delay_ns(&mut self, _ns: u32) {}
}

/// For any clock configuration and any device answer, `init` returns an error or succeeds, and
/// it rejects a chip ID other than the ES8311 one.
#[kani::proof]
#[kani::unwind(70)]
fn init_never_panics() {
    let config = Config::new(kani::any()).with_mclk(kani::any());
    let mut codec = Es8311::new(ModelI2c::default());

    if let Err(Error::UnknownChip(id)) = codec.init(&mut NoDelay, &config) {
        assert_ne!(id, ES8311_CHIP_ID);
    }
}

/// For any limit, volume and device answer, a successful `set_volume` writes the DAC volume
/// register with a value at or below the limit.
#[kani::proof]
fn set_volume_respects_the_limit() {
    let limit: u8 = kani::any();
    let mut codec = Es8311::new(ModelI2c::default());
    let _ = codec.set_max_volume(limit);

    if codec.set_volume(kani::any()).is_ok() {
        let (address, value) = codec.release().last_write.expect("set_volume writes");
        assert_eq!(address, RegisterAddress::DAC_32.addr());
        assert!(value <= limit);
    }
}

/// The address lookup finds exactly the registers whose address it was given.
#[kani::proof]
fn from_addr_inverts_addr() {
    let address: u8 = kani::any();

    if let Some(register) = RegisterAddress::from_addr(address) {
        assert_eq!(register.addr(), address);
    }
}
