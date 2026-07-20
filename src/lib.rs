#![no_std]

pub mod synth;

use embedded_graphics::{draw_target::DrawTarget, pixelcolor::BinaryColor};
use esp_hal::{
    Blocking,
    dma::{DmaChannelFor, DmaTransferTxCircular},
    dma_buffers,
    gpio::interconnect::{PeripheralInput, PeripheralOutput},
    i2c::master::{Config as I2cConfig, I2c, Instance as I2cInstance},
    i2s::{
        AnyI2s,
        master::{Config as I2sConfig, I2s, I2sTx, Instance as I2sInstance},
    },
    time::Rate,
};
use ssd1306::{
    I2CDisplayInterface, Ssd1306,
    mode::{BufferedGraphicsMode, DisplayConfig},
    prelude::I2CInterface,
    size::DisplaySize128x64,
};

pub fn setup_display<'d>(
    i2c: impl I2cInstance + 'd,
    scl: impl PeripheralInput<'d> + PeripheralOutput<'d>,
    sda: impl PeripheralInput<'d> + PeripheralOutput<'d>,
) -> Ssd1306<
    I2CInterface<I2c<'d, Blocking>>,
    DisplaySize128x64,
    BufferedGraphicsMode<DisplaySize128x64>,
> {
    let mut i2c = I2c::new(i2c, I2cConfig::default())
        .unwrap()
        .with_scl(scl)
        .with_sda(sda);

    for addr in 0..128 {
        if i2c.write(addr, &[]).is_ok() {
            log::info!("I2C Device at 0x{addr:x}");
        }
    }

    let interface = I2CDisplayInterface::new_alternate_address(i2c);

    let mut disp = Ssd1306::new(
        interface,
        DisplaySize128x64,
        ssd1306::rotation::DisplayRotation::Rotate0,
    )
    .into_buffered_graphics_mode();

    disp.init().unwrap();
    disp.clear(BinaryColor::Off).unwrap();
    disp
}
