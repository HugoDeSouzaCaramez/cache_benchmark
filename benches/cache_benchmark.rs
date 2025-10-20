use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rand::seq::SliceRandom;
use rand::thread_rng;

const VEC_SIZE: usize = 10_000_000;

fn sequential_access(vec: &[i32]) -> i64 {
    let mut sum: i64 = 0;
    for &val in vec {
        sum += val as i64;
    }
    sum
}

fn random_access(vec: &[i32], indices: &[usize]) -> i64 {
    let mut sum: i64 = 0;
    for &index in indices {
        sum += vec[index] as i64;
    }
    sum
}

fn bench_cache_performance(c: &mut Criterion) {
    let vec: Vec<i32> = (0..VEC_SIZE as i32).collect();
    let mut indices: Vec<usize> = (0..VEC_SIZE).collect();
    indices.shuffle(&mut thread_rng());

    let mut group = c.benchmark_group("Cache Performance");

    group.bench_function("Sequential Access", |b| {
        b.iter(|| sequential_access(black_box(&vec)))
    });

    group.bench_function("Random Access", |b| {
        b.iter(|| random_access(black_box(&vec), black_box(&indices)))
    });

    group.finish();
}

criterion_group!(benches, bench_cache_performance);
criterion_main!(benches);