//! Run a single (possibly onboard) LED through a hue wheel.
#![no_std]
#![no_main]

// panic_handler
use esp_backtrace as _;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    // Initialize peripherals
    let hal = esp_hal::init(Default::default());
    let delay = esp_hal::delay::Delay::new();
    let rmt = esp_hal::rmt::Rmt::new(hal.RMT, Default::default()).unwrap();
    esp_log::init_uart!(hal);

    // On "WeAct ESP32-S3 N8R8" (only board I have) onboard LED is connected
    // to pin 48. If you have another board, you might need to change it
    let mut driver = esp2812rmt::Ws2812::<1>::new(&rmt, hal.GPIO48, hal.RMT_CH0).unwrap();

    // Loop onboard LED through hue wheel
    loop {
        for i in 0..6 {
            for ch in 0..255 {
                let rgb = match i {
                    0 => esp2812rmt::Rgb { r: 255, g: ch, b: 0 },
                    1 => esp2812rmt::Rgb { r: 255 - ch, g: 255, b: 0 },
                    2 => esp2812rmt::Rgb { r: 0, g: 255, b: ch },
                    3 => esp2812rmt::Rgb { r: 0, g: 255 - ch, b: 255 },
                    4 => esp2812rmt::Rgb { r: ch, g: 0, b: 255 },
                    _ => esp2812rmt::Rgb { r: 255, g: 0, b: 255 - ch },
                };
                if ch == 0 {
                    defmt::info!("Now at {},{},{}", rgb.r, rgb.g, rgb.b);
                }
                driver.write(&[rgb]).unwrap();
                delay.delay_millis(4);
            }
        }
    }
}
