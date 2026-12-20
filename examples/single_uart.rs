//! Control a single (possibly onboard) LED from serial console.
#![no_std]
#![no_main]

// panic_handler
use esp_backtrace as _;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    use core::fmt::Write;

    // Initialize peripherals
    let hal = esp_hal::init(Default::default());
    let rmt = esp_hal::rmt::Rmt::new(hal.RMT, Default::default()).unwrap();

    // On "WeAct ESP32-S3 N8R8" (only board I have) default UART output is on
    // pins 43 and 44. If you have another board, you might need to change them
    let mut uart = esp_hal::uart::Uart::new(hal.UART0, Default::default())
        .unwrap()
        .with_tx(hal.GPIO43)
        .with_rx(hal.GPIO44);

    // On "WeAct ESP32-S3 N8R8" (only board I have) onboard LED is connected
    // to pin 48. If you have another board, you might need to change it
    let mut driver = esp2812rmt::Ws2812::<1>::new(&rmt, hal.GPIO48, hal.RMT_CH0).unwrap();

    // Listen to commands
    writeln!(&mut uart, "Ready.").unwrap();
    let mut buffer = [0; 128];
    loop {
        // read a single line (up to a '\n')
        let mut at = 0;
        'read: loop {
            if at == buffer.len() {
                // buffer overflow
                break 'read;
            }
            let end = match uart.read(&mut buffer[at..]) {
                Ok(ok) => ok,
                Err(e) => {
                    writeln!(&mut uart, "Could not read line: {e:?}").unwrap();
                    continue 'read;
                }
            } + at;
            while at < end {
                if buffer[at] == b'\n' {
                    // found end of the string
                    break 'read;
                }
                at += 1;
            }
        }

        let line = match str::from_utf8(&buffer[..at]) {
            Ok(ok) => ok,
            Err(e) => {
                writeln!(&mut uart, "Could not parse line: {e:?}").unwrap();
                continue;
            }
        };
        let color = match color::parse_color(line) {
            Ok(ok) => ok,
            Err(e) => {
                writeln!(&mut uart, "\"{line}\" is not a valid color: {e:?}").unwrap();
                continue;
            }
        };
        writeln!(
            &mut uart,
            "Setting to {:?}",
            esp2812rmt::AsRgb::as_rgb(&color)
        )
        .unwrap();
        driver.write(&[color]).unwrap();
    }
}
