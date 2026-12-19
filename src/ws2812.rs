use core::marker::PhantomData;

use esp_hal::{
    Async, Blocking, DriverMode,
    gpio::interconnect::PeripheralOutput,
    rmt::{ConfigError, Rmt, TxChannel, TxConfig, TxError, TxInstance},
    time::Rate,
};

use crate::{AsRgb, Timing, encoding::Encoding, timing};

/// RMT-based driver for WS2812-like LEDs.
pub struct Ws2812<
    'ch,
    const LEDS: usize,
    T: Timing = timing::Ws2812<80_000_000>,
    DM: DriverMode = Blocking,
>(TxChannel<'ch, DM>, PhantomData<T>);

impl<'ch, const LEDS: usize, T: Timing, DM: DriverMode> Ws2812<'ch, LEDS, T, DM> {
    /// Extracts the inner channel used for driving LEDs.
    pub fn into_inner(self) -> TxChannel<'ch, DM> {
        self.0
    }

    /// Writes new colors to the channel. See [`write_async`](Self::write_async)
    /// for the asynchronous version.
    pub fn write(&mut self, data: &[impl AsRgb; LEDS]) -> Result<(), TxError> {
        let data = Encoding::new::<T>(data);
        self.0.transmit(data.pulses())
    }
}

impl<'ch, const LEDS: usize, T: Timing> Ws2812<'ch, LEDS, T, Blocking> {
    /// Creates new driver. See [`new_async`](Self::new_async)
    /// for the asynchronous version.
    pub fn new<DM: DriverMode>(
        rmt: &'ch Rmt<DM>,
        pin: impl PeripheralOutput<'ch>,
        channel: impl TxInstance + 'ch,
    ) -> Result<Self, ConfigError> {
        let config = TxConfig::default().with_tick_rate(Rate::from_hz(T::FREQ));
        let ch = rmt.tx_channel(channel, config)?;
        Ok(Self(ch.with_pin(pin), PhantomData))
    }
}

impl<'ch, const LEDS: usize, T: Timing> Ws2812<'ch, LEDS, T, Async> {
    /// Creates new driver. See [`new`](Self::new) for the blocking version.
    pub fn new_async(
        rmt: &'ch Rmt<Async>,
        pin: impl PeripheralOutput<'ch>,
        channel: impl TxInstance + 'ch,
    ) -> Result<Self, ConfigError> {
        let config = TxConfig::default().with_tick_rate(Rate::from_hz(T::FREQ));
        let ch = rmt.async_tx_channel(channel, config)?;
        Ok(Self(ch.with_pin(pin), PhantomData))
    }

    /// Writes new colors to the channel. See [`write`](Self::write)
    /// for the blocking version.
    pub async fn write_async(&mut self, data: &[impl AsRgb; LEDS]) -> Result<(), TxError> {
        let data = Encoding::new::<T>(data);
        self.0.transmit_async(data.pulses()).await
    }
}
