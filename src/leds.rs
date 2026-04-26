use bsp::ral;
use teensy4_bsp as bsp;
use ws2812_flexio::{IntoPixelStream, WS2812Driver};

pub const NUM_STRIPS: usize = 8;
pub const LEDS_PER_STRIP: usize = 16;

pub struct LedStrips;

impl LedStrips {
    /// Takes ownership of all 8 LED pins + control pins, configures FlexIO clocks.
    pub fn new(
        _p33: bsp::pins::t41::P33,
        _p34: bsp::pins::t41::P34,
        _p35: bsp::pins::t41::P35,
        _p36: bsp::pins::t41::P36,
        _p37: bsp::pins::t41::P37,
        _p38: bsp::pins::t41::P38,
        _p39: bsp::pins::t41::P39,
        _p40: bsp::pins::t41::P40,
        ccm: &ral::ccm::CCM,
    ) -> Self {
        // Configure FlexIO1 clock to 16MHz (PLL3=480MHz / 5 / 6 = 16MHz)
        ral::modify_reg!(ral::ccm, ccm, CDCDR,
            FLEXIO1_CLK_SEL: FLEXIO1_CLK_SEL_3,
            FLEXIO1_CLK_PRED: FLEXIO1_CLK_PRED_4,
            FLEXIO1_CLK_PODF: DIVIDE_6
        );

        // Configure FlexIO2/3 clock to 16MHz (PLL3=480MHz / 5 / 6 = 16MHz)
        ral::modify_reg!(ral::ccm, ccm, CSCMR2,
            FLEXIO2_CLK_SEL: FLEXIO2_CLK_SEL_3
        );
        ral::modify_reg!(ral::ccm, ccm, CS1CDR,
            FLEXIO2_CLK_PRED: FLEXIO2_CLK_PRED_4,
            FLEXIO2_CLK_PODF: DIVIDE_6
        );

        log::info!("WS2812 LED strips initialized");
        Self
    }

    /// Write all 8 strips via FlexIO, time-multiplexed in 4 batches.
    pub fn write(&mut self, strips: &[[[u8; 4]; LEDS_PER_STRIP]; NUM_STRIPS]) {
        // Batch 0: Strip 0 via pin 33 (FlexIO1)
        {
            let flexio1 = unsafe { ral::flexio::FLEXIO1::instance() };
            let pins: (bsp::pins::t41::P33,) = unsafe { core::mem::zeroed() };
            if let Ok(mut d) = WS2812Driver::init(flexio1, pins) {
                d.write([&mut strips[0].into_pixel_stream()]);
            }
            disconnect_batch_0();
        }

        // Batch 1: Strips 1-2 via pins 34-35 (FlexIO3)
        {
            let flexio3 = unsafe { ral::flexio::FLEXIO3::instance() };
            let pins: (bsp::pins::t41::P34, bsp::pins::t41::P35) = unsafe { core::mem::zeroed() };
            if let Ok(mut d) = WS2812Driver::init(flexio3, pins) {
                d.write([
                    &mut strips[1].into_pixel_stream(),
                    &mut strips[2].into_pixel_stream(),
                ]);
            }
            disconnect_batch_1();
        }

        // Batch 2: Strips 3-5 via pins 36-38 (FlexIO3)
        {
            let flexio3 = unsafe { ral::flexio::FLEXIO3::instance() };
            let pins: (
                bsp::pins::t41::P36,
                bsp::pins::t41::P37,
                bsp::pins::t41::P38,
            ) = unsafe { core::mem::zeroed() };
            if let Ok(mut d) = WS2812Driver::init(flexio3, pins) {
                d.write([
                    &mut strips[3].into_pixel_stream(),
                    &mut strips[4].into_pixel_stream(),
                    &mut strips[5].into_pixel_stream(),
                ]);
            }
            disconnect_batch_2();
        }

        // Batch 3: Strips 6-7 via pins 39-40 (FlexIO3)
        {
            let flexio3 = unsafe { ral::flexio::FLEXIO3::instance() };
            let pins: (bsp::pins::t41::P39, bsp::pins::t41::P40) = unsafe { core::mem::zeroed() };
            if let Ok(mut d) = WS2812Driver::init(flexio3, pins) {
                d.write([
                    &mut strips[6].into_pixel_stream(),
                    &mut strips[7].into_pixel_stream(),
                ]);
            }
            disconnect_batch_3();
        }
    }
}

/// Pin 33: GPIO_EMC_07 → GPIO4 bit 7
fn disconnect_batch_0() {
    unsafe {
        use bsp::hal::iomuxc::pads::gpio_emc::GPIO_EMC_07;
        GPIO_EMC_07::set_alternate(5);
        GPIO_EMC_07::clear_sion();
        let gpio4 = ral::gpio::GPIO4::instance();
        ral::modify_reg!(ral::gpio, &gpio4, GDIR, |v| v | (1 << 7));
        ral::modify_reg!(ral::gpio, &gpio4, DR, |v| v & !(1 << 7));
    }
}

/// Pins 34-35: GPIO_B1_00/01 → GPIO2 bits 16/17
fn disconnect_batch_1() {
    unsafe {
        use bsp::hal::iomuxc::pads::gpio_b1::{GPIO_B1_00, GPIO_B1_01};
        GPIO_B1_00::set_alternate(5);
        GPIO_B1_00::clear_sion();
        GPIO_B1_01::set_alternate(5);
        GPIO_B1_01::clear_sion();
        let gpio2 = ral::gpio::GPIO2::instance();
        ral::modify_reg!(ral::gpio, &gpio2, GDIR, |v| v | (1 << 16) | (1 << 17));
        ral::modify_reg!(ral::gpio, &gpio2, DR, |v| v & !((1 << 16) | (1 << 17)));
    }
}

/// Pins 36-38: GPIO_B1_02/03 → GPIO2 bits 18/19, GPIO_AD_B1_12 → GPIO1 bit 28
fn disconnect_batch_2() {
    unsafe {
        use bsp::hal::iomuxc::pads::gpio_ad_b1::GPIO_AD_B1_12;
        use bsp::hal::iomuxc::pads::gpio_b1::{GPIO_B1_02, GPIO_B1_03};
        GPIO_B1_02::set_alternate(5);
        GPIO_B1_02::clear_sion();
        GPIO_B1_03::set_alternate(5);
        GPIO_B1_03::clear_sion();
        GPIO_AD_B1_12::set_alternate(5);
        GPIO_AD_B1_12::clear_sion();
        let gpio2 = ral::gpio::GPIO2::instance();
        ral::modify_reg!(ral::gpio, &gpio2, GDIR, |v| v | (1 << 18) | (1 << 19));
        ral::modify_reg!(ral::gpio, &gpio2, DR, |v| v & !((1 << 18) | (1 << 19)));
        let gpio1 = ral::gpio::GPIO1::instance();
        ral::modify_reg!(ral::gpio, &gpio1, GDIR, |v| v | (1 << 28));
        ral::modify_reg!(ral::gpio, &gpio1, DR, |v| v & !(1 << 28));
    }
}

/// Pins 39-40: GPIO_AD_B1_13 → GPIO1 bit 29, GPIO_AD_B1_04 → GPIO1 bit 20
fn disconnect_batch_3() {
    unsafe {
        use bsp::hal::iomuxc::pads::gpio_ad_b1::{GPIO_AD_B1_04, GPIO_AD_B1_13};
        GPIO_AD_B1_13::set_alternate(5);
        GPIO_AD_B1_13::clear_sion();
        GPIO_AD_B1_04::set_alternate(5);
        GPIO_AD_B1_04::clear_sion();
        let gpio1 = ral::gpio::GPIO1::instance();
        ral::modify_reg!(ral::gpio, &gpio1, GDIR, |v| v | (1 << 29) | (1 << 20));
        ral::modify_reg!(ral::gpio, &gpio1, DR, |v| v & !((1 << 29) | (1 << 20)));
    }
}
