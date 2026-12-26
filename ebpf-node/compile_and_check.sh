#!/bin/bash
# Automated Compilation Script for eBPF Blockchain
# This script attempts to clean, compile, and report results

set -e

PROJECT_DIR="/home/maxi/Documentos/source/ebpf-blockchain/ebpf-node"
REPORT_FILE="/tmp/ebpf_compilation_$(date +%Y%m%d_%H%M%S).log"

echo "=========================================="
echo "eBPF Blockchain - Automated Compilation"
echo "=========================================="
echo ""

cd "$PROJECT_DIR"

# Step 1: Check disk space
echo "=== Step 1: Checking Disk Space ==="
DISK_SPACE=$(df -h . | tail -1 | awk '{print $4}')
echo "Available disk space: $DISK_SPACE"
if [ $(df -h . | tail -1 | awk '{print $5}' | tr -d '%') -gt 90 ]; then
    echo "⚠️ WARNING: Disk space is critically low!"
    echo "Please free up disk space before proceeding."
    exit 1
fi
echo "✓ Disk space adequate"
echo ""

# Step 2: Clean build artifacts
echo "=== Step 2: Cleaning Build Artifacts ==="
echo "Removing build artifacts..."
rm -rf target/debug/.cargo-build-lock target/debug/.cargo-lock 2>/dev/null || true
rm -rf target/release/.cargo-build-lock target/release/.cargo-lock 2>/dev/null || true
cargo clean 2>/dev/null || true
echo "✓ Cleaned build artifacts"
echo ""

# Step 3: Check for eBPF tooling
echo "=== Step 3: Checking eBPF Tooling ==="
if which bpf-linker >/dev/null 2>&1; then
    echo "✓ bpf-linker found: $(which bpf-linker)"
else
    echo "⚠️ bpf-linker not found - eBPF will be disabled"
    echo "   To enable eBPF: cargo install bpf-linker && rustup install nightly"
fi
echo ""

# Step 4: Run cargo check
echo "=== Step 4: Running cargo check ==="
echo "This may take several minutes..."
echo ""

{
    echo "Compilation started at: $(date)"
    echo "Project directory: $PROJECT_DIR"
    echo ""
    echo "=== Cargo Output ==="
    
    cargo check --package ebpf-node 2>&1 || true
    
    echo ""
    echo "=== Compilation Completed ==="
} > "$REPORT_FILE"

# Step 5: Analyze results
echo ""
echo "=== Step 5: Analyzing Results ==="

if grep -q "Finished" "$REPORT_FILE"; then
    echo "✅ COMPILATION SUCCESSFUL"
    echo ""
    echo "Summary:"
    echo "  - All packages compiled successfully"
    echo "  - No compilation errors found"
    echo "  - Warnings may be present (see full report)"
elif grep -q "error\[E" "$REPORT_FILE"; then
    echo "❌ COMPILATION FAILED"
    echo ""
    echo "Errors found:"
    grep "error\[E" "$REPORT_FILE" | head -10
    echo ""
    echo "Full error report: $REPORT_FILE"
else
    echo "⚠️ COMPILATION INCONCLUSIVE"
    echo "No clear success or error pattern found"
    echo "See full report: $REPORT_FILE"
fi

echo ""
echo "=== Report Location ==="
echo "Full compilation log: $REPORT_FILE"
echo ""

# Step 6: Show summary
echo "=== Summary ==="
echo "Errors: $(grep -c "error\[E" "$REPORT_FILE" 2>/dev/null || echo "0")"
echo "Warnings: $(grep -c "warning:" "$REPORT_FILE" 2>/dev/null || echo "0")"
echo "Finished: $(grep -c "Finished" "$REPORT_FILE" 2>/dev/null || echo "0")"
echo ""

# Cleanup old reports (keep last 5)
ls -t /tmp/ebpf_compilation_*.log 2>/dev/null | tail -n +6 | xargs -r rm -f

echo "Compilation verification complete!"
echo "Report saved to: $REPORT_FILE"
