fn main() {
    println!("cargo:rerun-if-changed=assets/Peak.ico");
    #[cfg(windows)]
    {
        let mut r = winresource::WindowsResource::new();
        r.set_icon("assets/Peak.ico");
        r.set("ProductName", "Peak").set("FileDescription", "Peak").set("LegalCopyright", "MIT licence");
        r.compile().expect("the icon is added to the program");
    }
}
