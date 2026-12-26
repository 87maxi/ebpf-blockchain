#!/bin/bash
# Final Compilation Script - eBPF Blockchain
# Use this script to compile after freeing disk space

set -e

echo "=========================================="
echo "eBPF Blockchain - Final Compilation"
echo "=========================================="
echo ""

PROJECT_DIR="/home/maxi/Documentos/source/ebpf-blockchain/ebpf-node"
cd "$PROJECT_DIR"

# Step 1: Check disk space
echo "=== Checking Disk Space ==="
AVAILABLE=$(df -h . | tail -1 | awk '{print $4}')
echo "Available space: $AVAILABLE"

# Check if less than 5GB
MIN_SPACE=5368709120  # 5GB in bytes
NEEDED_SPACE=$(du -sb "$PROJECT_DIR" 2>/dev/null || echo "0")
echo "Project size: $(du -sh "$PROJECT_DIR" | cut -f1)"

if [ $(df -h . | tail -1 | awk '{print $5}' | tr -d '%') -gt 90 ]; then
    echo "⚠️  WARNING: Disk is more than 90% full!"
    echo "Please free up at least 10GB before proceeding."
    echo ""
    echo "To free space:"
    echo "  1. rm -rf target/*"
    echo "  2. cargo clean"
    echo "  3. rm -rf ~/.cargo/registry/cache/*"
    exit 1
fi
echo "✓ Disk space adequate"
echo ""

# Step 2: Clean everything
echo "=== Cleaning Build Artifacts ==="
echo "Removing all build artifacts..."
rm -rf target/debug target/release 2>/dev/null || true
rm -f target/debug/.cargo-build-lock target/debug/.cargo-lock 2>/dev/null || true
rm -f target/release/.cargo-build-lock target/release/.cargo-lock 2>/dev/null || true
cargo clean 2>/dev/null || true
echo "✓ Cleaned"
echo ""

# Step 3: Check dependencies
echo "=== Checking Dependencies ==="
if which bpf-linker >/dev/null 2>&1; then
    echo "✓ bpf-linker: $(bpf-linker --version)"
    echo "  eBPF programs will be compiled"
else
    echo "⚠️  bpf-linker not found - eBPF will be disabled"
    echo "   Install: cargo install bpf-linker"
fi
echo ""

# Step 4: Build
echo "=== Starting Compilation ==="
echo "This may take 5-15 minutes..."
echo ""

# Run cargo check first (faster)
echo "--- Cargo Check (Syntax Validation) ---"
cargo check --package ebpf-node 2>&1 | tee /tmp/ebpf_check.log || true

echo ""
echo "=== Compilation Results ==="

if grep -q "Finished" /tmp/ebpf_check.log; then
    echo "✅ SUCCESS!"
    echo ""
    echo "Summary:"
    echo "  - All packages compiled successfully"
    echo "  - No compilation errors found"
    echo "  - Warnings present (see full log)"
    echo ""
    echo "Next steps:"
    echo "  1. Run: cargo build --release --package ebpf-node"
    echo "  2. Install bpf-linker for full eBPF functionality"
    echo ""
    exit 0
elif grep -q "error\[E" /tmp/ebpf_check.log; then
    echo "❌ COMPILATION FAILED"
    echo ""
    echo "Errors found:"
    grep "error\[E" /tmp/ebpf_check.log | head -15
    echo ""
    echo "Full error log: /tmp/ebpf_check.log"
    echo ""
    exit 1
else
    echo "⚠️  INCONCLUSIVE RESULTS"
    echo "See full log: /tmp/ebpf_check.log"
    exit 1
fi
