#![no_std]
#![doc = include_str!("../README.md")]

use esp_hal::rmt::PulseCode;

mod rgb;
pub use rgb::{AsRgb, Rgb};

/// Tramsmission timings used to interact with LEDs.
/// Well-known ones are defined in [module](timing).
pub trait Timing {
    /// Frequency (in Hertz) implied by [`ZERO`](Self::ZERO),
    /// [`ONE`](Self::ONE) and [`RESET`](Self::RESET).
    const FREQ: u32;
    /// How to transmit a zero bit.
    const ZERO: PulseCode;
    /// How to transmit a one bit.
    const ONE: PulseCode;
    /// How to finish transmission.
    const RESET: PulseCode;
}
pub mod timing;

mod encoding;

mod ws2812;
pub use ws2812::Ws2812;
