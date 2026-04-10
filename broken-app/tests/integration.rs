use broken_app::{algo, concurrency, leak_buffer, normalize, sum_even};

#[test]
fn sums_even_numbers() {
    let nums = [1, 2, 3, 4];
    // Ожидаем корректное суммирование: 2 + 4 = 6.
    assert_eq!(sum_even(&nums), 6);
}

#[test]
fn counts_non_zero_bytes() {
    let data = [0_u8, 1, 0, 2, 3];
    assert_eq!(leak_buffer(&data), 3);
}

#[test]
fn dedup_preserves_uniques() {
    let uniq = algo::slow_dedup(&[5, 5, 1, 2, 2, 3]);
    assert_eq!(uniq, vec![1, 2, 3, 5]); // порядок и состав важны
}

#[test]
fn fib_small_numbers() {
    assert_eq!(algo::slow_fib(10), 55);
}

#[test]
fn normalize_simple() {
    assert_eq!(normalize(" Hello World "), "helloworld");
}

#[test]
fn averages_only_positive() {
    let nums = [-5, 5, 15];
    // Ожидается (5 + 15) / 2 = 10, но текущая реализация делит на все элементы.
    assert!((broken_app::average_positive(&nums) - 10.0).abs() < f64::EPSILON);
}

// --- Регрессионные тесты на исправленные баги ---

/// Регрессия Bug 1: sum_even не должна выходить за границы пустого среза.
#[test]
fn sum_even_empty_slice() {
    assert_eq!(sum_even(&[]), 0);
}

/// Регрессия Bug 1: sum_even корректно работает на срезе из одного элемента.
#[test]
fn sum_even_single_odd() {
    assert_eq!(sum_even(&[3]), 0);
}

/// Регрессия Bug 1: sum_even корректно работает на срезе из одного чётного элемента.
#[test]
fn sum_even_single_even() {
    assert_eq!(sum_even(&[4]), 4);
}

/// Регрессия Bug 2: leak_buffer не течёт и корректно считает нули.
#[test]
fn leak_buffer_all_zeros() {
    assert_eq!(leak_buffer(&[0, 0, 0]), 0);
}

/// Регрессия Bug 3: normalize убирает табуляции и переводы строк.
#[test]
fn normalize_with_tabs_and_newlines() {
    assert_eq!(normalize(" Hello\tWorld\n"), "helloworld");
}

/// Регрессия Bug 4: average_positive возвращает 0.0 когда все элементы отрицательные.
#[test]
fn average_positive_all_negative() {
    assert!((broken_app::average_positive(&[-1, -2, -3]) - 0.0).abs() < f64::EPSILON);
}

/// Регрессия Bug 4: average_positive игнорирует нули.
#[test]
fn average_positive_ignores_zero() {
    // Только 10 считается положительным.
    assert!((broken_app::average_positive(&[0, 10]) - 10.0).abs() < f64::EPSILON);
}

/// Регрессия Bug 6: slow_dedup корректно дедуплицирует большой повторяющийся массив.
#[test]
fn dedup_all_same() {
    assert_eq!(algo::slow_dedup(&[7, 7, 7, 7]), vec![7]);
}

/// Регрессия Bug 7: slow_fib даёт корректный результат на граничных значениях.
#[test]
fn fib_boundary_values() {
    assert_eq!(algo::slow_fib(0), 0);
    assert_eq!(algo::slow_fib(1), 1);
    assert_eq!(algo::slow_fib(2), 1);
    assert_eq!(algo::slow_fib(20), 6765);
}

/// Регрессия Bug 8: race_increment без гонки данных — результат детерминирован.
#[test]
fn concurrency_no_race() {
    let result = concurrency::race_increment(1000, 4);
    assert_eq!(result, 4000);
}
