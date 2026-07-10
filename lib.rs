//! # Another Game - CSES 2208
//!
//! This library provides modular, functional, and mathematically verified implementations
//! to solve the CSES 2208 "Another Game" problem.
//!
//! The solution is based on impartial game theory under the normal play convention.
//! An impartial game state is a P-position (losing for the active player) if and only if
//! all heap cardinalities are even. It is an N-position (winning for the active player)
//! if at least one heap cardinality is odd.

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
/// This implementation uses slice pattern matching (`[head, tail @ ..]`) to recursively
/// inspect the sequence of heap cardinalities. It utilizes a tail-recursive helper function
/// with an accumulator parameter, matching the pure functional accumulator-passing style.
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
                // Short-circuit: if any heap has an odd cardinality, the first player wins.
                GameOutcome::FirstPlayerWins
            } else {
                // Continue recursion with the remaining slice.
                solve_recursive_accumulator(tail_sequence, current_accumulator)
            }
        }
    }
}

/// Algorithm B: Zero-Allocation Stream State-Reduction (High-Performance Fold Paradigm)
///
/// This implementation processes a stream of heap cardinalities using a bitwise OR accumulator.
/// Since `(x_1 | x_2 | ... | x_n) & 1 != 0` evaluates to true if and only if at least one element is odd,
/// we can fold the stream into a single state vector of 32-bits without allocating any heap memory.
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
/// This function uses the standard declarative `.any` combinator to short-circuit
/// the evaluation as soon as an odd cardinality is identified.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_sequence() {
        let empty_cardinalities: [u32; 0] = [];
        assert_eq!(solve_recursive(&empty_cardinalities), GameOutcome::SecondPlayerWins);
        assert_eq!(solve_stream_reduction(empty_cardinalities), GameOutcome::SecondPlayerWins);
        assert_eq!(solve_iterator_search(empty_cardinalities), GameOutcome::SecondPlayerWins);
    }

    #[test]
    fn test_single_heap_even() {
        let single_even = [42];
        assert_eq!(solve_recursive(&single_even), GameOutcome::SecondPlayerWins);
        assert_eq!(solve_stream_reduction(single_even), GameOutcome::SecondPlayerWins);
        assert_eq!(solve_iterator_search(single_even), GameOutcome::SecondPlayerWins);
    }

    #[test]
    fn test_single_heap_odd() {
        let single_odd = [13];
        assert_eq!(solve_recursive(&single_odd), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_stream_reduction(single_odd), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_iterator_search(single_odd), GameOutcome::FirstPlayerWins);
    }

    #[test]
    fn test_all_even_cardinalities() {
        let even_sequence = [2, 4, 8, 16, 32, 64];
        assert_eq!(solve_recursive(&even_sequence), GameOutcome::SecondPlayerWins);
        assert_eq!(solve_stream_reduction(even_sequence), GameOutcome::SecondPlayerWins);
        assert_eq!(solve_iterator_search(even_sequence), GameOutcome::SecondPlayerWins);
    }

    #[test]
    fn test_all_odd_cardinalities() {
        let odd_sequence = [1, 3, 5, 7, 9];
        assert_eq!(solve_recursive(&odd_sequence), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_stream_reduction(odd_sequence), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_iterator_search(odd_sequence), GameOutcome::FirstPlayerWins);
    }

    #[test]
    fn test_mixed_cardinalities_odd_at_end() {
        let mixed_sequence = [2, 4, 6, 8, 9];
        assert_eq!(solve_recursive(&mixed_sequence), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_stream_reduction(mixed_sequence), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_iterator_search(mixed_sequence), GameOutcome::FirstPlayerWins);
    }

    #[test]
    fn test_mixed_cardinalities_odd_at_start() {
        let mixed_sequence = [3, 4, 6, 8, 10];
        assert_eq!(solve_recursive(&mixed_sequence), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_stream_reduction(mixed_sequence), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_iterator_search(mixed_sequence), GameOutcome::FirstPlayerWins);
    }

    #[test]
    fn test_large_constraints() {
        let large_even_sequence = [1_000_000_000, 1_000_000_002, 1_000_000_004];
        assert_eq!(solve_recursive(&large_even_sequence), GameOutcome::SecondPlayerWins);
        assert_eq!(solve_stream_reduction(large_even_sequence), GameOutcome::SecondPlayerWins);
        assert_eq!(solve_iterator_search(large_even_sequence), GameOutcome::SecondPlayerWins);

        let large_mixed_sequence = [1_000_000_000, 1_000_000_003, 1_000_000_004];
        assert_eq!(solve_recursive(&large_mixed_sequence), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_stream_reduction(large_mixed_sequence), GameOutcome::FirstPlayerWins);
        assert_eq!(solve_iterator_search(large_mixed_sequence), GameOutcome::FirstPlayerWins);
    }
}
