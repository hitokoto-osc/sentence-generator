#[global_allocator]
static ALLOCATOR: dhat::Alloc = dhat::Alloc;
#[path = "support/heap.rs"]
#[allow(dead_code, reason = "shared independent heap probes")]
mod heap;
#[test]
fn full_read_baseline() {
    let peak = heap::baseline();
    println!("M0: {peak} bytes");
}
