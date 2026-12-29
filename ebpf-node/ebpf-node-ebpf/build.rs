use std::env;
use std::path::PathBuf;

fn main() {
    // Determine the out directory for compiled eBPF objects
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    
    // Compile eBPF programs using cargo build for the target
    println!("cargo:rerun-if-changed=src/");
    println!("cargo:rerun-if-changed=Cargo.toml");
    
    // The aya-ebpf crate handles compilation through its build system
    // We just need to ensure the target is correct
    println!("cargo:rustc-link-arg=-fuse-ld=llvm");
}
