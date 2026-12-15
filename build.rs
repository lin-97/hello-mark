fn main() {
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rerun-if-changed=src/print_macos.m");
        println!("cargo:rerun-if-changed=src/input_macos.m");
        println!("cargo:rustc-link-lib=framework=QuartzCore");
        cc::Build::new()
            .file("src/input_macos.m")
            .file("src/print_macos.m")
            .flag("-fobjc-arc")
            .compile("hellomark_macos");
        println!("cargo:rustc-link-lib=framework=WebKit");
    }
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/HelloMark.ico");
        println!("cargo:rerun-if-changed=assets/windows.rc");
        embed_resource::compile("assets/windows.rc", embed_resource::NONE)
            .manifest_required()
            .expect("embed HelloMark application icon");
    }
}
