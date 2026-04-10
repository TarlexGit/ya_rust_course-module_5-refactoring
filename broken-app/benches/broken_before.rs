use criterion::{criterion_group, criterion_main, BatchSize, Criterion};

// --- BROKEN реализации (для замера «до» оптимизации) ---
// Эти функции воспроизводят исходные дефектные алгоритмы.

// Bug 1: O(n), unsafe get_unchecked — функционально то же самое что O(n) safe,
// но содержит undefined behaviour (off-by-one в исходном коде).
// Здесь воспроизводим без самого UB, чтобы замер был безопасным, но накладные расходы сравнимы.
fn broken_sum_even(values: &[i64]) -> i64 {
    let mut sum = 0i64;
    for i in 0..values.len() {
        let v = values[i];
        if v % 2 == 0 {
            sum += v;
        }
    }
    sum
}

// Bug 6: O(2^n) рекурсивный Фибоначчи без мемоизации.
// Используем n=20 (≈2^20 ≈ 1M рекурсивных вызовов) — n=32 даёт >4 млрд вызовов
// и делает один прогон criterion-а неприемлемо долгим.
fn broken_fib(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        n => broken_fib(n - 1) + broken_fib(n - 2),
    }
}

// Bug 7: O(n² log n) — Vec::contains (O(n)) + sort_unstable на каждой вставке.
fn broken_dedup(values: &[u64]) -> Vec<u64> {
    let mut out: Vec<u64> = Vec::new();
    for &v in values {
        if !out.contains(&v) {
            out.push(v);
            out.sort_unstable();
        }
    }
    out
}

fn bench_broken_sum_even(c: &mut Criterion) {
    let data: Vec<i64> = (0..50_000).collect();
    c.bench_function("sum_even_BEFORE", |b| b.iter(|| broken_sum_even(&data)));
}

fn bench_broken_fib(c: &mut Criterion) {
    // n=20 вместо n=32: алгоритмическая сложность O(2^n) одинакова,
    // но n=32 даёт >4 млрд вызовов за одну итерацию criterion.
    c.bench_function("slow_fib_BEFORE_n20", |b| b.iter(|| broken_fib(20)));
}

fn bench_broken_dedup(c: &mut Criterion) {
    let data: Vec<u64> = (0..5_000).flat_map(|n| [n, n]).collect();
    c.bench_function("slow_dedup_BEFORE", |b| {
        b.iter_batched(
            || data.clone(),
            |v| {
                let _ = broken_dedup(&v);
            },
            BatchSize::SmallInput,
        )
    });
}

criterion_group!(broken_benches, bench_broken_sum_even, bench_broken_fib, bench_broken_dedup);
criterion_main!(broken_benches);
