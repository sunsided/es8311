//! Property tests of the volume limit and of the configuration builder.

use core::cell::RefCell;
use es8311_ng::{Config, Es8311};
use es8311_sim::{Es8311Model, FakeI2c};
use proptest::prelude::*;

proptest! {
    /// The volume register never holds a value above the limit, whatever the order of calls.
    #[test]
    fn volume_never_exceeds_the_limit(
        limits in proptest::collection::vec(any::<u8>(), 1..8),
        volumes in proptest::collection::vec(any::<u8>(), 1..8),
    ) {
        let model = RefCell::new(Es8311Model::new());
        let mut codec = Es8311::new(FakeI2c::new(&model));

        for (limit, volume) in limits.iter().zip(&volumes) {
            codec.set_max_volume(*limit).unwrap();
            prop_assert!(codec.volume().unwrap() <= *limit);
            codec.set_volume(*volume).unwrap();
            prop_assert_eq!(codec.volume().unwrap(), (*volume).min(*limit));
        }
    }

    /// A configuration derives `MCLK` as 256 times the sample rate without overflow.
    #[test]
    fn default_mclk_is_256_times_the_rate(rate in any::<u32>()) {
        let config = Config::new(rate);

        prop_assert_eq!(config.sample_rate_hz, rate);
        prop_assert_eq!(config.mclk_hz, rate.saturating_mul(256));
    }
}
