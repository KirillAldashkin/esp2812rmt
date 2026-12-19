//! Well-known [timings](super::Timing) for various LEDs.

use esp_hal::{gpio::Level, rmt::PulseCode};

/// Timing for the regular WS2812 LEDs.
pub struct Ws2812<const HZ: u32>;

impl<const HZ: u32> super::Timing for Ws2812<HZ> {
    const FREQ: u32 = HZ;

    const ZERO: PulseCode = PulseCode::new(
        Level::High,
        as_ticks(HZ, 400),
        Level::Low,
        as_ticks(HZ, 850),
    );

    const ONE: PulseCode = PulseCode::new(
        Level::High,
        as_ticks(HZ, 800),
        Level::Low,
        as_ticks(HZ, 450),
    );

    const RESET: PulseCode = PulseCode::new(
        Level::High,
        as_ticks(HZ, 25000),
        Level::Low,
        as_ticks(HZ, 25000),
    );
}

const fn as_ticks(hz: u32, ns: u128) -> u16 {
    let ticks = hz as u128 * ns / 1_000_000_000;
    if ticks == 0 || ticks > u16::MAX as u128 {
        panic!("Could not convert nanoseconds into u16 ticks")
    }
    ticks as u16
}
