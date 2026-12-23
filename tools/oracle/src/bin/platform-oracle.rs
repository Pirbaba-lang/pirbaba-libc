// Step 6 platform oracle: prints the platform table
// values as the real libc crate reports them for the
// target this binary was compiled for. The included
// platform_gen.rs also carries a const assert per
// row per target, so cross-compiling this bin for
// aarch64-glibc / aarch64-musl / x86_64-musl is a
// compile-time proof of the table for that target;
// running it (native musl, qemu-aarch64) is the
// execution proof. Rows whose expr is "-" in
// tools/platform_table.tsv print the table value
// itself and are NOT oracle-verified (documented).
include!("../platform_gen.rs");

fn main() {
    let values = oracle_values();
    assert_eq!(values.len(), PLATFORM_VALUE_NAMES.len());
    for (name, value) in PLATFORM_VALUE_NAMES.iter().zip(values.iter()) {
        println!("{}={}", name, value);
    }
}
