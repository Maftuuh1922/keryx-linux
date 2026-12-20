fn main() {
    // ELF sonames avoid requiring GTK C headers or unversioned developer symlinks.
    for lib in [
        "libgtk-3.so.0",
        "libcairo.so.2",
        "libgtk-layer-shell.so.0",
        "libgdk-3.so.0",
        "libgobject-2.0.so.0",
        "libglib-2.0.so.0",
        "libgio-2.0.so.0",
        "libgdk_pixbuf-2.0.so.0",
    ] {
        println!("cargo:rustc-link-arg=-Wl,-l:{}", lib);
    }
}