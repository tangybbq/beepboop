//! Puts the icon into the Windows program, for Explorer to show.

fn main() {
    println!("cargo::rerun-if-changed=windows/icon.ico");

    // This needs Microsoft's tools, so it is left out when only checking the
    // Windows code from another system.
    #[cfg(windows)]
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        winresource::WindowsResource::new()
            .set_icon("windows/icon.ico")
            .set("ProductName", "Beep Boop")
            .set("FileDescription", "Beep Boop")
            .compile()
            .expect("the icon should compile");
    }
}
