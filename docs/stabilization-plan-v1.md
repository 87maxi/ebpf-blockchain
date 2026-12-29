# eBPF Blockchain - Stabilization Plan v1.0

**Date:** December 29, 2026  
**Status:** Planning Phase  
**Version:** 1.0

---

## Executive Summary

This stabilization plan addresses critical issues identified during deep code audit based on implementation logic analysis:

1. **Duplicate constants** causing maintenance overhead
2. **Legacy test files** that should be removed
3. **Unimplemented feature placeholders** (turbine, FHE tests)
4. **Inconsistent naming conventions** in configuration

---

## Identified Issues

### 1. Duplicate Constants (CRITICAL)

**Problem:** Same constants defined in multiple files

**Files Affected:**
- `ebpf-node/ebpf-node/src/config/constants.rs`
- `ebpf-node/ebpf-node/src/config/node.rs`

**Duplicates Found:**
| Constant | constants.rs | node.rs |
|----------|--------------|---------|
| DEFAULT_METRICS_PORT | ✓ | ✓ |
| DEFAULT_RPC_PORT | ✓ | ✓ |
| DEFAULT_WS_PORT | ✓ | ✓ |
| DEFAULT_P2P_PORT | ✓ | ✓ |
| METRICS_FALLBACK_PORTS | ✓ | ✓ |
| RPC_FALLBACK_PORTS | ✓ | ✓ |
| CONSENSUS_ROUND_TIMEOUT_SECS | ✓ | ✓ |
| CHECKPOINT_INTERVAL | ✓ | ✓ |

**Impact:** Maintenance overhead, risk of inconsistency

**Solution:** Remove duplicates from `node.rs`, import from `constants.rs`

---

### 2. Legacy Test Files (HIGH)

**Problem:** Test placeholder files that should be removed

**Files to Remove:**
- `ebpf-node/ebpf-node/src/ebpf/final_test.rs` - Placeholder test with no real assertions
- `ebpf-node/ebpf-node/src/ebpf/hot_reload_test.rs` - Placeholder test, already tested in main flow

**Reason:** These files provide no value, only add maintenance burden

---

### 3. Unused/Incomplete Modules (MEDIUM)

**Problem:** Modules with incomplete or placeholder implementations

**Files to Review:**
- `ebpf-node/ebpf-node/src/p2p/turbine/mod.rs` (631 lines) - Solana-inspired block propagation, not integrated
- `ebpf-node/ebpf-node/src/crypto/fhe.rs` - FHE implementation exists but verify integration
- `ebpf-node/ebpf-node/src/crypto/encrypt.rs` and `decrypt.rs` - Used but verify correctness

**Analysis:**
- Turbine module is well-structured but not integrated into consensus flow
- FHE modules are implemented and used in `fhe_consensus.rs` and `encrypted_handler.rs`

---

### 4. Naming Inconsistencies (LOW)

**Problem:** Configuration names could be more descriptive

**Current:** `METRICS_FALLBACK_PORTS`  
**Suggested:** `METRICS_FALLBACK_PORT_SEQUENCE`

**Current:** `RPC_FALLBACK_PORTS`  
**Suggested:** `RPC_FALLBACK_PORT_SEQUENCE`

---

## Stabilization Phases

### Phase 1: Consolidation (Days 1-2)

#### Objectives:
- Eliminate duplicate constants
- Remove legacy test files
- Clean up module structure

#### Tasks:
1. ✅ Move all constants to `constants.rs` as single source of truth
2. ✅ Remove `node.rs` constant definitions
3. ✅ Delete `final_test.rs` and `hot_reload_test.rs`
4. ✅ Update imports across the codebase

#### Files to Modify:
- `ebpf-node/ebpf-node/src/config/node.rs` - Remove constants, import from constants.rs
- `ebpf-node/ebpf-node/src/ebpf/mod.rs` - Remove unused module references
- `ebpf-node/ebpf-node/src/main.rs` - Update any direct constant references

#### Expected Impact:
- -2 duplicate definitions
- -2 obsolete files
- Cleaner module structure

---

### Phase 2: Turbine Module Review (Days 3-4)

#### Objectives:
- Determine if Turbine should be integrated, disabled, or removed

#### Options:
1. **Integrate:** Connect Turbine to block propagation flow
2. **Disable:** Comment out but keep for future reference
3. **Remove:** Delete if not needed for PoC

#### Recommendation:
Keep but mark as experimental. Add feature flag `turbin` to enable/disable.

#### Tasks:
1. Add feature gate to Cargo.toml
2. Update mod.rs to conditionally compile
3. Document expected usage

---

### Phase 3: Naming Improvements (Days 5-6)

#### Objectives:
- Improve variable naming consistency

#### Tasks:
1. Rename `METRICS_FALLBACK_PORTS` → `METRICS_FALLBACK_PORT_SEQUENCE`
2. Rename `RPC_FALLBACK_PORTS` → `RPC_FALLBACK_PORT_SEQUENCE`
3. Update all references

#### Expected Impact:
- Clearer intent of port sequence for fallback
- Better maintainability

---

### Phase 4: Verification (Days 7-8)

#### Objectives:
- Ensure all changes compile and pass tests

#### Tasks:
1. Run `cargo check` - no errors
2. Run `cargo test` - all tests pass
3. Verify no runtime regressions

---

## Risk Assessment

| Risk | Severity | Mitigation |
|------|----------|------------|
| Breaking FHE integration | Medium | Test FHE functionality after changes |
| Breaking Turbine future use | Low | Keep code but add feature flag |
| Configuration inconsistency | High | Single source of truth in constants.rs |

---

## Success Criteria

### Phase 1:
- [ ] No duplicate constant definitions
- [ ] Legacy test files removed
- [ ] `cargo check` passes
- [ ] `cargo test` passes

### Phase 2:
- [ ] Turbine module feature-gated
- [ ] Documentation updated

### Phase 3:
- [ ] All constants renamed consistently
- [ ] All references updated

### Phase 4:
- [ ] Full compilation successful
- [ ] No test failures
- [ ] Runtime behavior verified

---

## Implementation Commands

```bash
# Phase 1: Consolidation
cd ebpf-node/ebpf-node
cargo check
cargo test

# Phase 2: Turbine review
# Add feature gate
cargo check --features turbine

# Phase 3: Naming
cargo check

# Phase 4: Final verification
cargo clippy --all-targets --all-features
cargo test --all -- --test-threads=1
```

---

## Monitoring After Stabilization

### Metrics to Track:
1. Compilation time (should not increase)
2. Test pass rate (should remain 100%)
3. Code coverage (should not decrease)

### Rollback Plan:
If issues arise, use git to rollback to previous commit:
```bash
git revert HEAD~N
```

---

**Prepared by:** eBPF Blockchain Team  
**Date:** December 29, 2026  
**Next Review:** After Phase 1 completion
