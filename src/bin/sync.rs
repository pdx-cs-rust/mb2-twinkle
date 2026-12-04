#![no_std]
#![no_main]

use mb2_twinkle::*;

use cortex_m_rt::entry;
use embassy_nrf::{mode::Mode, rng::{Instance, Rng}};
use embassy_time::{Duration, Instant};
use heapless::vec::Vec;
use microbit_bsp::{Microbit, display::Brightness};
use {defmt_rtt as _, panic_probe as _};

/// Time between display row refreshes. 4 ms / row = 50 fps.
const REFRESH_INTERVAL: Duration = Duration::from_millis(4);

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
    /// Time remaining in the current state, in ms.
    time: usize,
    /// Currently emitting / next emitting mark.
    index: usize,
}

/// Turn a mark value into a timing.
const fn mark_time(b: bool) -> usize {
    match b {
        false => TIMINGS.dot_ms,
        true => TIMINGS.dash_ms,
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
        let time = (u as usize) % (10 * TIMINGS.dot_ms);
        Symbol { code, index: 0, time, state: Init }
    }

    /// Advance this symbol by given ms. Return the pixel
    /// value for the current tick.
    fn advance(&mut self, ms: usize) -> bool {
        // Must change state.
        if self.time == 0 {
            match self.state {
                Init => {
                    self.state = Mark;
                    self.time = mark_time(self.code[0]);
                }
                Mark => {
                    self.index += 1;
                    if self.index >= self.code.len() {
                        self.state = Interletter;
                        self.time = TIMINGS.interletter_ms;
                    } else {
                        self.state = Intermark;
                        self.time = TIMINGS.intermark_ms;
                    }
                }
                Intermark => {
                    self.state = Mark;
                    self.time = mark_time(self.code[self.index]);
                }
                Interletter => {
                    self.state = Mark;
                    self.index = 0;
                    self.time =  mark_time(self.code[0]);
                }
            }
        }

        // Always advance the tick.
        self.time = self.time.saturating_sub(ms);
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

    let tick = TIMINGS.dot_ms / 10;

    loop {
        // Calculate time of next frame change.
        let advance = Duration::from_millis(tick as u64);
        let next_tick = Instant::now() + advance;

        // Update frame image.
        for (r, row) in symbols.iter_mut().enumerate() {
            for (c, symbol) in row.iter_mut().enumerate() {
                let b = symbol.advance(tick);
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
