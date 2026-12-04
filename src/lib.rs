#![no_std]

/// Hardcoded ASCII message.
pub const MESSAGE: [&[u8; 5]; 5] = [
    b"SANTA",
    b"BRING",
    b"QUIET",
    b"SNOWY",
    b"PEACE",
];

/// Morse code patterns, coded as ASCII for legibility.
pub const MORSE: [&[u8]; 26] = [
    b".-", b"-...", b"-.-.", b"-..", b".", b"..-.", b"--.",
    b"....", b"..", b".---", b"-.-", b".-..", b"--", b"-.",
    b"---", b".--.", b"--.-", b".-.", b"...", b"-", b"..-",
    b"...-", b".--", b"-..-", b"-.--", b"--..",
];

/// Lengths and spacings.
pub struct Timings {
    /// Dash length.
    pub dash_ms: usize,
    /// Dot length.
    pub dot_ms: usize,
    /// Inter-mark spacing.
    pub intermark_ms: usize,
    /// Inter-letter spacing.
    pub interletter_ms: usize,
}

impl Timings {
    const fn timings(wpm: usize) -> Self {
        Self {
            dot_ms: 1200 / wpm,
            dash_ms: 3600 / wpm,
            intermark_ms: 1200 / wpm,
            interletter_ms: 3600 / wpm,
        }
    }
}

pub const TIMINGS: Timings = Timings::timings(5);
