//! # Another Game - CSES 2208: Self-Contained Single-File Submission
//!
//! This binary reads input from standard input, processes the games using the stream reduction
//! algorithm, and writes the output to standard output using a buffered writer.
//! All solver implementations are inlined to support direct submission to the CSES platform
//! without external module resolution errors.

use std::io::{self, Read, Write};

// ── Game Logic & Core Algorithms ───────────────────────────────────────────────

/// Represents the winning outcome of the game for either the first or second player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameOutcome {
    FirstPlayerWins,
    SecondPlayerWins,
}

impl GameOutcome {
    /// Formats the outcome as a string slice compatible with CSES output expectations.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::FirstPlayerWins => "first",
            Self::SecondPlayerWins => "second",
        }
    }
}

/// Algorithm A: Slice-based Tail-Recursive Parity Check (Pure Functional Paradigm)
///
/// Exposes the recursive check using slice pattern matching.
pub fn solve_recursive(sequence_slice: &[u32]) -> GameOutcome {
    solve_recursive_accumulator(sequence_slice, GameOutcome::SecondPlayerWins)
}

/// Tail-recursive helper function that propagates the accumulated game outcome.
fn solve_recursive_accumulator(sequence_slice: &[u32], current_accumulator: GameOutcome) -> GameOutcome {
    match sequence_slice {
        [] => current_accumulator,
        [head_cardinality, tail_sequence @ ..] => {
            let is_odd_cardinality = (*head_cardinality & 1) != 0;
            if is_odd_cardinality {
                GameOutcome::FirstPlayerWins
            } else {
                solve_recursive_accumulator(tail_sequence, current_accumulator)
            }
        }
    }
}

/// Algorithm B: Zero-Allocation Stream State-Reduction (High-Performance Fold Paradigm)
///
/// Folds the sequence of heap cardinalities using a bitwise OR operation to check if
/// at least one heap has an odd size.
pub fn solve_stream_reduction<I>(sequence_stream: I) -> GameOutcome
where
    I: IntoIterator<Item = u32>,
{
    let accumulated_bitwise_or = sequence_stream
        .into_iter()
        .fold(0u32, |state_accumulator, element_cardinality| {
            state_accumulator | element_cardinality
        });

    let has_odd_cardinality = (accumulated_bitwise_or & 1) != 0;
    if has_odd_cardinality {
        GameOutcome::FirstPlayerWins
    } else {
        GameOutcome::SecondPlayerWins
    }
}

/// Alternative Algorithmic Variant: Short-Circuiting Iterator Search
///
/// Uses the declarative `.any()` combinator to terminate as soon as an odd size is found.
pub fn solve_iterator_search<I>(sequence_stream: I) -> GameOutcome
where
    I: IntoIterator<Item = u32>,
{
    let has_odd_cardinality = sequence_stream
        .into_iter()
        .any(|element_cardinality| (element_cardinality & 1) != 0);

    if has_odd_cardinality {
        GameOutcome::FirstPlayerWins
    } else {
        GameOutcome::SecondPlayerWins
    }
}

// ── Fast I/O Scanner & Execution Driver ────────────────────────────────────────

/// A high-performance, declarative iterator-based byte scanner.
/// It reads the entire standard input into a contiguous byte sequence
/// and yields parsed 32-bit unsigned integers on demand.
struct FastInputScanner {
    input_buffer: Vec<u8>,
    buffer_cursor: usize,
}

impl FastInputScanner {
    /// Creates a new `FastInputScanner` by reading standard input to its end.
    fn new() -> Self {
        let mut input_buffer = Vec::new();
        io::stdin()
            .read_to_end(&mut input_buffer)
            .expect("Failed to read from standard input");
        Self {
            input_buffer,
            buffer_cursor: 0,
        }
    }
}

impl Iterator for FastInputScanner {
    type Item = u32;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        // Skip leading whitespace bytes (ASCII <= 32)
        while self.buffer_cursor < self.input_buffer.len()
            && self.input_buffer[self.buffer_cursor] <= b' '
        {
            self.buffer_cursor += 1;
        }

        if self.buffer_cursor >= self.input_buffer.len() {
            return None;
        }

        let mut parsed_integer = 0u32;
        while self.buffer_cursor < self.input_buffer.len()
            && self.input_buffer[self.buffer_cursor] > b' '
        {
            parsed_integer = parsed_integer * 10 + (self.input_buffer[self.buffer_cursor] - b'0') as u32;
            self.buffer_cursor += 1;
        }

        Some(parsed_integer)
    }
}

fn main() -> io::Result<()> {
    let mut input_scanner = FastInputScanner::new();
    let mut output_writer = io::BufWriter::new(io::stdout().lock());

    // Parse the total number of test cases.
    if let Some(test_case_count) = input_scanner.next() {
        for _ in 0..test_case_count {
            if let Some(heap_cardinality) = input_scanner.next() {
                // Construct a borrowing adapter that streams the next `heap_cardinality` elements.
                let sequence_stream = input_scanner.by_ref().take(heap_cardinality as usize);
                
                // Evaluate the game outcome using the functional stream reduction algorithm.
                let game_outcome = solve_stream_reduction(sequence_stream);
                
                // Output the result.
                writeln!(output_writer, "{}", game_outcome.as_str())?;
            }
        }
    }

    output_writer.flush()?;
    Ok(())
}
