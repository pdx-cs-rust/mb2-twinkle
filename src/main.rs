#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use heapless::vec::Vec;
use microbit_bsp::{Microbit, display::{Brightness, Frame}};
use {defmt_rtt as _, panic_probe as _};

const UNIT: u64 = 150;
const MESSAGE: &[u8; 25] = b"SANTABRINGQUIETSNOWYPEACE";
const MORSE: [&[u8]; 26] = [
    b".-", b"-...", b"-.-.", b"-..", b".", b"..-.", b"--.",
    b"....", b"..", b".---", b"-.-", b".-..", b"--", b"-.",
    b"---", b".--.", b"--.-", b".-.", b"...", b"-", b"..-",
    b"...-", b".--", b"-..-", b"-.--", b"--..",
];
static PIXELS: AtomicU32 = AtomicU32::new(0);

async fn delay(units: u64) {
    Timer::after_millis(units * UNIT).await;
}

fn set_pixel(index: usize, on: bool) {
    let mask = 1u32 << index;
    let _ = match on {
        true => PIXELS.fetch_or(mask, Relaxed),
        false => PIXELS.fetch_and(!mask, Relaxed),
    };
}

fn letter_code(letter: u8) -> Vec<bool, 4> {
    let mut result = Vec::new();
    let index = (letter - b'A') as usize;
    let code: &[u8] = MORSE.get(index).unwrap();
    for &c in code {
        match c {
            b'-' => result.push(true).unwrap(),
            b'.' => result.push(false).unwrap(),
            _ => panic!("unknown code symbol"),
        }
    }
    result
}

#[embassy_executor::task(pool_size = 25)]
async fn blink(index: usize, letter: u8) {
    let code = letter_code(letter);
    Timer::after_millis((index as u64 * 137) % 1700).await;
    loop {
        for &symbol in &code {
            // symbol time.
            set_pixel(index, true);
            let ticks = match symbol {
                true => 3,
                false => 1,
            };
            delay(ticks).await;

            // inter-symbol gap.
            set_pixel(index, false);
            delay(1).await;
        }
        delay(2).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let mut display = Microbit::default().display;
    display.set_brightness(Brightness::MAX);
    for (index, &letter) in MESSAGE.iter().enumerate() {
        spawner.spawn(blink(index, letter)).unwrap();
    }
    loop {
        let pixels = PIXELS.load(Relaxed);
        let mut frame = Frame::<5, 5>::empty();
        for index in 0..25 {
            if pixels & (1 << index) != 0 {
                frame.set(index % 5, index / 5);
            }
        }
        display.display(frame, Duration::from_millis(10)).await;
    }
}
