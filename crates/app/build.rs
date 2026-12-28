//! Gives the program its icon on Windows.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/kubatlas.ico");
    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("../../assets/kubatlas.ico");
        // Without the icon the program is still whole.
        if let Err(e) = resource.compile() {
            println!("cargo:warning=no icon: {e}");
        }
    }
}
