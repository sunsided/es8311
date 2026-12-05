//! Fuzzes the driver with an arbitrary clock configuration and an arbitrary script of calls.
//!
//! The first eight input bytes pick the `MCLK` frequency and the sample rate. `init` must
//! succeed or return `UnsupportedClock` without panic. After it, the volume register must
//! never hold a value above the limit, and the DAC output must stay off in standby.

#![no_main]

use core::cell::RefCell;
use embedded_hal::delay::DelayNs;
use es8311_ng::{Config, Error, Es8311};
use es8311_sim::{Es8311Model, FakeI2c};
use libfuzzer_sys::fuzz_target;

/// A delay that returns at once.
struct NoDelay;

impl DelayNs for NoDelay {
    fn delay_ns(&mut self, _ns: u32) {}
}

/// Runs one scripted call on the driver.
fn step(codec: &mut Es8311<FakeI2c<'_>>, opcode: u8, argument: u8) {
    match opcode % 6 {
        0 => {
            codec.set_volume(argument).unwrap();
            assert!(codec.volume().unwrap() <= codec.max_volume());
        }
        1 => {
            codec.set_max_volume(argument).unwrap();
            assert!(codec.volume().unwrap() <= argument);
        }
        2 => codec.set_mute(argument & 1 == 1).unwrap(),
        3 => codec.dac_power_up().unwrap(),
        4 => codec.dac_power_down().unwrap(),
        _ => assert!(codec.identify().unwrap()),
    }
}

fuzz_target!(|bytes: &[u8]| {
    let Some((&header, script)) = bytes.split_first_chunk::<8>() else {
        return;
    };
    let [m0, m1, m2, m3, r0, r1, r2, r3] = header;
    let config = Config::new(u32::from_be_bytes([r0, r1, r2, r3]))
        .with_mclk(u32::from_be_bytes([m0, m1, m2, m3]));

    let model = RefCell::new(Es8311Model::new());
    let mut codec = Es8311::new(FakeI2c::new(&model));
    match codec.init(&mut NoDelay, &config) {
        Ok(()) => {}
        Err(Error::UnsupportedClock) => return,
        Err(error) => panic!("unexpected error {error:?}"),
    }

    for pair in script.chunks(2) {
        step(&mut codec, pair[0], pair.get(1).copied().unwrap_or(0));
    }

    codec.standby().unwrap();
    assert!(!model.borrow().dac_output_enabled());
});
