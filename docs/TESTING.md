# eBPF Blockchain Testing Guide

**Version:** 1.0  
**Last Updated:** 2026-12-27  
**Status:** Complete

---

## 📋 Table of Contents

- [Overview](#overview)
- [Testing Strategy](#testing-strategy)
- [Test Categories](#test-categories)
- [Running Tests](#running-tests)
- [Test Organization](#test-organization)
- [Writing New Tests](#writing-new-tests)
- [Benchmarking](#benchmarking)
- [CI/CD Integration](#cicd-integration)
- [Troubleshooting](#troubleshooting)

---

## Overview

The eBPF Blockchain project implements comprehensive testing across multiple layers to ensure:

1. **Correctness** - All consensus and block logic works as specified
2. **Security** - Cryptographic operations are constant-time and secure
3. **Performance** - Critical paths meet latency and throughput requirements
4. **Reliability** - Code handles edge cases and errors gracefully

### Test Coverage Goals

| Module | Target Coverage | Current Status |
|--------|-----------------|----------------|
| Consensus | >90% | ✅ Implemented |
| Block Validation | >90% | ✅ Implemented |
| Transaction Processing | >85% | ✅ Implemented |
| Security Module | >95% | ✅ Implemented |
| P2P Network | >70% | ✅ Implemented |
| eBPF Modules | >80% | ⚠️ Partial |

---

## Testing Strategy

### Three-Layer Approach

```
┌─────────────────────────────────────────────────────┐
│                    Integration Tests                 │
│  - Full node scenarios                              │
│  - P2P communication                                │
│  - Database persistence                             │
├─────────────────────────────────────────────────────┤
│                      Unit Tests                      │
│  - Individual functions                             │
│  - Module boundaries                                │
│  - Business logic validation                        │
├─────────────────────────────────────────────────────┤
│                     Property Tests                   │
│  - Input generation                                 │
│  - Invariant checking                               │
│  - Edge case coverage                               │
└─────────────────────────────────────────────────────┘
```

### Testing Pyramid

```
                     /¯¯¯¯¯¯¯¯¯\
                    |  E2E/API  |
                   /¯¯¯¯¯¯¯¯¯¯¯¯¯\
                  | Integration   |
                 /¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯\
                |   Unit Tests      |
               /¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯\
              |  Property-Based Tests|
             /¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯\
            |      Micro Tests        |
           /¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯¯\
```

---

## Test Categories

### 1. Unit Tests

Test individual functions and methods in isolation.

**Location:** `src/**/*.rs` with `#[cfg(test)]` modules

**Example:**
```rust
#[test]
fn test_quorum_calculation() {
    assert_eq!(calculate_quorum(3), 3);
    assert_eq!(calculate_quorum(5), 4);
    assert_eq!(calculate_quorum(10), 7);
}
```

### 2. Integration Tests

Test interactions between multiple modules.

**Location:** `tests/integration/*.rs`

**Example:**
```rust
#[test]
fn test_block_creation_with_transactions() {
    let mut node = TestNode::new();
    let tx = Transaction::new("id".into(), "data".into(), 1);
    let block = node.create_block(vec![tx]).unwrap();
    assert_eq!(block.transactions.len(), 1);
}
```

### 3. Performance Benchmarks

Measure performance of critical paths.

**Location:** `tests/integration/benchmarks.rs`

**Example:**
```rust
#[bench]
fn bench_quorum_calculation(b: &mut Bencher) {
    b.iter(|| calculate_quorum(1000));
}
```

---

## Running Tests

### Basic Test Execution

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_quorum_calculation

# Run tests matching pattern
cargo test -- consensus::quorum
```

### Test Categories

```bash
# Unit tests only
cargo test --lib

# Integration tests only
cargo test --test integration

# Benchmarks
cargo bench

# With coverage measurement
cargo test -- --test-threads=1
```

### Environment-Specific Tests

```bash
# Development tests (faster, less strict)
DEV_MODE=true cargo test

# Production tests (strict mode)
cargo test --release

# eBPF-specific tests (requires BTF support)
EBPF_TESTS=1 cargo test --features ebpf
```

---

## Test Organization

### Directory Structure

```
ebpf-node/
├── src/
│   ├── p2p/
│   │   ├── consensus/
│   │   │   ├── state.rs      #[test] modules inside
│   │   │   ├── engine.rs     #[cfg(test)] blocks
│   │   │   ├── quorum.rs
│   │   │   └── mod.rs
│   │   └── gossip.rs         #[cfg(test)] at end
│   └── config/
│       └── types/
│           └── block.rs      #[cfg(test)] at end
└── tests/
    └── integration/
        ├── mod.rs            Common utilities
        ├── consensus.rs      Consensus integration
        ├── blocks.rs         Block integration
        ├── transactions.rs   Transaction integration
        ├── security.rs       Security integration
        ├── network.rs        Network integration
        └── benchmarks.rs     Performance benchmarks
```

### Test Files

| File | Purpose | Test Count |
|------|---------|------------|
| `consensus.rs` | Consensus mechanism | 15+ |
| `blocks.rs` | Block creation/validation | 12+ |
| `transactions.rs` | Transaction processing | 10+ |
| `security.rs` | Security features | 13+ |
| `network.rs` | P2P communication | 6+ |
| `benchmarks.rs` | Performance metrics | 11+ |

---

## Writing New Tests

### Unit Test Guidelines

1. **One assertion per test** - Clear failure messages
2. **Descriptive test names** - Describe expected behavior
3. **Arrange-Act-Assert** pattern - Clear structure

```rust
#[test]
fn test_quorum_calculation_for_three_validators() {
    // Arrange
    let validators = 3;
    let expected = 3;

    // Act
    let result = calculate_quorum(validators);

    // Assert
    assert_eq!(result, expected);
}
```

### Integration Test Guidelines

1. **Setup/Teardown** - Use `#[before_each]` or fixtures
2. **Isolation** - Each test should be independent
3. **Cleanup** - Clean up resources after tests

```rust
#[test]
fn test_block_persistence() {
    // Setup
    let tmp_dir = TempDir::new().unwrap();
    let db = init_db(tmp_dir.path()).unwrap();
    
    // Act
    let block = create_sample_block();
    db.put_block(&block).unwrap();
    
    // Assert
    let retrieved = db.get_block(1).unwrap().unwrap();
    assert_eq!(retrieved.height, block.height);
    
    // Cleanup (automatic via TempDir)
}
```

### Test Utilities

```rust
// tests/integration/common.rs
pub fn generate_test_peers(count: usize) -> Vec<PeerId> {
    (0..count).map(|_| PeerId::random()).collect()
}

pub fn measure_time<F, R>(f: F) -> (R, Duration)
where
    F: FnOnce() -> R,
{
    let start = Instant::now();
    let result = f();
    let duration = start.elapsed();
    (result, duration)
}
```

---

## Benchmarking

### Running Benchmarks

```bash
# Run all benchmarks
cargo bench

# Run specific benchmark
cargo bench -- benchmark_quorum_calculation

# Generate benchmark report
cargo bench -- --output-format benchopt
```

### Benchmark Categories

| Benchmark | Target Time | Throughput |
|-----------|-------------|------------|
| Quorum Calculation | < 1µs | 1M ops/sec |
| Block Hash | < 10µs | 100K ops/sec |
| Signature Verify | < 50µs | 20K ops/sec |
| Transaction Validate | < 100µs | 10K ops/sec |
| BloomFilter Insert | < 1µs | 1M ops/sec |

### Benchmark Best Practices

1. **Warmup** - Run benchmark a few times before measuring
2. **Isolation** - Minimize external factors
3. **Replication** - Run multiple iterations
4. **Measurement** - Use Criterion for statistical significance

```rust
fn benchmark_quorum(c: &mut Criterion) {
    let mut group = c.benchmark_group("quorum");
    
    for validators in &[10, 100, 1000] {
        group.throughput(Throughput::Elements(*validators));
        group.bench_with_input(
            BenchmarkId::from_parameter(validators),
            validators,
            |b, &v| b.iter(|| calculate_quorum(v))
        );
    }
    
    group.finish();
}
```

---

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          profile: minimal
          toolchain: nightly
          override: true
      
      - name: Run tests
        run: cargo test --all-targets
      
      - name: Run benchmarks
        run: cargo bench -- --skip slow
      
      - name: Upload coverage
        uses: codecov/codecov-action@v3
```

### Test Checklist for PRs

- [ ] All unit tests pass
- [ ] All integration tests pass
- [ ] No new warnings in test output
- [ ] Benchmark regressions documented
- [ ] Test coverage maintained or improved
- [ ] New tests for new features

---

## Troubleshooting

### Common Test Failures

#### Test Compilation Errors

```bash
# Fix missing imports
cargo test --message-format=short

# Check for type errors
cargo check --tests
```

#### Flaky Tests

```bash
# Run test multiple times to reproduce
for i in {1..10}; do cargo test test_name; done

# Add retry logic
#[test]
#[ignore = "Flaky - investigate"]
fn test_network_timeout() {
    // ...
}
```

#### Timeout Errors

```bash
# Increase test timeout
timeout --signal=SIGTERM 60 cargo test

# Or run specific test with more time
CARGO_TEST_TIMEOUT=300 cargo test
```

### Debugging Test Failures

```bash
# Enable verbose output
RUST_BACKTRACE=1 cargo test test_name

# Enable tracing
RUST_LOG=trace cargo test test_name -- --nocapture

# Run tests in single thread (easier debugging)
cargo test -- --test-threads=1
```

### Performance Issues in Tests

```bash
# Skip slow tests in CI
cargo test -- --skip slow_tests

# Run slow tests locally
cargo test -- --include-ignored
```

---

## Test Coverage Reporting

### Measuring Coverage

```bash
# Install tarpaulin
cargo install cargo-tarpaulin

# Generate coverage report
cargo tarpaulin --out Html

# View in browser
xdg-open tarpaulin-report.html
```

### Coverage Thresholds

| Module | Minimum | Target |
|--------|---------|--------|
| Core | 80% | 90% |
| Consensus | 85% | 95% |
| Security | 90% | 100% |
| P2P | 75% | 85% |
| API | 80% | 90% |

---

## Appendix

### Test Constants

```rust
// Common test values
pub const TEST_PEERS: usize = 10;
pub const TEST_BLOCK_HEIGHT: u64 = 42;
pub const TEST_TIMESTAMP: u64 = 1703600000;
pub const TEST_NONCE: u64 = 1;
```

### Test Database Setup

```rust
// Use in-memory RocksDB for tests
pub fn test_db() -> Arc<DB> {
    let opts = Options::default();
    opts.create_if_missing(true);
    Arc::new(DB::open_in_memory(&opts).unwrap())
}
```

### Mocking External Dependencies

```rust
// Mock time for timestamp tests
pub fn mock_time(duration: Duration) -> MockTime {
    MockTime {
        base: Instant::now(),
        offset: duration,
    }
}
```

---

**For questions or issues with testing, consult the main README.md or open an issue on GitHub.**
