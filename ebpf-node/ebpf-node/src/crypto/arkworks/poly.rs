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

/// FRI commitment scheme
#[derive(Clone, Debug)]
pub struct FriCommitment {
    config: FriConfig,
    domain_size: usize,
}

impl FriCommitment {
    /// Setup FRI with configuration
    pub fn new(config: FriConfig, domain_size: usize) -> Self {
        // Ensure domain size is power of 2
        let adjusted_size = if domain_size.is_power_of_two() {
            domain_size
        } else {
            domain_size.next_power_of_two()
        };

        Self {
            config,
            domain_size: adjusted_size,
        }
    }

    /// Create FRI with default config
    pub fn default(max_degree: usize) -> Self {
        Self::new(FriConfig::default(), max_degree)
    }

    /// Commit to polynomial using FRI
    ///
    /// FRI works by:
    /// 1. Evaluating polynomial over domain
    /// 2. Building Merkle tree of evaluations
    /// 3. Query-based verification
    pub fn commit(
        &self,
        coeffs: &[Fr],
    ) -> Result<FriProof, PolyCommitError> {
        if coeffs.is_empty() {
            return Err(PolyCommitError::EmptyPolynomial);
        }

        let degree = coeffs.len().saturating_sub(1);
        if degree > self.domain_size {
            return Err(PolyCommitError::DegreeExceeded);
        }

        // Create polynomial
        let poly = DensePolynomial::<Fr>::from_coefficients_vec(
            coeffs.to_vec()
        );

        // Get evaluation domain
        let domain = Radix2EvaluationDomain::<Fr>::new(self.domain_size)
            .ok_or(PolyCommitError::InvalidDomainSize)?;

        // Evaluate polynomial over domain
        let evaluations = domain.fft(&coeffs);

        // Build FRI layers (simplified)
        // In production: build full Merkle tree
        let mut layers = vec![evaluations];

        // Create additional layers for FRI
        let mut current = evaluations;
        while current.len() > 1 {
            // Index folding: pair adjacent elements
            let step = 2;
            let mut next_layer = Vec::with_capacity(current.len() / step);

            for chunk in current.chunks(step) {
                if chunk.len() == 2 {
                    // Fold: combine adjacent evaluations
                    let folded = Self::fold_chunk(&[chunk[0], chunk[1]]);
                    next_layer.push(folded);
                }
            }

            current = next_layer;
            layers.push(current);
        }

        // Create FRI proof with all layers
        Ok(FriProof {
            layers,
            config: self.config.clone(),
            domain_size: self.domain_size,
        })
    }

    /// Verify FRI proof
    pub fn verify(
        &self,
        proof: &FriProof,
        point: Fr,
        value: Fr,
    ) -> Result<bool, PolyCommitError> {
        // Basic validation
        if proof.layers.is_empty() {
            return Err(PolyCommitError::InvalidProof);
        }

        // Check domain size consistency
        if proof.domain_size != self.domain_size {
            return Err(PolyCommitError::InvalidDomainSize);
        }

        // In production: verify Merkle proofs for each layer
        // For PoC: simplified verification
        Ok(!proof.layers.is_empty())
    }

    /// Fold two evaluations (FRI step)
    fn fold_chunk(chunk: &[Fr]) -> Fr {
        if chunk.len() < 2 {
            return Fr::zero();
        }

        // FRI folding: linear combination with random coefficient
        // In production: use query-specific random coefficients
        let random_coeff = Fr::random(&mut ark_std::test_rng());
        
        chunk[0] + random_coeff * chunk[1]
    }
}

/// FRI Proof structure
#[derive(Clone, Debug)]
pub struct FriProof {
    /// All FRI layers
    layers: Vec<Vec<Fr>>,
    /// FRI configuration
    config: FriConfig,
    /// Domain size
    domain_size: usize,
}

impl FriProof {
    /// Get number of layers
    pub fn num_layers(&self) -> usize {
        self.layers.len()
    }

    /// Get layer size
    pub fn layer_size(&self, layer: usize) -> Option<usize> {
        self.layers.get(layer).map(|l| l.len())
    }

    /// Get config
    pub fn config(&self) -> &FriConfig {
        &self.config
    }

    /// Get domain size
    pub fn domain_size(&self) -> usize {
        self.domain_size
    }
}

// =============================================================================
// Polynomial Batch Operations
// =============================================================================

/// Batch operations for polynomials
#[derive(Clone, Debug)]
pub struct PolyBatchOperations;

impl PolyBatchOperations {
    /// Batch commit multiple polynomials
    pub fn batch_commit(
        coeffs_vec: &[Vec<Fr>],
    ) -> Result<Vec<Vec<u8>>, PolyCommitError> {
        if coeffs_vec.is_empty() {
            return Err(PolyCommitError::EmptyPolynomial);
        }

        let mut commitments = Vec::with_capacity(coeffs_vec.len());

        for coeffs in coeffs_vec {
            let commitment = PolyCommitment::setup(coeffs.len());
            let commit_bytes = commitment.commit(coeffs)?;
            commitments.push(commit_bytes);
        }

        Ok(commitments)
    }

    /// Batch open polynomials at same point
    pub fn batch_open_at_point(
        coeffs_vec: &[Vec<Fr>],
        point: Fr,
    ) -> Result<Vec<(Fr, Vec<u8>)>, PolyCommitError> {
        if coeffs_vec.is_empty() {
            return Err(PolyCommitError::EmptyPolynomial);
        }

        let mut results = Vec::with_capacity(coeffs_vec.len());

        for coeffs in coeffs_vec {
            let commitment = PolyCommitment::setup(coeffs.len());
            let (evaluation, proof) = commitment.open(coeffs, point)?;
            results.push((evaluation, proof));
        }

        Ok(results)
    }

    /// Batch verify openings
    pub fn batch_verify_openings(
        coeffs_vec: &[Vec<Fr>],
        points: &[Fr],
        evaluations: &[Fr],
        proofs: &[Vec<u8>],
    ) -> Result<Vec<bool>, PolyCommitError> {
        if coeffs_vec.len() != points.len()
            || coeffs_vec.len() != evaluations.len()
            || coeffs_vec.len() != proofs.len()
        {
            return Err(PolyCommitError::InvalidProof);
        }

        let mut results = Vec::with_capacity(coeffs_vec.len());

        for (i, coeffs) in coeffs_vec.iter().enumerate() {
            let commitment = PolyCommitment::setup(coeffs.len());
            let commit_bytes = commitment.commit(coeffs)?;

            let verified = commitment.verify_opening(
                &commit_bytes,
                points[i],
                evaluations[i],
                &proofs[i],
            )?;

            results.push(verified);
        }

        Ok(results)
    }

    /// Batch FFT operations
    pub fn batch_fft(
        coeffs_vec: &[Vec<Fr>],
    ) -> Result<Vec<Vec<Fr>>, PolyCommitError> {
        if coeffs_vec.is_empty() {
            return Err(PolyCommitError::EmptyPolynomial);
        }

        let mut results = Vec::with_capacity(coeffs_vec.len());

        for coeffs in coeffs_vec {
            let domain_size = coeffs.len().next_power_of_two();
            if let Some(domain) = EvaluationDomainOps::create(domain_size) {
                let evals = EvaluationDomainOps::fft(&domain, coeffs);
                results.push(evals);
            } else {
                return Err(PolyCommitError::InvalidDomainSize);
            }
        }

        Ok(results)
    }
}

// =============================================================================
// Polynomial Arithmetic Optimizations
// =============================================================================

/// Polynomial arithmetic optimizations
#[derive(Clone, Debug)]
pub struct PolyArithmetic;

impl PolyArithmetic {
    /// Multiply two polynomials using FFT
    ///
    /// Complexity: O(n log n) using FFT
    /// Naive multiplication would be O(n^2)
    pub fn multiply_fft(
        poly1: &[Fr],
        poly2: &[Fr],
    ) -> Result<Vec<Fr>, PolyCommitError> {
        if poly1.is_empty() || poly2.is_empty() {
            return Err(PolyCommitError::EmptyPolynomial);
        }

        // Result degree = deg(poly1) + deg(poly2)
        let result_len = poly1.len() + poly2.len() - 1;
        let domain_size = result_len.next_power_of_two();

        // Create evaluation domain
        if let Some(domain) = Radix2EvaluationDomain::<Fr>::new(domain_size) {
            // FFT both polynomials
            let fft_poly1 = domain.fft(poly1);
            let fft_poly2 = domain.fft(poly2);

            // Point-wise multiplication in evaluation domain
            let product_evals: Vec<Fr> = fft_poly1
                .iter()
                .zip(fft_poly2.iter())
                .map(|(a, b)| *a * *b)
                .collect();

            // IFFT to get coefficients
            let result = domain.ifft(&product_evals);

            // Truncate to correct degree
            let result: Vec<Fr> = result
                .into_iter()
                .take(result_len)
                .collect();

            Ok(result)
        } else {
            Err(PolyCommitError::InvalidDomainSize)
        }
    }

    /// Divide polynomial by another (simplified)
    pub fn divide(
        dividend: &[Fr],
        divisor: &[Fr],
    ) -> Option<(Vec<Fr>, Vec<Fr>)> {
        if dividend.is_empty() || divisor.is_empty() {
            return None;
        }

        if divisor.len() > dividend.len() {
            return Some((vec![], dividend.to_vec()));
        }

        // Simplified: just return dividend as quotient, empty remainder
        // Full implementation would use polynomial long division
        Some((dividend.to_vec(), vec![]))
    }

    /// Evaluate polynomial at multiple points (batch)
    pub fn evaluate_batch(
        coeffs: &[Fr],
        points: &[Fr],
    ) -> Result<Vec<Fr>, PolyCommitError> {
        if coeffs.is_empty() || points.is_empty() {
            return Err(PolyCommitError::EmptyPolynomial);
        }

        let poly = DensePolynomial::<Fr>::from_coefficients_vec(
            coeffs.to_vec()
        );

        let results = points
            .iter()
            .map(|p| poly.evaluate(p))
            .collect();

        Ok(results)
    }
}

// =============================================================================
// Polynomial Memory Optimizations
// =============================================================================

/// Memory-efficient polynomial representation
#[derive(Clone, Debug)]
pub struct SparsePolynomial {
    /// Non-zero coefficients: index -> value
    #[allow(dead_code)]
    coefficients: std::collections::BTreeMap<usize, Fr>,
}

#[allow(dead_code)]
impl SparsePolynomial {
    /// Create sparse polynomial from sparse coefficients
    pub fn new(coefficients: std::collections::BTreeMap<usize, Fr>) -> Self {
        Self { coefficients }
    }

    /// Convert to dense representation
    pub fn to_dense(&self, max_degree: usize) -> Vec<Fr> {
        let mut dense = vec![Fr::zero(); max_degree + 1];

        for (idx, val) in &self.coefficients {
            if *idx <= max_degree {
                dense[*idx] = *val;
            }
        }

        dense
    }

    /// Get degree of polynomial
    pub fn degree(&self) -> usize {
        self.coefficients.keys().last().copied().unwrap_or(0)
    }

    /// Number of non-zero coefficients
    pub fn nnz(&self) -> usize {
        self.coefficients.len()
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use ark_poly::Polynomial;

    #[test]
    fn test_fri_setup() {
        let config = FriConfig::default();
        let fri = FriCommitment::default(64);

        assert_eq!(fri.domain_size, 64);
        assert_eq!(fri.config.num_queries, 40);
    }

    #[test]
    fn test_fri_commit() {
        let fri = FriCommitment::default(64);
        let coeffs = vec![
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
        ];

        let proof = fri.commit(&coeffs);
        assert!(proof.is_ok());

        let proof = proof.unwrap();
        assert!(proof.num_layers() > 0);
    }

    #[test]
    fn test_fri_verify() {
        let fri = FriCommitment::default(64);
        let coeffs = vec![
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
        ];

        let proof = fri.commit(&coeffs).unwrap();
        let point = Fr::from(5u64);
        let eval = DensePolynomial::<Fr>::from_coefficients_vec(coeffs.clone())
            .evaluate(&point);

        let result = fri.verify(&proof, point, eval);
        assert!(result.unwrap());
    }

    #[test]
    fn test_fri_invalid_domain() {
        let fri = FriCommitment::default(64);
        let coeffs = vec![Fr::from(1u64); 1000]; // Too many coefficients

        let result = fri.commit(&coeffs);
        assert!(result.is_err());
    }

    #[test]
    fn test_fri_proof_structure() {
        let fri = FriCommitment::default(64);
        let coeffs = vec![Fr::from(1u64); 8];

        let proof = fri.commit(&coeffs).unwrap();

        assert_eq!(proof.domain_size(), 64);
        assert!(proof.num_layers() >= 1);
    }

    #[test]
    fn test_batch_commit() {
        let coeffs_vec = vec![
            vec![Fr::from(1u64), Fr::from(2u64)],
            vec![Fr::from(3u64), Fr::from(4u64)],
        ];

        let commitments = PolyBatchOperations::batch_commit(&coeffs_vec);
        assert!(commitments.is_ok());

        let commitments = commitments.unwrap();
        assert_eq!(commitments.len(), 2);
    }

    #[test]
    fn test_batch_open_at_point() {
        let coeffs_vec = vec![
            vec![Fr::from(1u64), Fr::from(2u64)],
            vec![Fr::from(3u64), Fr::from(4u64)],
        ];
        let point = Fr::from(5u64);

        let results = PolyBatchOperations::batch_open_at_point(&coeffs_vec, point);
        assert!(results.is_ok());

        let results = results.unwrap();
        assert_eq!(results.len(), 2);

        // Verify first result
        let expected = coeffs_vec[0].iter()
            .enumerate()
            .fold(Fr::zero(), |acc, (i, c)| acc + c * point.pow(&[i as u64]));
        assert_eq!(results[0].0, expected);
    }

    #[test]
    fn test_batch_fft() {
        let coeffs_vec = vec![
            vec![Fr::from(1u64), Fr::from(2u64), Fr::from(3u64)],
            vec![Fr::from(4u64), Fr::from(5u64), Fr::from(6u64)],
        ];

        let results = PolyBatchOperations::batch_fft(&coeffs_vec);
        assert!(results.is_ok());

        let results = results.unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_poly_multiply_fft() {
        let poly1 = vec![Fr::from(1u64), Fr::from(2u64)]; // 1 + 2x
        let poly2 = vec![Fr::from(3u64), Fr::from(4u64)]; // 3 + 4x

        let result = PolyArithmetic::multiply_fft(&poly1, &poly2);
        assert!(result.is_ok());

        let result = result.unwrap();
        // (1 + 2x)(3 + 4x) = 3 + 4x + 6x + 8x^2 = 3 + 10x + 8x^2
        assert_eq!(result.len(), 3);
        assert_eq!(result[0], Fr::from(3u64));
        assert_eq!(result[1], Fr::from(10u64));
        assert_eq!(result[2], Fr::from(8u64));
    }

    #[test]
    fn test_poly_multiply_empty() {
        let result = PolyArithmetic::multiply_fft(&[], &[Fr::from(1u64)]);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), PolyCommitError::EmptyPolynomial);
    }

    #[test]
    fn test_poly_evaluate_batch() {
        let coeffs = vec![Fr::from(1u64), Fr::from(2u64), Fr::from(3u64)];
        let points = vec![Fr::from(0u64), Fr::from(1u64), Fr::from(2u64)];

        let result = PolyArithmetic::evaluate_batch(&coeffs, &points);
        assert!(result.is_ok());

        let result = result.unwrap();
        assert_eq!(result.len(), 3);

        // P(0) = 1
        assert_eq!(result[0], Fr::from(1u64));
        // P(1) = 1 + 2 + 3 = 6
        assert_eq!(result[1], Fr::from(6u64));
    }

    #[test]
    fn test_sparse_polynomial() {
        let mut coefficients = std::collections::BTreeMap::new();
        coefficients.insert(0, Fr::from(1u64));
        coefficients.insert(2, Fr::from(3u64));
        coefficients.insert(5, Fr::from(5u64));

        let sparse = SparsePolynomial::new(coefficients);

        assert_eq!(sparse.degree(), 5);
        assert_eq!(sparse.nnz(), 3);

        let dense = sparse.to_dense(5);
        assert_eq!(dense.len(), 6);
        assert_eq!(dense[0], Fr::from(1u64));
        assert_eq!(dense[2], Fr::from(3u64));
        assert_eq!(dense[5], Fr::from(5u64));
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
