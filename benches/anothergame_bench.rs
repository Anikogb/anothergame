use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use anothergame::{solve_iterator_search, solve_recursive, solve_stream_reduction};

/// Generates a sequence where all heap cardinalities are even (worst-case for all algorithms).
fn generate_all_even_sequence(cardinality: usize) -> Vec<u32> {
    (0..cardinality).map(|value| (value * 2 + 2) as u32).collect()
}

/// Generates a sequence where the first element is odd (best-case for short-circuiting algorithms).
fn generate_odd_at_start_sequence(cardinality: usize) -> Vec<u32> {
    let mut sequence_vector = generate_all_even_sequence(cardinality);
    if !sequence_vector.is_empty() {
        sequence_vector[0] = 1;
    }
    sequence_vector
}

/// Generates a sequence where only the last element is odd (worst-case for short-circuiting algorithms).
fn generate_odd_at_end_sequence(cardinality: usize) -> Vec<u32> {
    let mut sequence_vector = generate_all_even_sequence(cardinality);
    if !sequence_vector.is_empty() {
        let last_index = cardinality - 1;
        sequence_vector[last_index] = 1;
    }
    sequence_vector
}

fn benchmark_algorithms(c: &mut Criterion) {
    let mut group = c.benchmark_group("Game Parity Check");
    let input_sizes = [100usize, 1000usize, 10000usize];

    for &size in &input_sizes {
        // ----------------------------------------------------
        // SCENARIO 1: All Even (No odd element, must scan all)
        // ----------------------------------------------------
        let all_even_data = generate_all_even_sequence(size);

        group.bench_with_input(
            BenchmarkId::new("Recursive_AllEven", size),
            &all_even_data,
            |b, data| {
                b.iter(|| solve_recursive(black_box(data)))
            },
        );

        group.bench_with_input(
            BenchmarkId::new("StreamReduction_AllEven", size),
            &all_even_data,
            |b, data| {
                b.iter(|| solve_stream_reduction(black_box(data.clone())))
            },
        );

        group.bench_with_input(
            BenchmarkId::new("IteratorSearch_AllEven", size),
            &all_even_data,
            |b, data| {
                b.iter(|| solve_iterator_search(black_box(data.clone())))
            },
        );

        // ----------------------------------------------------
        // SCENARIO 2: Odd at Start (Short-circuits immediately)
        // ----------------------------------------------------
        let odd_start_data = generate_odd_at_start_sequence(size);

        group.bench_with_input(
            BenchmarkId::new("Recursive_OddStart", size),
            &odd_start_data,
            |b, data| {
                b.iter(|| solve_recursive(black_box(data)))
            },
        );

        group.bench_with_input(
            BenchmarkId::new("StreamReduction_OddStart", size),
            &odd_start_data,
            |b, data| {
                b.iter(|| solve_stream_reduction(black_box(data.clone())))
            },
        );

        group.bench_with_input(
            BenchmarkId::new("IteratorSearch_OddStart", size),
            &odd_start_data,
            |b, data| {
                b.iter(|| solve_iterator_search(black_box(data.clone())))
            },
        );

        // ----------------------------------------------------
        // SCENARIO 3: Odd at End (Short-circuits at the end)
        // ----------------------------------------------------
        let odd_end_data = generate_odd_at_end_sequence(size);

        group.bench_with_input(
            BenchmarkId::new("Recursive_OddEnd", size),
            &odd_end_data,
            |b, data| {
                b.iter(|| solve_recursive(black_box(data)))
            },
        );

        group.bench_with_input(
            BenchmarkId::new("StreamReduction_OddEnd", size),
            &odd_end_data,
            |b, data| {
                b.iter(|| solve_stream_reduction(black_box(data.clone())))
            },
        );

        group.bench_with_input(
            BenchmarkId::new("IteratorSearch_OddEnd", size),
            &odd_end_data,
            |b, data| {
                b.iter(|| solve_iterator_search(black_box(data.clone())))
            },
        );
    }

    group.finish();
}

criterion_group!(benches, benchmark_algorithms);
criterion_main!(benches);
