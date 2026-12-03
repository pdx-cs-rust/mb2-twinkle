#![no_std]
#![no_main]

use cortex_m_rt::entry;
use embassy_time::{Duration, Instant};
use heapless::vec::Vec;
use microbit_bsp::{Microbit, display::Brightness};
use {defmt_rtt as _, panic_probe as _};

/// Length of a tick in milliseconds.
const UNIT: u64 = 150;

/// Time between display row refreshes.
const REFRESH_INTERVAL: Duration = Duration::from_micros(500);

/// Hardcoded ASCII message.
const MESSAGE: [&[u8; 5]; 5] = [
    b"SANTA",
    b"BRING",
    b"QUIET",
    b"SNOWY",
    b"PEACE",
];

/// Morse code patterns, coded as ASCII for legibility.
const MORSE: [&[u8]; 26] = [
    b".-", b"-...", b"-.-.", b"-..", b".", b"..-.", b"--.",
    b"....", b"..", b".---", b"-.-", b".-..", b"--", b"-.",
    b"---", b".--.", b"--.-", b".-.", b"...", b"-", b"..-",
    b"...-", b".--", b"-..-", b"-.--", b"--..",
];

/// Lengths and spacings.
struct Timings {
    /// Dash length.
    dash_ticks: usize,
    /// Dot length.
    dot_ticks: usize,
    /// Inter-mark spacing.
    intermark_ticks: usize,
    /// Inter-letter spacing.
    interletter_ticks: usize,
}

const TIMINGS: Timings = Timings {
    dash_ticks: 3,
    dot_ticks: 1,
    intermark_ticks: 1,
    interletter_ticks: 3,
};

/// State of the [Symbol] state machine.
#[derive(Clone, Copy, Default)]
enum SymbolState {
    /// Emitting a mark or space.
    #[default]
    MARK,
    /// Waiting for the next mark.
    INTERMARK,
    /// Waiting for the next letter.
    INTERLETTER, 
}
use SymbolState::*;

/// A Morse Code symbol with associated blink state.
/// There is a state machine here.
#[derive(Default)]
struct Symbol {
    /// The code: `false` for dot, `true` for dash.
    code: Vec<bool, 4>,
    /// What the symbol is doing right now.
    state: SymbolState,
    /// Number of ticks remaining in the current state.
    tick: usize,
    /// Currently emitting / next emitting mark.
    index: usize,
}

/// Turn a mark value into a timing.
const fn mark_ticks(b: bool) -> usize {
    match b {
        false => TIMINGS.dot_ticks,
        true => TIMINGS.dash_ticks,
    }
}


impl Symbol {
    /// Make a new symbol for the given letter.
    fn new(letter: u8) -> Self {
        let letter_index = (letter - b'A') as usize;
        let code: Vec<bool, 4> = MORSE[letter_index]
            .iter()
            .map(|&c| {
                match c {
                    b'-' => true,
                    b'.' => false,
                    _ => panic!("unknown code symbol"),
                }
            })
            .collect();
        let tick = mark_ticks(code[0]);
        Symbol { code, index: 0, tick, state: MARK }
    }

    /// Advance this symbol by 1 tick. Return the pixel
    /// value for the current tick.
    fn advance(&mut self) -> bool {
        // Must change state.
        if self.tick == 0 {
            match self.state {
                MARK => {
                    self.index += 1;
                    if self.index >= self.code.len() {
                        self.state = INTERLETTER;
                        self.tick = TIMINGS.interletter_ticks;
                    } else {
                        self.state = INTERMARK;
                        self.tick = TIMINGS.intermark_ticks;
                    }
                }
                INTERMARK => {
                    self.state = MARK;
                    self.tick = mark_ticks(self.code[self.index]);
                }
                INTERLETTER => {
                    self.state = MARK;
                    self.index = 0;
                    self.tick =  mark_ticks(self.code[0]);
                }
            }
        }

        // Consume this tick, including when entering a new state.
        self.tick -= 1;
        let pixel = match self.state {
            MARK => true,
            INTERMARK | INTERLETTER => false,
        };
        pixel
    }
}


#[entry]
fn main() -> ! {
    let mut display = Microbit::default().display;
    display.set_brightness(Brightness::MAX);

    let mut symbols: [[Symbol; 5]; 5] = core::array::from_fn(|r| {
        core::array::from_fn(|c| {
            Symbol::new(MESSAGE[r][c])
        })
    });

    let mut next_tick = Instant::now();
    loop {
        next_tick += Duration::from_millis(UNIT);
        for r in 0..5 {
            for c in 0..5 {
                let b = symbols[r][c].advance();
                match b {
                    true => display.on(r, c),
                    false => display.off(r, c),
                }
            }
        }
        while Instant::now() < next_tick {
            display.render();
            let remaining = next_tick.saturating_duration_since(Instant::now());
            embassy_time::block_for(remaining.min(REFRESH_INTERVAL));
        }
    }
}
