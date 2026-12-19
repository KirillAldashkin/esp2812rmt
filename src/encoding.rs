use crate::{AsRgb, PulseCode, Timing};

#[repr(C)]
pub struct Encoding<const COLORS: usize> {
    pub colors: [[[PulseCode; 8]; 3]; COLORS],
    pub reset: PulseCode,
}

impl<const COLORS: usize> Encoding<COLORS> {
    pub fn new<T: Timing>(data: &[impl AsRgb; COLORS]) -> Self {
        fn encode_byte<T: Timing>(value: u8) -> [PulseCode; 8] {
            core::array::from_fn(|i| {
                if value & (0x80 >> i) == 0 {
                    T::ZERO
                } else {
                    T::ONE
                }
            })
        }

        Self {
            colors: core::array::from_fn(|led| {
                let rgb = data[led].as_rgb();
                [
                    encode_byte::<T>(rgb.g),
                    encode_byte::<T>(rgb.r),
                    encode_byte::<T>(rgb.b),
                ]
            }),
            reset: T::RESET,
        }
    }

    pub fn pulses(&self) -> &[PulseCode] {
        unsafe { core::slice::from_raw_parts(core::ptr::from_ref(self).cast(), COLORS * 24 + 1) }
    }
}
