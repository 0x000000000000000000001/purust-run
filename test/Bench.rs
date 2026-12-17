// Rust has no manually triggered full GC; the benchmark only needs a
// consistent starting point between runs.
pub fn gc() {}
