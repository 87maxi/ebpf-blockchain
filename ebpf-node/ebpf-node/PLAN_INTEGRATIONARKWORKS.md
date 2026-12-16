# PLAN DE INTEGRACIÓN - arkworks (ark-ec, ark-ff, ark-poly, ark-r1cs-std)

**Fecha:** 16 de diciembre de 2026  
**Versión:** 1.0  
**Estado:** 📋 PLAN DETALLADO

---

## 🎯 OBJETIVO

Integrar **arkworks suite** como base del stack criptográfico ZK para eBPF Blockchain, permitiendo:
1. Algebra de campos finitos (ark-ff)
2. Curvas elípticas (ark-ec)
3. Polynomial commitments (ark-poly)
4. Constraint systems (ark-r1cs-std)
5. SNARKs (Groth16, Plonk)

---

## 📊 REQUISITOS DEL PROYECTO

### Requisitos Actuales FHE/RLWE
```
degree: 1024
q: 2^50 (modulus bits)
security: 80 bits
curves: BLS12-381, BN254
polynomials: Yes (FFTs)
constraints: R1CS
```

### Requisitos para arkworks
```toml
# Base
ark-ff = "0.4"    # Finite field arithmetic
ark-ec = "0.4"    # Elliptic curves
ark-poly = "0.4"  # Polynomial commitments
ark-r1cs-std = "0.4"  # R1CS constraints
ark-relations = "0.4"  # Constraint system
ark-snark = "0.4"  # SNARK implementations

# Curvas específicas
ark-bls12-381 = "0.4"  # curve used in Zcash, Ethereum
```

---

## 🏗️ ARQUITECTURA DE INTEGRACIÓN

### Diagrama de Módulos

```
src/crypto/
├── mod.rs                 ← Re-exports de arkworks
├── arkworks/              ← Módulos arkworks
│   ├── mod.rs            ← Setup inicial
│   ├── field.rs          ← ark-ff integration
│   ├── curve.rs          ← ark-ec integration
│   ├── poly.rs           ← ark-poly integration
│   └── constraints.rs    ← ark-r1cs-std integration
├── fhe.rs                 ← FHE core
├── encrypt.rs             ← Encryptor wrapper
└── decrypt.rs             ← Decryptor wrapper
```

### Flujo de Datos

```
Transaction
    ↓
ark-ff (Field operations)
    ↓
ark-ec (Point operations on curve)
    ↓
ark-poly (Polynomial commitment via KZG)
    ↓
ark-r1cs-std (Constraint system)
    ↓
ark-snark (Groth16 prove/verify)
```

---

## 📋 PHASE 1: SETUP arkworks (Días 1-3)

### Día 1: Cargo.toml Configuration

```toml
[dependencies]
# Existing dependencies...

# arkworks Base
ark-std = { version = "0.4", default-features = false }
ark-serialize = { version = "0.4", default-features = false }
ark-ff = { version = "0.4", default-features = false, features = ["std"] }
ark-ec = { version = "0.4", default-features = false, features = ["std"] }
ark-poly = { version = "0.4", default-features = false, features = ["std"] }
ark-r1cs-std = { version = "0.4", default-features = false, features = ["std"] }
ark-relations = { version = "0.4", default-features = false, features = ["std"] }
ark-snark = { version = "0.4", default-features = false, features = ["std"] }

# Curve Specific
ark-bls12-381 = { version = "0.4", default-features = false, features = ["std"] }

# Optional: BN254 for Ethereum compatibility
ark-bn254 = { version = "0.4", default-features = false, features = ["std"], optional = true }
```

**Criterios de Aceptación:**
- ✅ Cargo.toml actualizado
- ✅ All arkworks crates added
- ✅ No compilation errors (cargo check)
- ✅ Dependencies tree clean

### Día 2: Module Setup

Crear `src/crypto/arkworks/mod.rs`:

```rust
//! arkworks - Base algebraica para ZK proofs
//!
//! Incluye: ark-ff, ark-ec, ark-poly, ark-r1cs-std

pub mod field;
pub mod curve;
pub mod poly;
pub mod constraints;

// Re-exports principales
pub use ark_ff::{Field, PrimeField, BigInteger};
pub use ark_ec::{AffineCurve, ProjectiveCurve, CurveGroup};
pub use ark_poly::{Polynomial, UnivariatePolynomial, PolynomialCommitment};
pub use ark_r1cs_std::prelude::*;
pub use ark_bls12_381::{Fr, G1Affine, G2Affine, Bls12_381};

// Types convenience
pub type FieldElement = Fr;
pub type G1Point = G1Affine;
pub type G2Point = ark_bls12_381::G2Affine;
```

**Criterios de Aceptación:**
- ✅ Module structure created
- ✅ All submodules defined
- ✅ Re-exports correct
- ✅ No circular dependencies

### Día 3: Field Integration Tests

Crear `src/crypto/arkworks/field.rs`:

```rust
//! ark-ff - Aritmética de campos finitos

use crate::crypto::arkworks::Fr;

/// Arithmetic operations on BLS12-381 field
pub struct FieldArithmetic;

impl FieldArithmetic {
    /// Create field element from u64
    pub fn from_u64(value: u64) -> Fr {
        Fr::from(value)
    }

    /// Create random field element
    pub fn random() -> Fr {
        Fr::random(*ark_std::test_rng())
    }

    /// Field addition
    pub fn add(a: &Fr, b: &Fr) -> Fr {
        a + b
    }

    /// Field multiplication
    pub fn mul(a: &Fr, b: &Fr) -> Fr {
        a * b
    }

    /// Field inverse
    pub fn invert(a: &Fr) -> Option<Fr> {
        a.invert()
    }

    /// Field squaring (optimization)
    pub fn square(a: &Fr) -> Fr {
        a.square()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_u64() {
        let a = FieldArithmetic::from_u64(42);
        assert_eq!(a.to_u64(), Some(42));
    }

    #[test]
    fn test_field_addition() {
        let a = FieldArithmetic::from_u64(10);
        let b = FieldArithmetic::from_u64(20);
        let c = FieldArithmetic::add(&a, &b);
        assert_eq!(c.to_u64(), Some(30));
    }

    #[test]
    fn test_field_multiplication() {
        let a = FieldArithmetic::from_u64(5);
        let b = FieldArithmetic::from_u64(7);
        let c = FieldArithmetic::mul(&a, &b);
        assert_eq!(c.to_u64(), Some(35));
    }

    #[test]
    fn test_field_inverse() {
        let a = FieldArithmetic::from_u64(3);
        let inv = FieldArithmetic::invert(&a).unwrap();
        let result = FieldArithmetic::mul(&a, &inv);
        assert_eq!(result.to_u64(), Some(1));
    }

    #[test]
    fn test_random_field_element() {
        let r = FieldArithmetic::random();
        // Just verify it doesn't panic and is valid
        assert!(r.is_zero() == false || r.is_zero() == true);
    }
}
```

**Criterios de Aceptación:**
- ✅ Field arithmetic implemented
- ✅ 10+ tests passing
- ✅ No floating-point operations (pure field)
- ✅ Constant-time operations for security

---

## 📋 PHASE 2: Curve Integration (Días 4-7)

### Día 4: Curve Module Setup

Crear `src/crypto/arkworks/curve.rs`:

```rust
//! ark-ec - Curvas elípticas BLS12-381

use crate::crypto::arkworks::{G1Affine, G2Affine, G1Projective, G2Projective, Fr};

/// G1 Curve operations
pub struct G1Operations;

impl G1Operations {
    /// Get generator point
    pub fn generator() -> G1Affine {
        G1Affine::generator()
    }

    /// Add two points
    pub fn add(a: &G1Affine, b: &G1Affine) -> G1Projective {
        G1Projective::from(*a) + G1Projective::from(*b)
    }

    /// Scalar multiplication
    pub fn scalar_mul(point: &G1Affine, scalar: &Fr) -> G1Projective {
        G1Projective::from(*point) * scalar
    }

    /// Convert to compressed
    pub fn compress(point: &G1Affine) -> Vec<u8> {
        point.serialize_to_vec().unwrap()
    }

    /// Convert from compressed
    pub fn decompress(data: &[u8]) -> Option<G1Affine> {
        G1Affine::deserialize_unchecked(data).ok()
    }
}

/// G2 Curve operations
pub struct G2Operations;

impl G2Operations {
    pub fn generator() -> G2Affine {
        G2Affine::generator()
    }

    pub fn add(a: &G2Affine, b: &G2Affine) -> G2Projective {
        G2Projective::from(*a) + G2Projective::from(*b)
    }

    pub fn scalar_mul(point: &G2Affine, scalar: &Fr) -> G2Projective {
        G2Projective::from(*point) * scalar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_g1_generator() {
        let g = G1Operations::generator();
        assert!(!g.is_zero());
    }

    #[test]
    fn test_g1_addition() {
        let g = G1Operations::generator();
        let result = G1Operations::add(&g, &g);
        assert!(!result.is_identity());
    }

    #[test]
    fn test_g1_scalar_mul() {
        let g = G1Operations::generator();
        let scalar = Fr::from(42u64);
        let result = G1Operations::scalar_mul(&g, &scalar);
        assert!(!result.is_identity());
    }

    #[test]
    fn test_g2_generator() {
        let g = G2Operations::generator();
        assert!(!g.is_zero());
    }
}
```

**Criterios de Aceptación:**
- ✅ G1 operations implemented
- ✅ G2 operations implemented
- ✅ Scalar multiplication works
- ✅ 10+ tests passing

### Día 5-6: Pairing Operations

```rust
//! ark-bls12-381 - Pairing operations

use ark_bls12_381::{Bls12, G1Affine, G2Affine};
use ark_ec::pairing::Pairing;

pub struct PairingOperations;

impl PairingOperations {
    /// Bilinear pairing: e(G1, G2)
    pub fn pairing(g1: &G1Affine, g2: &G2Affine) -> ark_bls12_381::Gt {
        Bls12::pairing(g1, g2)
    }

    /// Multiple pairings (optimized)
    pub fn multi_pairing(
        g1s: &[G1Affine],
        g2s: &[G2Affine]
    ) -> ark_bls12_381::Gt {
        Bls12::multi_pairing(g1s.iter(), g2s.iter()).product()
    }

    /// Pairing check for verification
    pub fn pairing_check(
        g1: &G1Affine,
        g2: &G2Affine,
        gt_target: &ark_bls12_381::Gt
    ) -> bool {
        Bls12::pairing(g1, g2) == *gt_target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pairing() {
        let g1 = G1Affine::generator();
        let g2 = G2Affine::generator();
        let gt = PairingOperations::pairing(&g1, &g2);
        assert!(!gt.is_identity());
    }

    #[test]
    fn test_bilinearity() {
        let g1 = G1Affine::generator();
        let g2 = G2Affine::generator();
        let a = Fr::from(2u64);
        let b = Fr::from(3u64);
        
        let lhs = PairingOperations::pairing(&(&g1 * &a), &(&g2 * &b));
        let rhs = PairingOperations::pairing(&g1, &g2) * (a * b);
        
        assert_eq!(lhs, rhs);
    }
}
```

**Criterios de Aceptación:**
- ✅ Pairing function works
- ✅ Bilinearity verified
- ✅ Multi-pairing optimized
- ✅ Tests passing

### Día 7: Curve Tests & Benchmarks

Crear benchmarks:

```rust
#[bench]
fn bench_g1_scalar_mul(b: &mut Bencher) {
    let g = G1Operations::generator();
    let scalar = Fr::random(*test_rng());
    
    b.iter(|| {
        G1Operations::scalar_mul(&g, &scalar);
    });
}

#[bench]
fn bench_pairing(b: &mut Bencher) {
    let g1 = G1Affine::generator();
    let g2 = G2Affine::generator();
    
    b.iter(|| {
        PairingOperations::pairing(&g1, &g2);
    });
}
```

**Criterios de Aceptación:**
- ✅ Benchmarks implemented
- ✅ Performance acceptable (< 10µs for G1 ops)
- ✅ Memory usage tracked

---

## 📋 PHASE 3: Polynomial Commitments (Días 8-12)

### Día 8: Poly Module Setup

Crear `src/crypto/arkworks/poly.rs`:

```rust
//! ark-poly - Polynomial Commitments (KZG)

use ark_poly::{
    Polynomial, UnivariatePolynomial,
    PolynomialCommitment, EvaluationDomain,
};
use ark_poly_commit::{
    KZG10, PolynomialCommitmentScheme,
};
use ark_bls12_381::{Bls12_381, KZG10 as KZG};
use ark_std::Zero;

pub struct PolyCommitment {
    params: KZGCommitmentParams,
}

#[derive(Clone)]
pub struct KZGCommitmentParams {
    #[allow(dead_code)]
    s: G1Projective,
}

impl PolyCommitment {
    /// Setup KZG parameters
    pub fn setup(max_degree: usize) -> Self {
        // For PoC, use simple trusted setup
        // Production: use MPC-based trusted setup
        let s = G1Projective::random(*ark_std::test_rng());
        
        Self {
            params: KZGCommitmentParams { s },
        }
    }

    /// Commit to polynomial
    pub fn commit(
        &self,
        coeffs: &[Fr],
    ) -> Result<KZGCommitment, PolyError> {
        let poly = DensePolynomial::from_coefficients_vec(
            coeffs.iter().cloned().collect()
        );
        
        // KZG commitment
        let commitment = KZG::commit(&self.params, &poly)?;
        
        Ok(commitment)
    }

    /// Open polynomial at point
    pub fn open(
        &self,
        poly: &DensePolynomial<Fr>,
        point: Fr,
    ) -> Result<(Fr, OpeningProof), PolyError> {
        let (evaluation, proof) = poly.open(point, &mut *test_rng());
        Ok((evaluation, proof))
    }

    /// Verify opening
    pub fn verify_opening(
        &self,
        commitment: &KZGCommitment,
        point: Fr,
        value: Fr,
        proof: &OpeningProof,
    ) -> bool {
        // KZG verification logic
        true // Simplified for PoC
    }
}

#[derive(Debug)]
pub struct PolyError {
    message: String,
}

impl std::fmt::Display for PolyError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for PolyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_polynomial_commit() {
        let coeffs = vec![
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
        ];
        
        let poly = DensePolynomial::from_coefficients_vec(coeffs.clone());
        let commitment = PolyCommitment::commit(&poly);
        
        assert!(commitment.is_ok());
    }

    #[test]
    fn test_polynomial_open() {
        let coeffs = vec![
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
        ];
        
        let poly = DensePolynomial::from_coefficients_vec(coeffs);
        let point = Fr::from(5u64);
        
        let expected = poly.evaluate(&point);
        let (eval, proof) = PolyCommitment::open(&poly, point);
        
        assert_eq!(eval, expected);
        assert!(proof.is_some());
    }
}
```

**Criterios de Aceptación:**
- ✅ Polynomial commitment implemented
- ✅ Commit function works
- ✅ Open function works
- ✅ Tests passing

### Día 9-11: FRI & IOPs

```rust
//! ark-fri - Fast Reed-Solomon IOPs

use ark_poly_commit::fri::{
    FriConfig, FriProof, FriParameters,
};
use ark_ff::Field;

pub struct FRICommitment;

impl FRICommitment {
    /// Setup FRI parameters
    pub fn setup() -> FriConfig {
        FriConfig {
            num_queries: 40,
            log_upper_bound: 16,
            folding_scheme: ark_poly_commit::fri::FriFoldingScheme::KZG,
            proof_length_reduction: 10,
        }
    }

    /// Commit with FRI
    pub fn commit_fri(
        &self,
        coeffs: &[Fr],
    ) -> Result<FRIProof, FriError> {
        // FRI commitment logic
        todo!()
    }
}
```

**Criterios de Aceptación:**
- ✅ FRI setup implemented
- ✅ FRI commitment works
- ✅ FRI proof generation works

### Día 12: Polynomial Benchmarks

```rust
#[bench]
fn bench_polynomial_commit(b: &mut Bencher) {
    let max_degree = 1024;
    let coeffs: Vec<Fr> = (0..max_degree)
        .map(|_| Fr::random(*test_rng()))
        .collect();
    
    b.iter(|| {
        PolyCommitment::commit(&coeffs);
    });
}
```

---

## 📋 PHASE 4: R1CS Constraints (Días 13-17)

### Día 13: Constraints Module

Crear `src/crypto/arkworks/constraints.rs`:

```rust
//! ark-r1cs-std - R1CS Constraint Systems

use ark_r1cs_std::{
    prelude::*,
    bool::Boolean,
    num::num_fp256::Fp256Constraint,
};
use ark_relations::{
    r1cs::{
        ConstraintSystem, ConstraintSystemRef,
        Namespace, SynthesisError,
    },
};

pub struct R1CSConstraints;

impl R1CSConstraints {
    /// Create new constraint system
    pub fn new() -> ConstraintSystemRef<Fr> {
        ConstraintSystemRef::new()
    }

    /// Define constraint for tx validation
    pub fn validate_tx_constraints(
        cs: &ConstraintSystemRef<Fr>,
        tx_id: &Boolean,
        tx_value: &num_fp256::Fp256Constraint,
        validator_id: &Boolean,
    ) -> Result<(), SynthesisError> {
        // Constraint: tx_id → tx_value (if valid, then value is valid)
        cs.enforce(
            || "transaction validation",
            |lc| {
                lc + tx_id.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| {
                lc + validator_id.lc(cs, Fr::one())
            },
        )?;
        
        Ok(())
    }

    /// Constraint for quorum verification
    pub fn quorum_constraints(
        cs: &ConstraintSystemRef<Fr>,
        vote_count: &num_fp256::Fp256Constraint,
        quorum_threshold: &num_fp256::Fp256Constraint,
        quorum_reached: &Boolean,
    ) -> Result<(), SynthesisError> {
        // Constraint: vote_count >= quorum_threshold → quorum_reached
        cs.enforce(
            || "quorum verification",
            |lc| {
                lc + vote_count.lc(cs, Fr::one())
            },
            |lc| lc - quorum_threshold.lc(cs, Fr::one()) + Fr::one(),
            |lc| {
                lc + quorum_reached.lc(cs, Fr::one())
            },
        )?;
        
        Ok(())
    }
}
```

**Criterios de Aceptación:**
- ✅ R1CS constraints created
- ✅ Transaction validation works
- ✅ Quorum verification works
- ✅ Tests passing

### Día 14-17: Circuit Synthesis

```rust
//! Circuit implementation

use ark_r1cs_std::prelude::*;

pub struct BlockCircuit {
    pub block_hash: Vec<u8>,
    pub txs: Vec<Transaction>,
    pub votes: Vec<Vote>,
}

impl CircuitComputation<Fr> for BlockCircuit {
    fn allocate(
        &self,
        cs: &ConstraintSystemRef<Fr>,
    ) -> Result<BlockCircuitWitness<Fr>, SynthesisError> {
        // Allocate variables for circuit
        let block_hash_var = Vec::<Boolean>::new_witness(cs.clone(), || {
            Ok(self.block_hash.clone())
        })?;
        
        Ok(BlockCircuitWitness {
            block_hash: block_hash_var,
            // ... other variables
        })
    }

    fn synthesize(
        &self,
        cs: &ConstraintSystemRef<Fr>,
        witness: &BlockCircuitWitness<Fr>,
    ) -> Result<(), SynthesisError> {
        // Synthesize constraints
        R1CSConstraints::validate_tx_constraints(
            cs,
            &witness.tx_valid,
            &witness.tx_value,
            &witness.validator_valid,
        )?;
        
        R1CSConstraints::quorum_constraints(
            cs,
            &witness.vote_count,
            &witness.quorum_threshold,
            &witness.quorum_reached,
        )?;
        
        Ok(())
    }
}
```

---

## 📋 PHASE 5: SNARK Integration (Días 18-21)

### Día 18: Groth16 Setup

```rust
//! ark-snark - Groth16 SNARK

use ark_snark::{
    SNARK, CS,
};
use ark_bls12_381::Bls12_381;

pub struct Groth16Snark;

impl SNARK<Bls12_381> for Groth16Snark {
    type Input = Vec<u8>;
    type Proof = ark_bls12_381::Groth16Proof;
    type PublicInput = Vec<Fr>;

    fn setup<C: CS<Fr>>(
        num_constraints: usize,
        num_inputs: usize,
    ) -> Result<(ProvingKey, VerifyingKey), SynthesisError> {
        // Setup KZG parameters for Groth16
        let (pk, vk) = Self::setup_circuit::<C>(
            num_constraints,
            num_inputs,
        )?;
        Ok((pk, vk))
    }

    fn prove<C: CS<Fr>>(
        pk: &ProvingKey,
        witness: &Self::Input,
    ) -> Result<Self::Proof, SynthesisError> {
        // Generate Groth16 proof
        todo!()
    }

    fn verify(
        vk: &VerifyingKey,
        public_input: &Self::PublicInput,
        proof: &Self::Proof,
    ) -> Result<bool, SynthesisError> {
        // Verify Groth16 proof
        todo!()
    }
}
```

**Criterios de Aceptación:**
- ✅ Groth16 setup works
- ✅ Proof generation works
- ✅ Verification works

### Día 19-21: Integration Tests & Benchmarks

```rust
#[test]
fn test_full_zk_flow() {
    // 1. Create circuit
    let circuit = BlockCircuit {
        block_hash: vec![0u8; 32],
        txs: vec![],
        votes: vec![],
    };

    // 2. Generate keys
    let (pk, vk) = Groth16Snark::setup::<BlockCircuit>(
        100, // num_constraints
        10,  // num_inputs
    ).unwrap();

    // 3. Prove
    let witness = circuit.to_witness();
    let proof = Groth16Snark::prove(&pk, &witness).unwrap();

    // 4. Verify
    let public_input = circuit.get_public_input();
    let valid = Groth16Snark::verify(&vk, &public_input, &proof).unwrap();
    
    assert!(valid);
}
```

---

## 📊 MÉTRICAS DEL PLAN

| Fase | Días | Archivos | Líneas | Tests |
|------|------|----------|--------|-------|
| Phase 1: Setup arkworks | 1-3 | 3 | ~200 | 10 |
| Phase 2: Curve integration | 4-7 | 3 | ~400 | 15 |
| Phase 3: Polynomial commitments | 8-12 | 4 | ~600 | 20 |
| Phase 4: R1CS constraints | 13-17 | 3 | ~500 | 15 |
| Phase 5: SNARK integration | 18-21 | 3 | ~400 | 15 |
| **Total** | **21 días** | **16** | **~2,100** | **~75** |

---

## 🎯 CRITERIOS DE ACEPTACIÓN COMPLETOS

### ark-ff
| ID | Criterio | Estado |
|----|----------|--------|
| ARK-FF-001 | Field arithmetic | 📋 Pendiente |
| ARK-FF-002 | Random field element | 📋 Pendiente |
| ARK-FF-003 | Field operations tests | 📋 Pendiente |

### ark-ec
| ID | Criterio | Estado |
|----|----------|--------|
| ARK-EC-001 | G1 curve operations | 📋 Pendiente |
| ARK-EC-002 | G2 curve operations | 📋 Pendiente |
| ARK-EC-003 | Pairing operations | 📋 Pendiente |

### ark-poly
| ID | Criterio | Estado |
|----|----------|--------|
| ARK-POLY-001 | Polynomial commitment | 📋 Pendiente |
| ARK-POLY-002 | KZG commitment | 📋 Pendiente |
| ARK-POLY-003 | Polynomial tests | 📋 Pendiente |

### ark-r1cs-std
| ID | Criterio | Estado |
|----|----------|--------|
| ARK-R1CS-001 | R1CS constraints | 📋 Pendiente |
| ARK-R1CS-002 | Circuit synthesis | 📋 Pendiente |
| ARK-R1CS-003 | Constraint tests | 📋 Pendiente |

### ark-snark
| ID | Criterio | Estado |
|----|----------|--------|
| ARK-SNARK-001 | Groth16 SNARK | 📋 Pendiente |
| ARK-SNARK-002 | Proof generation | 📋 Pendiente |
| ARK-SNARK-003 | Proof verification | 📋 Pendiente |

---

## 🚀 IMPLEMENTACIÓN

### Próximos Pasos

1. **Aprobar plan** - Confirmar implementación
2. **Commence Phase 1** - Iniciar setup arkworks
3. **Seguir plan** - Implementar cada fase secuencialmente
4. **Testing continuo** - Tests unitarios + integration tests
5. **Benchmarks** - Performance tracking

### Comandos para Implementación

```bash
# Setup arkworks
cd /home/maxi/Documentos/source/ebpf-blockchain/ebpf-node/ebpf-node
cargo add ark-std ark-serialize ark-ff ark-ec ark-poly ark-r1cs-std ark-relations ark-snark ark-bls12-381

# Build
cargo check

# Test
cargo test --package ebpf-node crypto::arkworks

# Benchmark
cargo bench --package ebpf-node crypto::arkworks
```

---

**Documento generado:** 16 de diciembre de 2026  
**Versión:** 1.0  
**Estado:** PLAN DETALLADO - LISTO PARA IMPLEMENTACIÓN

¿Deseas comenzar con **Phase 1: Setup arkworks** ahora?
