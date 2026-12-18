//! ark-ff - Arithmetic over finite fields
//!
//! Operaciones aritméticas sobre campos finitos BLS12-381 (Fr)
//! Base para todas las operaciones ZK

use super::arkworks::Fr;

/// Operations on BLS12-381 field elements
#[derive(Clone, Debug)]
pub struct FieldOperations;

impl FieldOperations {
    /// Create field element from u64 value
    #[inline]
    pub fn from_u64(value: u64) -> Fr {
        Fr::from(value)
    }

    /// Create field element from bytes (big-endian)
    #[inline]
    pub fn from_bytes_be(bytes: &[u8; 32]) -> Option<Fr> {
        Fr::from_be_bytes_mod_order(bytes)
    }

    /// Create random field element for testing
    #[inline]
    pub fn random() -> Fr {
        Fr::random(*super::test_rng())
    }

    /// Field addition: a + b
    #[inline]
    pub fn add(a: &Fr, b: &Fr) -> Fr {
        a + b
    }

    /// Field subtraction: a - b
    #[inline]
    pub fn sub(a: &Fr, b: &Fr) -> Fr {
        a - b
    }

    /// Field multiplication: a * b
    #[inline]
    pub fn mul(a: &Fr, b: &Fr) -> Fr {
        a * b
    }

    /// Field division: a / b
    #[inline]
    pub fn div(a: &Fr, b: &Fr) -> Option<Fr> {
        b.invert().map(|inv| a * inv)
    }

    /// Field inverse: 1 / a
    #[inline]
    pub fn invert(a: &Fr) -> Option<Fr> {
        a.invert()
    }

    /// Field squaring: a^2 (optimized)
    #[inline]
    pub fn square(a: &Fr) -> Fr {
        a.square()
    }

    /// Field negation: -a
    #[inline]
    pub fn neg(a: &Fr) -> Fr {
        -a
    }

    /// Field exponentiation: a^exp
    #[inline]
    pub fn exp(a: &Fr, exp: &Fr) -> Fr {
        a.pow([exp.to_u64().unwrap_or(0) as u32])
    }

    /// Get as u64 (only valid for values < 2^64)
    #[inline]
    pub fn to_u64(value: &Fr) -> u64 {
        value.to_u64().unwrap_or(0)
    }

    /// Check if zero
    #[inline]
    pub fn is_zero(value: &Fr) -> bool {
        value.is_zero()
    }

    /// Convert to bytes big-endian
    #[inline]
    pub fn to_bytes_be(value: &Fr) -> [u8; 32] {
        value.to_bytes()
    }

    /// Constant-time equality check
    #[inline]
    pub fn constant_time_eq(a: &Fr, b: &Fr) -> bool {
        a.ct_eq(b).into()
    }

    /// Hash value (for commitments)
    #[inline]
    pub fn hash(value: &Fr) -> [u8; 32] {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(value.to_bytes());
        hasher.finalize().into()
    }
}

/// Operations for pairs of field elements (optimized batch)
#[derive(Clone, Debug)]
pub struct FieldBatchOperations;

impl FieldBatchOperations {
    /// Batch add multiple pairs: (a1+a2, a3+a4, ...)
    #[inline]
    pub fn batch_add<'a>(pairs: &[(Fr, Fr)]) -> Vec<Fr> {
        pairs.iter().map(|(a, b)| a + b).collect()
    }

    /// Batch multiply multiple pairs: (a1*a2, a3*a4, ...)
    #[inline]
    pub fn batch_mul<'a>(pairs: &[(Fr, Fr)]) -> Vec<Fr> {
        pairs.iter().map(|(a, b)| a * b).collect()
    }

    /// Batch invert multiple values: (1/a1, 1/a2, ...)
    /// Uses Montgomery's trick for O(n) inversion
    #[inline]
    pub fn batch_invert(values: &[Fr]) -> Vec<Fr> {
        if values.is_empty() {
            return Vec::new();
        }

        // Compute cumulative products
        let n = values.len();
        let mut products = Vec::with_capacity(n);
        let mut current = Fr::one();
        
        for val in values {
            if !val.is_zero() {
                current = current * val;
            }
            products.push(current);
        }

        // Invert last element
        let total_inv = products[n - 1].invert().unwrap();
        
        // Compute individual inverses
        let mut result = Vec::with_capacity(n);
        let mut acc = total_inv;
        
        for i in (0..n).rev() {
            if i == 0 {
                if values[0].is_zero() {
                    result.push(Fr::zero());
                } else {
                    result.push(total_inv);
                }
            } else if values[i].is_zero() {
                result.push(Fr::zero());
            } else {
                result.push(acc * products[i - 1]);
                acc = acc * values[i];
            }
        }
        
        result.reverse();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ark_ff::PrimeField;

    #[test]
    fn test_from_u64() {
        let a = FieldOperations::from_u64(42);
        assert_eq!(a.to_u64(), Some(42));
        
        let b = FieldOperations::from_u64(0);
        assert!(FieldOperations::is_zero(&b));
        
        let c = FieldOperations::from_u64(1);
        assert!(c.is_one());
    }

    #[test]
    fn test_addition() {
        let a = FieldOperations::from_u64(10);
        let b = FieldOperations::from_u64(20);
        let c = FieldOperations::add(&a, &b);
        assert_eq!(c.to_u64(), Some(30));
    }

    #[test]
    fn test_subtraction() {
        let a = FieldOperations::from_u64(20);
        let b = FieldOperations::from_u64(10);
        let c = FieldOperations::sub(&a, &b);
        assert_eq!(c.to_u64(), Some(10));
    }

    #[test]
    fn test_multiplication() {
        let a = FieldOperations::from_u64(5);
        let b = FieldOperations::from_u64(7);
        let c = FieldOperations::mul(&a, &b);
        assert_eq!(c.to_u64(), Some(35));
    }

    #[test]
    fn test_division() {
        let a = FieldOperations::from_u64(20);
        let b = FieldOperations::from_u64(4);
        let c = FieldOperations::div(&a, &b).unwrap();
        assert_eq!(c.to_u64(), Some(5));
    }

    #[test]
    fn test_inversion() {
        let a = FieldOperations::from_u64(3);
        let inv = FieldOperations::invert(&a).unwrap();
        let result = FieldOperations::mul(&a, &inv);
        assert_eq!(result.to_u64(), Some(1));
    }

    #[test]
    fn test_square() {
        let a = FieldOperations::from_u64(5);
        let sq = FieldOperations::square(&a);
        assert_eq!(sq.to_u64(), Some(25));
    }

    #[test]
    fn test_negation() {
        let a = FieldOperations::from_u64(10);
        let neg = FieldOperations::neg(&a);
        let result = FieldOperations::add(&a, &neg);
        assert!(FieldOperations::is_zero(&result));
    }

    #[test]
    fn test_constant_time_eq() {
        let a = FieldOperations::from_u64(42);
        let b = FieldOperations::from_u64(42);
        let c = FieldOperations::from_u64(43);
        
        assert!(FieldOperations::constant_time_eq(&a, &b));
        assert!(!FieldOperations::constant_time_eq(&a, &c));
    }

    #[test]
    fn test_random() {
        let r = FieldOperations::random();
        // Just verify it's a valid field element
        assert!(r.to_u64().is_some());
    }

    #[test]
    fn test_batch_operations() {
        let pairs = vec![
            (FieldOperations::from_u64(1), FieldOperations::from_u64(2)),
            (FieldOperations::from_u64(3), FieldOperations::from_u64(4)),
            (FieldOperations::from_u64(5), FieldOperations::from_u64(6)),
        ];

        let added = FieldBatchOperations::batch_add(&pairs);
        assert_eq!(added.len(), 3);
        assert_eq!(FieldOperations::to_u64(&added[0]), Some(3));
        assert_eq!(FieldOperations::to_u64(&added[1]), Some(7));
        assert_eq!(FieldOperations::to_u64(&added[2]), Some(11));

        let multiplied = FieldBatchOperations::batch_mul(&pairs);
        assert_eq!(multiplied.len(), 3);
        assert_eq!(FieldOperations::to_u64(&multiplied[0]), Some(2));
        assert_eq!(FieldOperations::to_u64(&multiplied[1]), Some(12));
        assert_eq!(FieldOperations::to_u64(&multiplied[2]), Some(30));
    }

    #[test]
    fn test_batch_invert() {
        let values = vec![
            FieldOperations::from_u64(2),
            FieldOperations::from_u64(3),
            FieldOperations::from_u64(5),
        ];

        let inverts = FieldBatchOperations::batch_invert(&values);
        assert_eq!(inverts.len(), 3);

        // Verify: value * invert should equal 1
        let result = FieldOperations::mul(&values[0], &inverts[0]);
        assert_eq!(result.to_u64(), Some(1));
    }

    #[test]
    fn test_zero_handling() {
        let zero = FieldOperations::from_u64(0);
        let one = FieldOperations::from_u64(1);

        assert!(FieldOperations::is_zero(&zero));
        assert!(!FieldOperations::is_zero(&one));

        let inv = FieldOperations::invert(&zero);
        assert!(inv.is_none());

        let add = FieldOperations::add(&zero, &one);
        assert_eq!(FieldOperations::to_u64(&add), Some(1));
    }
}
