#![no_std]
#![no_main]

use mb2_twinkle::*;

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use embassy_executor::Spawner;
use embassy_nrf::rng::Rng;
use embassy_time::{Duration, Timer};
use heapless::vec::Vec;
use microbit_bsp::{Microbit, display::{Brightness, Frame}};
use {defmt_rtt as _, panic_probe as _};

/// Time between frame image updates.
const FRAME_INTERVAL: Duration = Duration::from_millis(10);

/// Current pixel values, with one bit per letter task.
static PIXELS: AtomicU32 = AtomicU32::new(0);

/// Wait for the given number of milliseconds.
async fn delay(ms: usize) {
    Timer::after_millis(ms as u64).await;
}

/// Update the pixel controlled by a letter task.
fn set_pixel(index: usize, on: bool) {
    let mask = 1u32 << index;
    let _ = match on {
        true => PIXELS.fetch_or(mask, Relaxed),
        false => PIXELS.fetch_and(!mask, Relaxed),
    };
}

/// Encode a letter: `false` for dot, `true` for dash.
fn letter_code(letter: u8) -> Vec<bool, 4> {
    let letter_index = (letter - b'A') as usize;
    MORSE[letter_index]
        .iter()
        .map(|&c| {
            match c {
                b'-' => true,
                b'.' => false,
                _ => panic!("unknown code symbol"),
            }
        })
        .collect()
}

/// Repeatedly blink a letter after its initial delay.
#[embassy_executor::task(pool_size = 25)]
async fn blink(index: usize, letter: u8, time: usize) {
    let code = letter_code(letter);
    delay(time).await;
    loop {
        for (i, &mark) in code.iter().enumerate() {
            if i > 0 {
                delay(TIMINGS.intermark_ms).await;
            }

            set_pixel(index, true);
            let time = match mark {
                false => TIMINGS.dot_ms,
                true => TIMINGS.dash_ms,
            };
            delay(time).await;
            set_pixel(index, false);
        }
        delay(TIMINGS.interletter_ms).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let board = Microbit::default();

    let mut rng = Rng::new_blocking(board.rng);
    rng.set_bias_correction(true);

    let mut display = board.display;
    display.set_brightness(Brightness::MAX);

    for (r, row) in MESSAGE.iter().enumerate() {
        for (c, &letter) in row.iter().enumerate() {
            let u = rng.blocking_next_u32();
            let time = (u as usize) % (10 * TIMINGS.dot_ms);
            spawner.spawn(blink(r * 5 + c, letter, time)).unwrap();
        }
    }

    loop {
        // Update frame image.
        let pixels = PIXELS.load(Relaxed);
        let mut frame = Frame::<5, 5>::empty();
        for index in 0..25 {
            if pixels & (1 << index) != 0 {
                frame.set(index % 5, index / 5);
            }
        }

        // Refresh the display until ready for the next frame.
        display.display(frame, FRAME_INTERVAL).await;
    }
}
