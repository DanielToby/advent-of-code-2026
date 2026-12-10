use std::time::Instant;

pub fn println_timed(f: impl FnOnce()) {
    let start = Instant::now();
    f();
    println!(" ({:.1?})", start.elapsed());
}
