#![no_std]
#![no_main]

use cortex_m_rt::entry;
use embassy_nrf::{mode::Mode, rng::{Instance, Rng}};
use embassy_time::{Duration, Instant};
use heapless::vec::Vec;
use microbit_bsp::{Microbit, display::Brightness};
use {defmt_rtt as _, panic_probe as _};

/// Length of a tick in milliseconds.
const UNIT: u64 = 28;

/// Time between display row refreshes.
const REFRESH_INTERVAL: Duration = Duration::from_millis(4);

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
    dash_ticks: 30,
    dot_ticks: 10,
    intermark_ticks: 10,
    interletter_ticks: 30,
};

/// State of the [Symbol] state machine.
#[derive(Clone, Copy)]
enum SymbolState {
    /// Waiting to start up.
    Init,
    /// Emitting a mark or space.
    Mark,
    /// Waiting for the next mark.
    Intermark,
    /// Waiting for the next letter.
    Interletter, 
}
use SymbolState::*;

/// A Morse Code symbol with associated blink state.
/// There is a state machine here.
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
    fn new<T: Instance, M: Mode>(rng: &mut Rng<T, M>, letter: u8) -> Self {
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
        let u = rng.blocking_next_u32();
        let tick = (u as usize) % (10 * UNIT as usize);
        Symbol { code, index: 0, tick, state: Init }
    }

    /// Advance this symbol by 1 tick. Return the pixel
    /// value for the current tick.
    fn advance(&mut self) -> bool {
        // Must change state.
        if self.tick == 0 {
            match self.state {
                Init => {
                    self.state = Mark;
                    self.tick = mark_ticks(self.code[0]);
                }
                Mark => {
                    self.index += 1;
                    if self.index >= self.code.len() {
                        self.state = Interletter;
                        self.tick = TIMINGS.interletter_ticks;
                    } else {
                        self.state = Intermark;
                        self.tick = TIMINGS.intermark_ticks;
                    }
                }
                Intermark => {
                    self.state = Mark;
                    self.tick = mark_ticks(self.code[self.index]);
                }
                Interletter => {
                    self.state = Mark;
                    self.index = 0;
                    self.tick =  mark_ticks(self.code[0]);
                }
            }
        }

        // Consume this tick, including when entering a new state.
        self.tick -= 1;
        match self.state {
            Mark => true,
            Init | Intermark | Interletter => false,
        }
    }
}


#[entry]
fn main() -> ! {
    let board = Microbit::default();

    let mut rng = Rng::new_blocking(board.rng);
    rng.set_bias_correction(true);

    let mut display = board.display;
    display.set_brightness(Brightness::MAX);

    let mut symbols: [[Symbol; 5]; 5] = core::array::from_fn(|r| {
        core::array::from_fn(|c| {
            Symbol::new(&mut rng, MESSAGE[r][c])
        })
    });

    loop {
        // Calculate time of next frame change.
        let next_tick = Instant::now() + Duration::from_millis(UNIT);

        // Update frame image.
        for (r, row) in symbols.iter_mut().enumerate() {
            for (c, symbol) in row.iter_mut().enumerate() {
                let b = symbol.advance();
                match b {
                    true => display.on(r, c),
                    false => display.off(r, c),
                }
            }
        }

        // Refresh rows of the display until ready for next.
        while Instant::now() < next_tick {
            display.render();
            embassy_time::block_for(REFRESH_INTERVAL);
        }
    }
}
