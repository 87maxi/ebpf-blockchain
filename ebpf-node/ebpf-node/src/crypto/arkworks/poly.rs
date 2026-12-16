//! ark-poly - Polynomial Commitments
//!
//! Polynomial commitment schemes for ZK proofs:
//! - KZG (Kate-Zaverucha-Goldberg) commitments
//! - FRI (Fast Reed-Solomon Interactive Proofs)
//! - Evaluation domains with FFT

use super::arkworks::{Fr, G1Affine, G1Projective};
use ark_poly::{
    Polynomial,
    UnivariatePolynomial,
    EvaluationDomain,
    Radix2EvaluationDomain,
};
use ark_poly_commit::
    PolynomialCommitment,
    KZG10,
    SRS,
    GenericSRS,
    LinearSRS;

/// KZG Polynomial Commitment parameters
#[derive(Clone, Debug)]
pub struct KZGParams {
    /// SRS (Common Reference String) for KZG
    #[allow(dead_code)]
    srs: GenericSRS<G1Affine>,
}

/// Polynomial commitment scheme
#[derive(Clone, Debug)]
pub struct PolyCommitment {
    params: KZGParams,
}

// =============================================================================
// Polynomial Operations
// =============================================================================

impl PolyCommitment {
    /// Create new KZG commitment with trusted setup
    ///
    /// # Safety
    /// This requires a trusted setup. For production, use MPC-based setup.
    /// For PoC/testing, use synthetic SRS (NOT SECURE for production).
    pub fn setup(max_degree: usize) -> Self {
        // For PoC: use synthetic SRS (INSECURE - for testing only!)
        // Production MUST use MPC-based trusted setup
        let srs = GenericSRS::<G1Affine>::new(max_degree);
        
        Self {
            params: KZGParams { srs },
        }
    }

    /// Commit to a polynomial
    pub fn commit(
        &self,
        coeffs: &[Fr],
    ) -> Result<Vec<u8>, PolyCommitError> {
        if coeffs.is_empty() {
            return Err(PolyCommitError::EmptyPolynomial);
        }

        // Create dense polynomial
        let poly = DensePolynomial::<Fr>::from_coefficients_vec(
            coeffs.to_vec()
        );

        // KZG commitment
        let commitment = KZG10::<ark_bls12_381::Bls12>::commit(&self.params.srs, &poly);
        
        // Serialize commitment (G1Affine -> bytes)
        let commitment_bytes = commitment.serialize_uncompressed().unwrap();
        
        Ok(commitment_bytes)
    }

    /// Open polynomial at a point
    pub fn open(
        &self,
        coeffs: &[Fr],
        point: Fr,
    ) -> Result<(Fr, Vec<u8>), PolyCommitError> {
        if coeffs.is_empty() {
            return Err(PolyCommitError::EmptyPolynomial);
        }

        let poly = DensePolynomial::<Fr>::from_coefficients_vec(
            coeffs.to_vec()
        );

        // Evaluate polynomial at point
        let evaluation = poly.evaluate(&point);

        // Open the polynomial (create proof)
        let proof = KZG10::<ark_bls12_381::Bls12>::open(
            &self.params.srs,
            &poly,
            point,
            *super::test_rng(),
        ).unwrap();

        let proof_bytes = proof.serialize_uncompressed().unwrap();

        Ok((evaluation, proof_bytes))
    }

    /// Verify opening proof
    pub fn verify_opening(
        &self,
        commitment: &[u8],
        point: Fr,
        evaluation: Fr,
        proof: &[u8],
    ) -> Result<bool, PolyCommitError> {
        if commitment.is_empty() || proof.is_empty() {
            return Err(PolyCommitError::InvalidProof);
        }

        // Deserialize commitment
        let commitment: G1Affine = G1Affine::deserialize_unchecked(commitment)
            .map_err(|_| PolyCommitError::InvalidCommitment)?;

        // Deserialize proof
        let proof: ark_poly_commit::kzg10::Proof<G1Affine> = 
            ark_poly_commit::kzg10::Proof::deserialize_unchecked(proof)
            .map_err(|_| PolyCommitError::InvalidProof)?;

        // Verify using KZG
        let result = KZG10::<ark_bls12_381::Bls12>::verify(
            &self.params.srs,
            &commitment,
            point,
            evaluation,
            &proof,
        ).unwrap();

        Ok(result)
    }

    /// Get parameters for commitment
    #[allow(dead_code)]
    pub fn parameters(&self) -> &KZGParams {
        &self.params
    }
}

// =============================================================================
// Evaluation Domain Operations
// =============================================================================

/// Evaluation domain for FFT
#[derive(Clone, Debug)]
pub struct EvaluationDomainOps;

impl EvaluationDomainOps {
    /// Create evaluation domain of size 2^n
    pub fn create(size: usize) -> Option<Radix2EvaluationDomain<Fr>> {
        if !size.is_power_of_two() {
            return None;
        }

        Radix2EvaluationDomain::<Fr>::new(size)
    }

    /// Apply FFT to polynomial coefficients
    pub fn fft(
        domain: &Radix2EvaluationDomain<Fr>,
        coeffs: &[Fr],
    ) -> Vec<Fr> {
        domain.fft(coeffs)
    }

    /// Apply inverse FFT
    pub fn ifft(
        domain: &Radix2EvaluationDomain<Fr>,
        evaluations: &[Fr],
    ) -> Vec<Fr> {
        domain.ifft(evaluations)
    }

    /// Evaluate polynomial at domain points
    pub fn evaluate_all(
        domain: &Radix2EvaluationDomain<Fr>,
        coeffs: &[Fr],
    ) -> Vec<Fr> {
        domain.evaluate_polynomial_at_domain_points(coeffs)
    }
}

// =============================================================================
// FRI (Fast Reed-Solomon Interactive Proofs)
// =============================================================================

/// FRI parameters for polynomial commitment
#[derive(Clone, Debug)]
pub struct FriConfig {
    /// Number of queries for soundness
    pub num_queries: usize,
    /// Log of domain size
    pub log_upper_bound: usize,
    /// Proof length reduction factor
    pub proof_length_reduction: usize,
}

impl Default for FriConfig {
    fn default() -> Self {
        Self {
            num_queries: 40,
            log_upper_bound: 16,
            proof_length_reduction: 10,
        }
    }
}

#[allow(dead_code)]
pub struct FriCommitment;

#[allow(dead_code)]
impl FriCommitment {
    /// Setup FRI parameters
    pub fn setup(config: FriConfig) -> Self {
        Self
    }

    /// Commit with FRI (simplified for PoC)
    pub fn commit(
        &self,
        _coeffs: &[Fr],
        _config: &FriConfig,
    ) -> Result<Vec<u8>, PolyCommitError> {
        // TODO: Implement full FRI commitment
        // For PoC: return placeholder
        Ok(vec![])
    }
}

// =============================================================================
// Error Types
// =============================================================================

/// Polynomial commitment errors
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolyCommitError {
    /// Empty polynomial coefficients
    EmptyPolynomial,
    /// Invalid commitment format
    InvalidCommitment,
    /// Invalid proof format
    InvalidProof,
    /// Verification failed
    VerificationFailed,
    /// Degree exceeds maximum
    DegreeExceeded,
    /// Domain size invalid
    InvalidDomainSize,
}

impl std::fmt::Display for PolyCommitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PolyCommitError::EmptyPolynomial => {
                write!(f, "Empty polynomial coefficients")
            }
            PolyCommitError::InvalidCommitment => {
                write!(f, "Invalid commitment format")
            }
            PolyCommitError::InvalidProof => {
                write!(f, "Invalid proof format")
            }
            PolyCommitError::VerificationFailed => {
                write!(f, "Verification failed")
            }
            PolyCommitError::DegreeExceeded => {
                write!(f, "Degree exceeds maximum")
            }
            PolyCommitError::InvalidDomainSize => {
                write!(f, "Domain size must be power of 2")
            }
        }
    }
}

impl std::error::Error for PolyCommitError {}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use ark_poly::Polynomial;

    #[test]
    fn test_kzg_setup() {
        let commitment = PolyCommitment::setup(64);
        assert!(true); // Just verify setup doesn't panic
    }

    #[test]
    fn test_commit() {
        let commitment = PolyCommitment::setup(64);
        let coeffs = vec![
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
        ];

        let result = commitment.commit(&coeffs);
        assert!(result.is_ok());
        
        let bytes = result.unwrap();
        assert!(!bytes.is_empty());
    }

    #[test]
    fn test_open() {
        let commitment = PolyCommitment::setup(64);
        let coeffs = vec![
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
        ];

        let point = Fr::from(5u64);
        let (evaluation, proof) = commitment.open(&coeffs, point).unwrap();

        // Verify evaluation is correct
        let poly = DensePolynomial::<Fr>::from_coefficients_vec(coeffs.clone());
        let expected = poly.evaluate(&point);
        assert_eq!(evaluation, expected);

        assert!(!proof.is_empty());
    }

    #[test]
    fn test_verify_opening() {
        let commitment = PolyCommitment::setup(64);
        let coeffs = vec![
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
        ];

        let point = Fr::from(5u64);
        let (evaluation, proof) = commitment.open(&coeffs, point).unwrap();
        let commitment_bytes = commitment.commit(&coeffs).unwrap();

        let result = commitment.verify_opening(
            &commitment_bytes,
            point,
            evaluation,
            &proof,
        );

        assert!(result.unwrap());
    }

    #[test]
    fn test_evaluate_domain() {
        let domain = EvaluationDomainOps::create(8).unwrap();
        let coeffs = vec![
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
            Fr::from(4u64),
        ];

        let evaluations = EvaluationDomainOps::evaluate_all(&domain, &coeffs);
        assert_eq!(evaluations.len(), 8);
    }

    #[test]
    fn test_fft_ifft() {
        let domain = EvaluationDomainOps::create(8).unwrap();
        let coeffs = vec![
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
            Fr::from(4u64),
        ];

        // FFT
        let evals = EvaluationDomainOps::fft(&domain, &coeffs);
        
        // IFFT
        let recovered = EvaluationDomainOps::ifft(&domain, &evals);

        // Coefficients should match (with some precision)
        for (orig, rec) in coeffs.iter().zip(recovered.iter()) {
            assert_eq!(orig, rec);
        }
    }

    #[test]
    fn test_empty_polynomial() {
        let commitment = PolyCommitment::setup(64);
        
        let result = commitment.commit(&[]);
        assert!(result.is_err());
        
        match result.unwrap_err() {
            PolyCommitError::EmptyPolynomial => {},
            _ => panic!("Expected EmptyPolynomial error"),
        }
    }

    #[test]
    fn test_invalid_domain_size() {
        let domain = EvaluationDomainOps::create(7); // Not power of 2
        assert!(domain.is_none());
    }
}
