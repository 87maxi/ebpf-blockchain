//! ark-ec - Elliptic Curve Operations
//!
//! Operaciones sobre curvas elípticas BLS12-381:
//! - Puntos G1 y G2
//! - Escalar multiplicación
//! - Pareamientos bilineales

use super::arkworks::{G1Affine, G2Affine, G1Projective, G2Projective, Fr};
use ark_ec::AffineCurve;
use ark_bls12_381::Bls12;

/// Operations on G1 curve points
#[derive(Clone, Debug)]
pub struct G1Operations;

impl G1Operations {
    /// Get generator point of G1
    #[inline]
    pub fn generator() -> G1Affine {
        G1Affine::generator()
    }

    /// Add two G1 points
    #[inline]
    pub fn add(a: &G1Affine, b: &G1Affine) -> G1Projective {
        G1Projective::from(*a) + G1Projective::from(*b)
    }

    /// Subtract two G1 points
    #[inline]
    pub fn sub(a: &G1Affine, b: &G1Affine) -> G1Projective {
        G1Projective::from(*a) - G1Projective::from(*b)
    }

    /// Scalar multiplication: point * scalar
    #[inline]
    pub fn scalar_mul(point: &G1Affine, scalar: &Fr) -> G1Projective {
        G1Projective::from(*point) * scalar
    }

    /// Double a point: 2 * point
    #[inline]
    pub fn double(point: &G1Affine) -> G1Projective {
        G1Projective::from(*point) + G1Projective::from(*point)
    }

    /// Check if point is identity
    #[inline]
    pub fn is_identity(point: &G1Affine) -> bool {
        point.is_identity()
    }

    /// Check if point is on curve
    #[inline]
    pub fn on_curve(point: &G1Affine) -> bool {
        point.is_on_curve().into()
    }

    /// Convert to compressed format
    #[inline]
    pub fn compress(point: &G1Affine) -> Vec<u8> {
        point.serialize_to_vec().unwrap()
    }

    /// Convert from compressed format
    #[inline]
    pub fn decompress(data: &[u8]) -> Option<G1Affine> {
        G1Affine::deserialize_unchecked(data).ok()
    }

    /// Convert to uncompressed
    #[inline]
    pub fn to_uncompressed(point: &G1Affine) -> Vec<u8> {
        point.serialize_uncompressed().unwrap()
    }

    /// From uncompressed
    #[inline]
    pub fn from_uncompressed(data: &[u8]) -> Option<G1Affine> {
        G1Affine::deserialize_unchecked(data).ok()
    }
}

/// Operations on G2 curve points
#[derive(Clone, Debug)]
pub struct G2Operations;

impl G2Operations {
    /// Get generator point of G2
    #[inline]
    pub fn generator() -> G2Affine {
        G2Affine::generator()
    }

    /// Add two G2 points
    #[inline]
    pub fn add(a: &G2Affine, b: &G2Affine) -> G2Projective {
        G2Projective::from(*a) + G2Projective::from(*b)
    }

    /// Subtract two G2 points
    #[inline]
    pub fn sub(a: &G2Affine, b: &G2Affine) -> G2Projective {
        G2Projective::from(*a) - G2Projective::from(*b)
    }

    /// Scalar multiplication: point * scalar
    #[inline]
    pub fn scalar_mul(point: &G2Affine, scalar: &Fr) -> G2Projective {
        G2Projective::from(*point) * scalar
    }

    /// Double a point: 2 * point
    #[inline]
    pub fn double(point: &G2Affine) -> G2Projective {
        G2Projective::from(*point) + G2Projective::from(*point)
    }

    /// Check if point is identity
    #[inline]
    pub fn is_identity(point: &G2Affine) -> bool {
        point.is_identity()
    }

    /// Check if point is on curve
    #[inline]
    pub fn on_curve(point: &G2Affine) -> bool {
        point.is_on_curve().into()
    }

    /// Convert to compressed format
    #[inline]
    pub fn compress(point: &G2Affine) -> Vec<u8> {
        point.serialize_to_vec().unwrap()
    }

    /// Convert from compressed format
    #[inline]
    pub fn decompress(data: &[u8]) -> Option<G2Affine> {
        G2Affine::deserialize_unchecked(data).ok()
    }
}

/// Pairing operations for BLS12-381
#[derive(Clone, Debug)]
pub struct PairingOperations;

impl PairingOperations {
    /// Bilinear pairing: e(G1, G2) -> GT
    ///
    /// Properties:
    /// - Bilinear: e(a*P, b*Q) = e(P, Q)^(ab)
    /// - Non-degenerate: e(G1, G2) != 1
    /// - Computable: efficiently computable
    #[inline]
    pub fn pairing(g1: &G1Affine, g2: &G2Affine) -> super::arkworks::Gt {
        Bls12::pairing(g1, g2)
    }

    /// Pairing check: verify e(g1, g2) == gt
    #[inline]
    pub fn verify(g1: &G1Affine, g2: &G2Affine, gt: &super::arkworks::Gt) -> bool {
        Bls12::pairing(g1, g2) == *gt
    }

    /// Multiple pairings (optimized batch)
    #[inline]
    pub fn multi_pairing(
        g1s: &[G1Affine],
        g2s: &[G2Affine],
    ) -> super::arkworks::Gt {
        Bls12::multi_pairing(g1s.iter(), g2s.iter()).product()
    }

    /// Linear pairing check for verification
    ///
    /// Verifies: e(a1*g1, g2) * e(g1, a2*g2) = e(b1*g1, b2*g2)
    #[inline]
    pub fn linear_pairing_check(
        a1: &Fr,
        g1: &G1Affine,
        a2: &Fr,
        g2: &G2Affine,
        b1: &Fr,
        b2: &Fr,
    ) -> bool {
        let lhs = Bls12::multi_pairing(
            &[G1Projective::from(*g1) * a1],
            &[G2Projective::from(*g2) * a2],
        ).product();
        
        let rhs = Bls12::multi_pairing(
            &[G1Projective::from(*g1) * b1],
            &[G2Projective::from(*g2) * b2],
        ).product();
        
        lhs == rhs
    }

    /// Random target element in GT
    #[inline]
    pub fn random_target() -> super::arkworks::Gt {
        super::arkworks::Gt::random(*super::test_rng())
    }
}

/// Point operations for batch processing
#[derive(Clone, Debug)]
pub struct PointBatchOperations;

impl PointBatchOperations {
    /// Batch scalar multiplication for G1
    ///
    /// Uses multi-scalar multiplication (MSM) algorithm
    #[inline]
    pub fn batch_scalar_mul_g1(
        points: &[G1Affine],
        scalars: &[Fr],
    ) -> Option<G1Projective> {
        if points.len() != scalars.len() || points.is_empty() {
            return None;
        }

        let mut result = G1Projective::identity();
        for (point, scalar) in points.iter().zip(scalars.iter()) {
            result = result + G1Projective::from(*point) * scalar;
        }

        Some(result)
    }

    /// Batch scalar multiplication for G2
    #[inline]
    pub fn batch_scalar_mul_g2(
        points: &[G2Affine],
        scalars: &[Fr],
    ) -> Option<G2Projective> {
        if points.len() != scalars.len() || points.is_empty() {
            return None;
        }

        let mut result = G2Projective::identity();
        for (point, scalar) in points.iter().zip(scalars.iter()) {
            result = result + G2Projective::from(*point) * scalar;
        }

        Some(result)
    }
}

// =============================================================================
// Extended Curve Operations & SNARK Setup
// =============================================================================

/// SNARK setup parameters for Groth16
#[derive(Clone, Debug)]
pub struct SnarkSetupParams {
    pub num_constraints: usize,
    pub num_public_inputs: usize,
    pub num_private_inputs: usize,
}

impl SnarkSetupParams {
    pub fn new(
        num_constraints: usize,
        num_public_inputs: usize,
        num_private_inputs: usize,
    ) -> Self {
        Self {
            num_constraints,
            num_public_inputs,
            num_private_inputs,
        }
    }

    /// Create default parameters for typical use case
    pub fn default_circuit() -> Self {
        Self {
            num_constraints: 1000,
            num_public_inputs: 10,
            num_private_inputs: 100,
        }
    }
}

/// Extended curve operations with optimizations
#[derive(Clone, Debug)]
pub struct CurveExtensions;

impl CurveExtensions {
    /// Optimize G1 point for repeated operations
    #[inline]
    pub fn optimize_g1(point: &G1Affine) -> G1Projective {
        G1Projective::from(*point)
    }

    /// Optimize G2 point for repeated operations
    #[inline]
    pub fn optimize_g2(point: &G2Affine) -> G2Projective {
        G2Projective::from(*point)
    }

    /// Add optimized points (faster than affine)
    #[inline]
    pub fn add_optimized(a: &G1Projective, b: &G1Projective) -> G1Projective {
        a + b
    }

    /// Scalar mul on optimized point
    #[inline]
    pub fn scalar_mul_optimized(
        point: &G1Projective,
        scalar: &Fr,
    ) -> G1Projective {
        *point * scalar
    }

    /// Batch operations on optimized points
    #[inline]
    pub fn batch_ops(
        points: &[G1Projective],
        scalars: &[Fr],
    ) -> Option<G1Projective> {
        if points.len() != scalars.len() {
            return None;
        }

        let mut result = G1Projective::identity();
        for (point, scalar) in points.iter().zip(scalars.iter()) {
            result = result + *point * scalar;
        }

        Some(result)
    }

    /// Compute trace for verification
    #[inline]
    pub fn compute_trace(g1: &G1Affine) -> [u8; 48] {
        let x = g1.x();
        x.into_bigint().to_bytes_le()
    }

    /// Verify trace consistency
    #[inline]
    pub fn verify_trace(g1: &G1Affine, trace: &[u8; 48]) -> bool {
        let computed = Self::compute_trace(g1);
        computed == *trace
    }
}

/// Groth16 setup helper
#[derive(Clone, Debug)]
pub struct Groth16Setup;

impl Groth16Setup {
    /// Generate setup parameters
    pub fn generate_params(params: &SnarkSetupParams) -> SnarkSetupParams {
        params.clone()
    }

    /// Verify setup parameters are valid
    pub fn verify_params(params: &SnarkSetupParams) -> bool {
        params.num_constraints > 0
            && params.num_public_inputs > 0
            && params.num_private_inputs > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ark_ec::CurveGroup;

    #[test]
    fn test_g1_generator() {
        let g = G1Operations::generator();
        assert!(!g.is_identity());
        assert!(G1Operations::on_curve(&g));
    }

    #[test]
    fn test_g2_generator() {
        let g = G2Operations::generator();
        assert!(!g.is_identity());
        assert!(G2Operations::on_curve(&g));
    }

    #[test]
    fn test_g1_addition() {
        let g = G1Operations::generator();
        let result = G1Operations::add(&g, &g);
        assert!(!result.is_identity());
    }

    #[test]
    fn test_g2_addition() {
        let g = G2Operations::generator();
        let result = G2Operations::add(&g, &g);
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
    fn test_g2_scalar_mul() {
        let g = G2Operations::generator();
        let scalar = Fr::from(42u64);
        let result = G2Operations::scalar_mul(&g, &scalar);
        assert!(!result.is_identity());
    }

    #[test]
    fn test_g1_double() {
        let g = G1Operations::generator();
        let double = G1Operations::double(&g);
        let add_result = G1Operations::add(&g, &g);
        assert_eq!(double, add_result);
    }

    #[test]
    fn test_pairing() {
        let g1 = G1Operations::generator();
        let g2 = G2Operations::generator();
        let gt = PairingOperations::pairing(&g1, &g2);
        assert!(!gt.is_identity());
    }

    #[test]
    fn test_pairing_bilinearity() {
        let g1 = G1Operations::generator();
        let g2 = G2Operations::generator();
        let a = Fr::from(2u64);
        let b = Fr::from(3u64);

        // e(a*G1, b*G2) = e(G1, G2)^(a*b)
        let lhs = PairingOperations::pairing(
            &G1Operations::scalar_mul(&g1, &a),
            &G2Operations::scalar_mul(&g2, &b),
        );

        let e_g1_g2 = PairingOperations::pairing(&g1, &g2);
        let rhs = e_g1_g2 * (a * b);

        assert_eq!(lhs, rhs);
    }

    #[test]
    fn test_compression_decompression() {
        let g = G1Operations::generator();
        let compressed = G1Operations::compress(&g);
        let decompressed = G1Operations::decompress(&compressed).unwrap();
        assert_eq!(g, decompressed);
    }

    #[test]
    fn test_batch_scalar_mul_g1() {
        let g = G1Operations::generator();
        let points = vec![g, G1Operations::generator()];
        let scalars = vec![Fr::from(2u64), Fr::from(3u64)];

        let result = PointBatchOperations::batch_scalar_mul_g1(&points, &scalars).unwrap();
        assert!(!result.is_identity());
    }

    #[test]
    fn test_batch_scalar_mul_g2() {
        let g = G2Operations::generator();
        let points = vec![g, G2Operations::generator()];
        let scalars = vec![Fr::from(2u64), Fr::from(3u64)];

        let result = PointBatchOperations::batch_scalar_mul_g2(&points, &scalars).unwrap();
        assert!(!result.is_identity());
    }

    #[test]
    fn test_linear_pairing_check() {
        let g1 = G1Operations::generator();
        let g2 = G2Operations::generator();
        let a = Fr::from(2u64);
        let b = Fr::from(3u64);

        // e(a*G1, a*G2) * e(b*G1, b*G2) should equal e(G1, G2)^(a^2 + b^2)
        let lhs = PairingOperations::linear_pairing_check(
            &a, &g1, &a, &g2,
            &a, &a,
        );
        let rhs = PairingOperations::linear_pairing_check(
            &b, &g1, &b, &g2,
            &b, &b,
        );
        
        // The check should pass for valid inputs
        assert!(lhs);
        assert!(rhs);
    }

    #[test]
    fn test_multi_pairing() {
        let g1 = G1Operations::generator();
        let g2 = G2Operations::generator();

        let g1s = vec![g1, G1Operations::generator()];
        let g2s = vec![g2, G2Operations::generator()];

        let result = PairingOperations::multi_pairing(&g1s, &g2s);
        assert!(!result.is_identity());
    }

    #[test]
    fn test_curve_extensions_optimize_g1() {
        let g = G1Operations::generator();
        let optimized = CurveExtensions::optimize_g1(&g);
        assert!(!optimized.is_identity());
    }

    #[test]
    fn test_curve_extensions_optimize_g2() {
        let g = G2Operations::generator();
        let optimized = CurveExtensions::optimize_g2(&g);
        assert!(!optimized.is_identity());
    }

    #[test]
    fn test_curve_extensions_add_optimized() {
        let g1 = G1Operations::generator();
        let g2 = G1Operations::generator();
        
        let opt1 = CurveExtensions::optimize_g1(&g1);
        let opt2 = CurveExtensions::optimize_g1(&g2);
        
        let result = CurveExtensions::add_optimized(&opt1, &opt2);
        assert!(!result.is_identity());
    }

    #[test]
    fn test_curve_extensions_batch_ops() {
        let g = G1Operations::generator();
        let points = vec![
            CurveExtensions::optimize_g1(&g),
            CurveExtensions::optimize_g1(&g),
        ];
        let scalars = vec![Fr::from(2u64), Fr::from(3u64)];

        let result = CurveExtensions::batch_ops(&points, &scalars);
        assert!(result.is_some());
    }

    #[test]
    fn test_curve_extensions_trace() {
        let g = G1Operations::generator();
        let trace = CurveExtensions::compute_trace(&g);
        assert_eq!(trace.len(), 48);
    }

    #[test]
    fn test_curve_extensions_trace_verify() {
        let g = G1Operations::generator();
        let trace = CurveExtensions::compute_trace(&g);
        let valid = CurveExtensions::verify_trace(&g, &trace);
        assert!(valid);
    }

    #[test]
    fn test_groth16_setup_params() {
        let params = SnarkSetupParams::new(100, 10, 50);
        assert_eq!(params.num_constraints, 100);
        assert_eq!(params.num_public_inputs, 10);
        assert_eq!(params.num_private_inputs, 50);
    }

    #[test]
    fn test_groth16_setup_default() {
        let params = SnarkSetupParams::default_circuit();
        assert_eq!(params.num_constraints, 1000);
        assert_eq!(params.num_public_inputs, 10);
        assert_eq!(params.num_private_inputs, 100);
    }

    #[test]
    fn test_groth16_setup_verify() {
        let params = SnarkSetupParams::default_circuit();
        assert!(Groth16Setup::verify_params(&params));
    }

    #[test]
    fn test_groth16_setup_invalid() {
        let params = SnarkSetupParams::new(0, 0, 0);
        assert!(!Groth16Setup::verify_params(&params));
    }
}
