fn main() {
    if cfg!(target_os = "windows") {
        let mut r = winresource::WindowsResource::new();
        r.set("ProductName", "Moniknator Rust");
        r.set("FileDescription", "Native hardware dashboard");
        r.set_icon("assets/moniknator.ico");
        r.compile().unwrap();
    }
}
