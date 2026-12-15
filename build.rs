fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/HelloMark.ico");
        println!("cargo:rerun-if-changed=assets/windows.rc");
        embed_resource::compile("assets/windows.rc", embed_resource::NONE)
            .manifest_required()
            .expect("embed HelloMark application icon");
    }
}
