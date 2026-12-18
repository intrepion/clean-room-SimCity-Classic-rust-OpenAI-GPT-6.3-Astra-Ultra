use protox::prost::Message;
fn main() {
    println!("cargo::rerun-if-changed=proto/harbor.proto");
    let set = protox::compile(["proto/harbor.proto"], ["proto"]).unwrap();
    let path =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("descriptor.bin");
    std::fs::write(&path, set.encode_to_vec()).unwrap();
    connectrpc_build::Config::new()
        .files(&["harbor.proto"])
        .descriptor_set(&path)
        .include_file("_connectrpc.rs")
        .emit_rerun_directives(false)
        .compile()
        .unwrap();
}
