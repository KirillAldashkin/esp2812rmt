//! Control a single (possibly onboard) LED from serial console.
#![no_std]
#![no_main]

// panic_handler
use esp_backtrace as _;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    // Initialize peripherals
    let hal = esp_hal::init(Default::default());
    let rmt = esp_hal::rmt::Rmt::new(hal.RMT, Default::default()).unwrap();
    let mut rx = esp_log::init_uart_split!(hal);

    // On "WeAct ESP32-S3 N8R8" (only board I have) onboard LED is connected
    // to pin 48. If you have another board, you might need to change it
    let mut driver = esp2812rmt::Ws2812::<1>::new(&rmt, hal.GPIO48, hal.RMT_CH0).unwrap();

    // Listen to commands
    log::info!("Ready.");
    let mut buffer = [0; 128];
    loop {
        // read a single line (up to a '\n')
        let mut at = 0;
        'read: loop {
            if at == buffer.len() {
                // buffer overflow
                break 'read;
            }
            let Ok(end) = rx.read(&mut buffer[at..]).map(|x| x + at) else {
                log::error!("Could not read line");
                continue 'read;
            };
            while at < end {
                if buffer[at] == b'\n' {
                    // found end of the string
                    break 'read;
                }
                at += 1;
            }
        }

        let Ok(line) = str::from_utf8(&buffer[..at]) else {
            log::error!("Could not parse line");
            continue;
        };
        let Ok(color) = color::parse_color(line) else {
            log::error!("\"{line}\" is not a valid color");
            continue;
        };
        let rgb = esp2812rmt::AsRgb::as_rgb(&color);
        log::info!("Setting to {rgb:?}");
        driver.write(&[color]).unwrap();
    }
}
