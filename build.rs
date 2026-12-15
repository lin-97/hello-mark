fn main() {
    #[cfg(target_os = "macos")]
    {
        println!("cargo:rerun-if-changed=src/print_macos.m");
        cc::Build::new()
            .file("src/print_macos.m")
            .flag("-fobjc-arc")
            .compile("hellomark_print");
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
