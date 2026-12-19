fn main() {
    // Embed the icon and version info into the Windows executable.
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .compile()
            .expect("failed to compile Windows resources");
    }
}
