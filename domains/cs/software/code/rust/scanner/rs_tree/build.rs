// what `cfg` holds where the scanner was built, as cargo says it: `target_os=linux;target_arch=x86_64;..`
fn main() {
    let keys = ["os", "family", "arch", "pointer_width", "endian", "feature", "has_atomic"];
    let one = |k: &str| {
        let said = std::env::var(format!("CARGO_CFG_TARGET_{}", k.to_uppercase())).unwrap_or_default();
        said.split(',').filter(|v| *v != "crt-static").map(|v| format!("target_{k}={v}")).collect::<Vec<_>>()
    };
    println!("cargo:rustc-env=SCANNER_TARGET={}", keys.into_iter().flat_map(one).collect::<Vec<_>>().join(";"));
    println!("cargo:rerun-if-changed=build.rs");
}
