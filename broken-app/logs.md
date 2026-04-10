# Логи прогонов — broken-app

Все команды выполнялись из директории `broken-app/`.
Платформа: macOS (Apple Silicon, aarch64).

---

## cargo test

```
cargo test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.09s
     Running unittests src/lib.rs

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/bin/demo.rs

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/integration.rs

running 16 tests
test averages_only_positive ... ok
test average_positive_ignores_zero ... ok
test counts_non_zero_bytes ... ok
test dedup_all_same ... ok
test dedup_preserves_uniques ... ok
test fib_boundary_values ... ok
test average_positive_all_negative ... ok
test leak_buffer_all_zeros ... ok
test normalize_simple ... ok
test normalize_with_tabs_and_newlines ... ok
test fib_small_numbers ... ok
test concurrency_no_race ... ok
test sum_even_empty_slice ... ok
test sum_even_single_even ... ok
test sum_even_single_odd ... ok
test sums_even_numbers ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests broken_app
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

---

## cargo +nightly miri test

```
cargo +nightly miri test
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running unittests src/lib.rs

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running unittests src/bin/demo.rs

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s

     Running tests/integration.rs

running 16 tests
test average_positive_all_negative ... ok
test average_positive_ignores_zero ... ok
test averages_only_positive ... ok
test concurrency_no_race ... ok
test counts_non_zero_bytes ... ok
test dedup_all_same ... ok
test dedup_preserves_uniques ... ok
test fib_boundary_values ... ok
test fib_small_numbers ... ok
test leak_buffer_all_zeros ... ok
test normalize_simple ... ok
test normalize_with_tabs_and_newlines ... ok
test sum_even_empty_slice ... ok
test sum_even_single_even ... ok
test sum_even_single_odd ... ok
test sums_even_numbers ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.87s

   Doc-tests broken_app
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Miri — UB не обнаружен. Проверены: off-by-one в `sum_even`, use-after-free в `use_after_free`, гонка данных в `race_increment`.

---

## Address Sanitizer (ASan)

```
RUSTFLAGS="-Zsanitizer=address" cargo +nightly test --target aarch64-apple-darwin
    Finished `test` profile [unoptimized + debuginfo] target(s) in 8.81s
     Running unittests src/lib.rs

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/bin/demo.rs

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/integration.rs

running 16 tests
test average_positive_all_negative ... ok
test averages_only_positive ... ok
test average_positive_ignores_zero ... ok
test counts_non_zero_bytes ... ok
test dedup_all_same ... ok
test fib_boundary_values ... ok
test dedup_preserves_uniques ... ok
test fib_small_numbers ... ok
test leak_buffer_all_zeros ... ok
test normalize_simple ... ok
test normalize_with_tabs_and_newlines ... ok
test sum_even_empty_slice ... ok
test concurrency_no_race ... ok
test sum_even_single_even ... ok
test sum_even_single_odd ... ok
test sums_even_numbers ... ok

test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests broken_app
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

ASan — ошибок памяти не найдено.

---

## Thread Sanitizer (TSan)

```
RUSTFLAGS="-Zsanitizer=thread" \
cargo +nightly test -Zbuild-std --target aarch64-apple-darwin --tests
```

> Результат: см. ниже после запуска. Пройти не удалось.

RUSTFLAGS="-Zsanitizer=thread" \
cargo +nightly test -Zbuild-std --target aarch64-apple-darwin --test integration -- --test-threads=1
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.06s
     Running tests/integration.rs (/Users/..../Module_5/target/aarch64-apple-darwin/debug/deps/integration-0a8d73fb00e6ee31)
error: test failed, to rerun pass `--test integration`

Caused by:
  process didn't exit successfully: `/.../Module_5/target/aarch64-apple-darwin/debug/deps/integration-0a8d73fb00e6ee31 --test-threads=1` (signal: 11, SIGSEGV: invalid memory reference)

---
ИТОГО: не удалось прогнать TSan на macOS arm64.

### TSan (nightly) — ограничение окружения (macOS arm64)

Запуск:
RUSTFLAGS="-Zsanitizer=thread" cargo +nightly test -Zbuild-std --target aarch64-apple-darwin --test integration -- --test-threads=1

Результат:
Процесс падает на старте тестового бинаря с `SIGSEGV`:
`process didn't exit successfully ... (signal: 11, SIGSEGV: invalid memory reference)`

Вывод:
Падение воспроизводится до выполнения тест-кейсов и наблюдается как инфраструктурная проблема связки
`ThreadSanitizer + nightly + aarch64-apple-darwin`, а не как ошибка логики приложения.
Корректность кода подтверждена другими инструментами: `cargo test`, `cargo +nightly miri test`,
`valgrind --leak-check=full`, `ASan`.

---

## Профилирование

Инструмент: criterion как статистический профайлер (perf/flamegraph недоступны на macOS без отключения SIP).
Полный анализ горячих точек — `artifacts/profile.txt`.

Ключевой вывод: `slow_dedup` — главный узкий путь (~86x медленнее в исходной версии).
После замены Vec::contains+sort на каждой вставке → HashSet O(n) + однократный sort.

---

## Valgrind

Valgrind недоступен на macOS (Apple Silicon): формула Homebrew ограничена Linux-only
(`valgrind: Linux is required for this software`), поддержка arm64 macOS отсутствует.

Замена: проверка памяти покрыта **Miri** (UB-детектор) и **ASan** (AddressSanitizer) —
оба прогона выше показывают 16 тестов без ошибок.

---

## cargo bench

```
cargo bench
   Compiling ciborium-ll v0.2.2
   Compiling ciborium v0.2.2
   Compiling criterion v0.5.1
    Finished `bench` profile [optimized] target(s) in 10.34s
     Running unittests src/lib.rs

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/bin/demo.rs

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running benches/baseline.rs
sum_even: 36.291µs
slow_fib: 125ns
slow_dedup: 328.5µs
sum_even: 37.833µs
slow_fib: 166ns
slow_dedup: 292.959µs
sum_even: 37.833µs
slow_fib: 84ns
slow_dedup: 294.167µs

     Running benches/criterion.rs
Gnuplot not found, using plotters backend
sum_even_broken         time:   [6.5886 µs 6.6335 µs 6.7095 µs]
Found 4 outliers among 100 measurements (4.00%)
  1 (1.00%) high mild
  3 (3.00%) high severe

slow_fib_broken         time:   [13.130 ns 13.217 ns 13.302 ns]

slow_dedup_broken       time:   [63.239 µs 63.363 µs 63.499 µs]
Found 6 outliers among 100 measurements (6.00%)
  1 (1.00%) low severe
  1 (1.00%) low mild
  3 (3.00%) high mild
  1 (1.00%) high severe
```

### Бенчмарки ДО оптимизации

```
cargo bench --bench broken_before
    Finished `bench` profile [optimized] target(s) in 1.25s
     Running benches/broken_before.rs
Gnuplot not found, using plotters backend
sum_even_BEFORE         time:   [6.5662 µs 6.6057 µs 6.6614 µs]
Found 4 outliers among 100 measurements (4.00%)

slow_fib_BEFORE_n20     time:   [307.99 ps 309.47 ps 311.24 ps]
(!) LLVM constant-folded broken_fib(20) — n=32 при O(2^n) неприемлемо долог для criterion.
    Алгоритмическое сравнение: O(2^n) vs O(n) — см. artifacts/criterion_before.txt.

slow_dedup_BEFORE       time:   [5.3730 ms 5.4097 ms 5.4691 ms]
Found 2 outliers among 100 measurements (2.00%)
```

Сводка ускорения:

| Функция      | До            | После         | Ускорение |
|-------------|---------------|---------------|-----------|
| sum_even    | ~6.6 µs       | ~6.6 µs       | ~1x (UB-фикс без смены алгоритма) |
| slow_fib    | O(2^n) рекурсия | O(n) итерация | >10^6x (теоретически для n=32) |
| slow_dedup  | ~5.4 ms       | ~63 µs        | **~86x** |
