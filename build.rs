fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    // Explorer, the taskbar and shortcuts read the icon from the .exe itself.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .compile()
            .expect("failed to embed assets/icon.ico");
    }
}
