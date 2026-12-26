fn main() {
    // Check that bpf-linker is installed
    if which::which("bpf-linker").is_err() {
        eprintln!("Warning: bpf-linker not found, skipping eBPF build");
        eprintln!("To build eBPF programs: cargo install bpf-linker && rustup install nightly");
        // Create placeholder files to prevent linking errors
        // The loader expects a file named "ebpf-node" in OUT_DIR
        let out_dir = std::env::var("OUT_DIR").unwrap();
        std::fs::create_dir_all(&out_dir).ok();
        std::fs::write(
            std::path::Path::new(&out_dir).join("ebpf-node"),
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
        let out_dir = std::env::var("OUT_DIR").unwrap();
        std::fs::create_dir_all(&out_dir).ok();
        std::fs::write(
            std::path::Path::new(&out_dir).join("ebpf-node"),
            vec![]
        ).ok();
    }
}
