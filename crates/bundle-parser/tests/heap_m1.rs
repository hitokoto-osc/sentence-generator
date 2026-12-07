#[global_allocator]
static ALLOCATOR: dhat::Alloc = dhat::Alloc;
#[path = "support/heap.rs"]
#[allow(dead_code, reason = "shared independent heap probes")]
mod heap;
#[test]
fn streaming_file_peak() {
    let baseline = heap::baseline();
    let peak = heap::stream(std::fs::File::open(heap::fixture()).unwrap(), 2027);
    println!("M1 (sync): {peak} bytes; M0: {baseline} bytes");
    assert!(peak <= 64 * 1024);
    assert!(peak <= baseline / 10);
}
