pub fn factorial(n: u64) -> u64 {
    (1..=n).product()
}
/// Combination C(n, x), choosing x items out of n.
pub fn combination(n: u64, x: u64) -> u64 {
    factorial(n) / (factorial(x) * factorial(n - x))
}
