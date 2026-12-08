#[global_allocator]
static ALLOCATOR: dhat::Alloc = dhat::Alloc;
#[path = "support/heap.rs"]
#[allow(dead_code, reason = "shared independent heap probes")]
mod heap;
#[test]
fn streaming_peak_independent_of_file_size() {
    let original = heap::stream(std::fs::File::open(heap::fixture()).unwrap(), 2027);
    let row = include_bytes!("fixtures/synthetic-row.json");
    let peak = heap::stream(heap::Repeated::new(row, 40_000), 40_000);
    println!(
        "M2: {peak} bytes; M1: {original} bytes; synthetic bytes: {}",
        40_000 * (row.len() + 1) + 1
    );
    assert!(peak.abs_diff(original) <= 4096);
}
