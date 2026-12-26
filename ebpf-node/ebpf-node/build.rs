fn main() {
    // Check that bpf-linker is installed
    if which::which("bpf-linker").is_err() {
        eprintln!("Warning: bpf-linker not found, skipping eBPF build");
        eprintln!("To build eBPF programs: cargo install bpf-linker && rustup install nightly");
        // Create placeholder files to prevent linking errors
        std::fs::write(
            std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("ebpf_binary.bin"),
            vec![]
        ).ok();
        return;
    }

    // Build the eBPF program using aya-build
    let ebpf_pkg = aya_build::Package {
        name: "ebpf-node-ebpf",
        root_dir: "../ebpf-node-ebpf",
        no_default_features: false,
        features: &[],
    };

    if let Err(e) = aya_build::build_ebpf([ebpf_pkg], aya_build::Toolchain::Nightly) {
        eprintln!("Warning: eBPF build failed: {}", e);
        eprintln!("The application will run without eBPF functionality");
        // Create placeholder files to prevent linking errors
        std::fs::write(
            std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("ebpf_binary.bin"),
            vec![]
        ).ok();
    }
}
