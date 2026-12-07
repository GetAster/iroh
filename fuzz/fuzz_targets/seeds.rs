//! Writes real TLS flights as corpus seeds: `seeds <dir>`.
fn main() {
    let dir = std::env::args().nth(1).expect("dir");
    std::fs::create_dir_all(&dir).expect("mkdir");
    let (hello, flight) = iroh::fuzz_api::dump_seed_flights();
    let mut a = vec![0u8];
    a.extend(&hello);
    std::fs::write(format!("{dir}/client_hello"), a).expect("write");
    let mut b = vec![1u8];
    b.extend([5u8; 32]);
    b.extend(&flight);
    std::fs::write(format!("{dir}/server_hello"), b).expect("write");
}
