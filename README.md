# Модуль 5 — Поиск ошибок и оптимизация

Проект содержит два крейта:

- `broken-app/` — исправленная и оптимизированная версия с дефектами (см. ниже)
- `reference-app/` — эталонная чистая реализация для сверки поведения

> **reference-app** не менялся. Commit hash эталонной версии: <!-- TODO: вставить hash после первого коммита reference-app -->

---

## Исправленные дефекты

| # | Функция | Тип дефекта | Исправление |
|---|---------|-------------|-------------|
| 1 | `sum_even` | Off-by-one + UB (`get_unchecked`) | Safe iterator `filter + sum` |
| 2 | `leak_buffer` | Утечка памяти (`Box::into_raw` без `from_raw`) | Safe `iter().filter().count()` |
| 3 | `normalize` | Логика: не убирает `\t`, `\n` | `split_whitespace()` |
| 4 | `average_positive` | Логика: делит на все элементы вместо положительных | Фильтрация `v > 0`, деление на `positives.len()` |
| 5 | `use_after_free` | Use-after-free UB | Возврат `val` до `drop`, обёрнут `unsafe {}` |
| 6 | `slow_dedup` | O(n²) + `sort` на каждой вставке | `HashSet` O(n) + однократный `sort_unstable` |
| 7 | `slow_fib` | Рекурсия O(2^n) | Итерация O(n) |
| 8 | `race_increment` | Data race (`static mut` без синхронизации) | `AtomicU64` с `Ordering::SeqCst` |

Регрессионные тесты на каждый баг: `broken-app/tests/integration.rs` (16 тестов).

---

## Команды для проверки

### Сборка

```bash
# Оба крейта — из корня репозитория
cargo build --workspace

# Или по отдельности
cargo build --manifest-path broken-app/Cargo.toml
cargo build --manifest-path reference-app/Cargo.toml
```

*Далее все команды — из папки `broken-app/`.*

### Тесты

```bash
cd broken-app
cargo test
# Ожидаемый вывод: test result: ok. 16 passed; 0 failed
```

### Miri (UB-детектор, требует nightly)

```bash
cargo +nightly miri test
```

### Address Sanitizer (ASan)

```bash
RUSTFLAGS="-Zsanitizer=address" \
  cargo +nightly test --target aarch64-apple-darwin
```

### Thread Sanitizer (TSan)

> На macOS TSan требует пересборки std из-за ABI mismatch с dev-зависимостями:

```bash
RUSTFLAGS="-Zsanitizer=thread" \
  cargo +nightly test -Z build-std --target aarch64-apple-darwin
```

### Valgrind

Valgrind недоступен на macOS Apple Silicon (Homebrew: `valgrind: Linux is required`).
Проверка памяти покрыта **Miri** + **ASan** — см. `broken-app/logs.md`.

### Бенчмарки

```bash
# Простые замеры (stdout, harness=false)
cargo bench --bench baseline

# Criterion с HTML-отчётом (target/criterion/)
cargo bench --bench criterion

# Бенчмарки ДО оптимизации (сломанные алгоритмы inline)
cargo bench --bench broken_before
```

---

## Артефакты

Лежат в `broken-app/artifacts/`:

| Файл | Содержимое |
|------|------------|
| `criterion_before.txt` | Реальные замеры ДО оптимизации (criterion) |
| `baseline_before.txt` | Сводная таблица до/после с анализом |
| `baseline_after.txt` | Анализ ускорения и список исправлений |
| `profile.txt` | Профиль горячих точек с анализом алгоритмов |
| `verify_log.txt` | Краткое резюме всех прогонов |

Полные логи всех команд: `broken-app/logs.md`
