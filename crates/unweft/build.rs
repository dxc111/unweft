fn main() {
    if std::env::var("TARGET").as_deref() == Ok("wasm32-unknown-unknown") {
        // A prototype ceiling for linear memory, not a measured mobile memory guarantee.
        println!("cargo:rustc-link-arg-cdylib=--max-memory=536870912");
    }
}
