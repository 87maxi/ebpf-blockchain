// ============================================================================
// CONSTANT_TIME_COMPARE - Seguridad contra Timing Attacks
// ============================================================================
// Implementación de comparaciones de tiempo constante para evitar side-channel attacks
// ============================================================================

use subtle::{ConstantTimeEq, ct_eq};

/// Compare two byte slices in constant time
///
/// This prevents timing attacks where an attacker could determine
/// correct values by measuring how long the comparison takes.
///
/// # Arguments
/// * `a` - First byte slice
/// * `b` - Second byte slice
///
/// # Returns
/// * `true` if slices are equal (and same length)
/// * `false` otherwise
pub fn constant_time_compare(a: &[u8], b: &[u8]) -> bool {
    // Subtle library ensures constant-time comparison
    a.ct_eq(b).into()
}

/// Compare two vectors in constant time
pub fn constant_time_compare_vec(a: &Vec<u8>, b: &Vec<u8>) -> bool {
    constant_time_compare(a.as_slice(), b.as_slice())
}

/// Compare two strings in constant time (by converting to bytes)
pub fn constant_time_compare_string(a: &str, b: &str) -> bool {
    constant_time_compare(a.as_bytes(), b.as_bytes())
}

/// Validate signature in constant time
///
/// This wraps the Ed25519 signature verification to ensure
/// the entire verification process is constant-time.
pub fn verify_signature_constant_time(
    verifying_key: &[u8; 32],
    message: &[u8],
    signature: &[u8; 64],
) -> Result<(), &'static str> {
    use ed25519_dalek::VerifyingKey;
    
    // Convert bytes to VerifyingKey
    let vk = VerifyingKey::from_bytes(verifying_key)
        .map_err(|_| "Invalid verifying key")?;
    
    // Verify signature (ed25519-dalek already uses constant-time internally)
    vk.verify_strict(message, signature)
        .map_err(|_| "Invalid signature")
}

/// Validate hash in constant time
///
/// Compares two hash values without revealing which bytes differ.
pub fn validate_hash_constant_time(expected: &[u8], actual: &[u8]) -> bool {
    constant_time_compare(expected, actual)
}

/// Validate API token in constant time
///
/// Prevents timing attacks when validating API tokens.
pub fn validate_token_constant_time(provided: &str, expected: &str) -> bool {
    constant_time_compare_string(provided, expected)
}

/// Validate nonce in constant time
///
/// Prevents timing attacks when validating nonces.
pub fn validate_nonce_constant_time(provided: u64, expected: u64) -> bool {
    // For integers, we can use ct_eq from subtle
    provided.ct_eq(&expected).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constant_time_compare_equal() {
        let a = b"hello world".to_vec();
        let b = b"hello world".to_vec();
        assert!(constant_time_compare(&a, &b));
    }

    #[test]
    fn test_constant_time_compare_not_equal() {
        let a = b"hello world".to_vec();
        let b = b"hello world!".to_vec();
        assert!(!constant_time_compare(&a, &b));
    }

    #[test]
    fn test_constant_time_compare_different_lengths() {
        let a = b"hello".to_vec();
        let b = b"hello world".to_vec();
        assert!(!constant_time_compare(&a, &b));
    }

    #[test]
    fn test_constant_time_compare_empty() {
        let a: Vec<u8> = vec![];
        let b: Vec<u8> = vec![];
        assert!(constant_time_compare(&a, &b));
    }

    #[test]
    fn test_constant_time_compare_string() {
        assert!(constant_time_compare_string("test", "test"));
        assert!(!constant_time_compare_string("test", "TEST"));
        assert!(!constant_time_compare_string("test", "testing"));
    }

    #[test]
    fn test_validate_nonce_constant_time() {
        assert!(validate_nonce_constant_time(123, 123));
        assert!(!validate_nonce_constant_time(123, 456));
        assert!(!validate_nonce_constant_time(0, 1));
    }
}
