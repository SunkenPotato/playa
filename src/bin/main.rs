#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use core::cell::RefCell;
use core::f32::consts::PI;
use core::sync::atomic::{AtomicU32, Ordering};

use alloc::string::String;
use core::fmt::Write;
use critical_section::Mutex;
use embedded_graphics::Drawable;
use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::geometry::Point;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::iso_8859_9::{FONT_6X10, FONT_6X13_ITALIC};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::text::Text;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::i2c::master::{Config as I2cConfig, I2c};
use esp_hal::i2s::master::{Config as I2sConfig, I2s};
use esp_hal::interrupt::InterruptHandler;
use esp_hal::time::{Duration, Instant, Rate};
use esp_hal::timer::timg::TimerGroup;
use esp_hal::timer::{AnyTimer, PeriodicTimer, Timer};
use esp_hal::{Blocking, handler};
use esp_hal::{dma_buffers, main};
use libm::sinf;
use micromath::F32Ext;
use playa::setup_display;
use playa::synth::kick;
use ssd1306::mode::DisplayConfig;
use ssd1306::size::DisplaySize128x64;
use ssd1306::{I2CDisplayInterface, Ssd1306};

extern crate alloc;

// This creates a default app-descriptor required by the esp-idf bootloader.
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    esp_println::logger::init_logger_from_env();

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // These GPIO pins are in use by some feature of the module and should not be used.
    let _ = peripherals.GPIO6;
    let _ = peripherals.GPIO7;
    let _ = peripherals.GPIO8;
    let _ = peripherals.GPIO9;
    let _ = peripherals.GPIO10;
    let _ = peripherals.GPIO11;
    let _ = peripherals.GPIO16;
    let _ = peripherals.GPIO20;

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 98768);

    const F_COUNT: usize = 2205;
    const BUFFER_BYTES: usize = F_COUNT * 4;

    let (_, _, tx_buf, tx_desc) = dma_buffers!(8, 44100);
    let i2s = I2s::new(peripherals.I2S0, peripherals.DMA_I2S0, I2sConfig::default()).unwrap();
    let mut i2s_tx = i2s
        .i2s_tx
        .with_dout(peripherals.GPIO32)
        .with_bclk(peripherals.GPIO33)
        .with_ws(peripherals.GPIO25)
        .build(tx_desc);

    let mut disp = setup_display(peripherals.I2C0, peripherals.GPIO22, peripherals.GPIO23);

    let csty = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let text = Text::new("Playing Kick @ 500ms\nintvls", Point::new(0, 6), csty);

    text.draw(&mut disp);
    disp.flush().unwrap();

    let sample_rate = 44100.0;
    let frequency = 440.0;
    let phase_inc = 2.0 * PI * frequency / sample_rate; // Phase step per sample

    let mut transfer = i2s_tx.write_dma_circular(tx_buf).unwrap();
    let mut phase = 0.0f32;

    loop {
        transfer.push_with(|buf| {
            let frames = buf.len() / 4; // 16-bit stereo frame = 4 bytes (2 L + 2 R)

            for frame in 0..frames {
                let base = frame * 4;

                // Generate sample value (-32767 to 32767)
                let sample_val = (sinf(phase) * i16::MAX as f32) as i16;
                let sample_bytes = sample_val.to_le_bytes();

                // Left channel
                buf[base] = sample_bytes[0];
                buf[base + 1] = sample_bytes[1];
                // Right channel
                buf[base + 2] = sample_bytes[0];
                buf[base + 3] = sample_bytes[1];

                // Advance phase and wrap around 2*PI smoothly
                phase += phase_inc;
                if phase >= 2.0 * PI {
                    phase -= 2.0 * PI;
                }
            }

            buf.len()
        });
    }
}
