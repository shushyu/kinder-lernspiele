//! Bettet unter Windows das Icon in die .exe ein (sichtbar im Explorer). Sonst nichts.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=packaging/kinderschreiber.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("packaging/kinderschreiber.ico")
        .compile()
        .expect("Icon konnte nicht eingebettet werden");
}
