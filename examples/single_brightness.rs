//! Run a single (possibly onboard) LED through brightness of simple colors.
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

    // On "WeAct ESP32-S3 N8R8" and "ESP32-S3-DevKitC-1 v1.0" onboard LED is
    // connected to pin 48. If you have another board, you have to change it
    let mut driver = esp2812rmt::Ws2812::<1>::new(&rmt, hal.GPIO48, hal.RMT_CH0).unwrap();

    // Loop onboard LED through brightness
    loop {
        for i in 0..7 {
            for ch in 0..=255 {
                let rgb = match i {
                    // red
                    0 => esp2812rmt::Rgb { r: ch, g: 0, b: 0 },
                    // green
                    1 => esp2812rmt::Rgb { r: 0, g: ch, b: 0 },
                    // blue
                    2 => esp2812rmt::Rgb { r: 0, g: 0, b: ch },
                    // yellow (red + green)
                    3 => esp2812rmt::Rgb { r: ch, g: ch, b: 0 },
                    // magenta (red + blue)
                    4 => esp2812rmt::Rgb { r: ch, g: 0, b: ch },
                    // cyan (green + blue)
                    5 => esp2812rmt::Rgb { r: 0, g: ch, b: ch },
                    // white (red + green + blue)
                    _ => esp2812rmt::Rgb { r: ch, g: ch, b: ch },
                };
                if ch == 255 {
                    esp_println::println!("Now at {rgb:?}");
                }
                driver.write(&[rgb]).unwrap();
                delay.delay_millis(4);
            }
        }
    }
}
