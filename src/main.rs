//! WS2812 NeoPixel LED template for the Teensy 4.1.
//!
//! Drives 8 strips of WS2812 LEDs via FlexIO with a simple
//! color-cycling animation. Blinks the built-in LED as a heartbeat.

#![no_std]
#![no_main]

mod leds;

use teensy4_panic as _;

#[rtic::app(device = teensy4_bsp, peripherals = true, dispatchers = [KPP])]
mod app {
    use board::t41 as my_board;
    use bsp::board;
    use imxrt_log as logging;
    use rtic_monotonics::systick::{Systick, *};
    use teensy4_bsp as bsp;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        led: board::Led,
        poller: logging::Poller,
        leds: crate::leds::LedStrips,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        let board::Resources {
            mut gpio2,
            pins,
            usb,
            ccm,
            ..
        } = my_board(cx.device);

        let poller = logging::log::usbd(usb, logging::Interrupts::Enabled).unwrap();
        let led = board::led(&mut gpio2, pins.p13);

        let leds = crate::leds::LedStrips::new(
            pins.p33, pins.p34, pins.p35, pins.p36, pins.p37, pins.p38, pins.p39, pins.p40, &ccm,
        );

        Systick::start(
            cx.core.SYST,
            board::ARM_FREQUENCY,
            rtic_monotonics::create_systick_token!(),
        );

        animate::spawn().unwrap();

        (Shared {}, Local { led, poller, leds })
    }

    /// Color-cycle animation: fill one pixel at a time through R, G, B, W.
    #[task(local = [led, leds])]
    async fn animate(cx: animate::Context) {
        use crate::leds::{LEDS_PER_STRIP, NUM_STRIPS};

        // Wait for USB enumeration before starting LED writes
        // (WS2812 bit-banging disables interrupts, blocking USB OTG1)
        Systick::delay(2000.millis()).await;

        let colors: [[u8; 4]; 4] = [
            [0, 255, 0, 0], // red
            [255, 0, 0, 0], // green
            [0, 0, 255, 0], // blue
            [0, 0, 0, 255], // white
        ];

        let mut strips;

        loop {
            cx.local.led.toggle();
            log::info!("animate: starting new cycle");

            for color in &colors {
                strips = [[[0u8; 4]; LEDS_PER_STRIP]; NUM_STRIPS];

                for y in 0..NUM_STRIPS {
                    for x in 0..LEDS_PER_STRIP {
                        strips[y][x] = *color;
                        cx.local.leds.write(&strips);
                        Systick::delay(50.millis()).await;
                    }
                }
            }
        }
    }

    #[task(binds = USB_OTG1, local = [poller])]
    fn log_over_usb(cx: log_over_usb::Context) {
        cx.local.poller.poll();
    }
}
