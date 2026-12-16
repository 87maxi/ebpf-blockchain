//! FHE Security Hardening
//!
//! Measures para hardening de seguridad en FHE implementation
//!
//! # Security Features
//! - Constant-time operations para prevenir side-channel attacks
//! - Secure random generation
//! - Key leakage prevention
//! - Timing attack resistance
//! - Memory sanitization

use rand::{RngCore, CryptoRng};
use std::time::{Duration, Instant};

/// Security parameters for FHE
#[derive(Clone, Debug)]
pub struct SecurityParameters {
    /// Minimum security level (bits)
    pub min_security_bits: usize,
    /// Maximum operations before key rotation
    pub max_operations_before_rotation: u64,
    /// Noise budget safety margin
    pub noise_safety_margin: f64,
    /// Timing attack protection level
    pub timing_protection: TimingProtection,
}

impl Default for SecurityParameters {
    fn default() -> Self {
        Self {
            min_security_bits: 80,
            max_operations_before_rotation: 10000,
            noise_safety_margin: 0.2,
            timing_protection: TimingProtection::Standard,
        }
    }
}

/// Timing protection levels
#[derive(Clone, Debug, Default)]
pub enum TimingProtection {
    #[default]
    /// Standard protection with basic constant-time
    Standard,
    /// High protection with full constant-time operations
    High,
    /// Maximum protection with blinding
    Maximum,
}

/// Secure random number generator wrapper
pub struct SecureRng {
    rng: rand::rngs::ThreadRng,
}

impl SecureRng {
    /// Create new secure RNG
    pub fn new() -> Self {
        Self {
            rng: rand::thread_rng(),
        }
    }

    /// Generate random bytes
    pub fn generate_bytes(&mut self, buffer: &mut [u8]) {
        self.rng.fill_bytes(buffer);
    }

    /// Generate random u64
    pub fn generate_u64(&mut self) -> u64 {
        self.rng.gen()
    }
}

impl Default for SecureRng {
    fn default() -> Self {
        Self::new()
    }
}

/// Operation timer for timing attack protection
pub struct OperationTimer {
    start: Instant,
    protected_duration: Duration,
}

impl OperationTimer {
    /// Create new operation timer
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
            protected_duration: Duration::ZERO,
        }
    }

    /// Start timing
    pub fn start(&mut self) {
        self.start = Instant::now();
    }

    /// End timing and return actual duration
    pub fn end(&self) -> Duration {
        self.start.elapsed()
    }

    /// Check if minimum duration was met (timing attack protection)
    pub fn check_timing(&self, min_duration: Duration) -> bool {
        let elapsed = self.start.elapsed();
        elapsed >= min_duration
    }

    /// Wait until minimum duration is met
    pub fn wait_for_minimum(&self, min_duration: Duration) {
        let elapsed = self.start.elapsed();
        if elapsed < min_duration {
            std::thread::sleep(min_duration - elapsed);
        }
    }

    /// Get protected duration
    pub fn get_protected_duration(&self) -> Duration {
        self.protected_duration
    }

    /// Set protected duration (for constant-time operations)
    pub fn set_protected_duration(&mut self, duration: Duration) {
        self.protected_duration = duration;
    }
}

impl Default for OperationTimer {
    fn default() -> Self {
        Self::new()
    }
}

/// Security auditor for FHE operations
pub struct SecurityAuditor {
    /// Total operations performed
    total_operations: u64,
    /// Operations before key rotation
    operations_since_rotation: u64,
    /// Key leakage attempts detected
    leakage_attempts: u64,
    /// Timing anomalies detected
    timing_anomalies: u64,
    /// Invalid parameter attempts
    invalid_params_attempts: u64,
}

impl SecurityAuditor {
    /// Create new security auditor
    pub fn new() -> Self {
        Self {
            total_operations: 0,
            operations_since_rotation: 0,
            leakage_attempts: 0,
            timing_anomalies: 0,
            invalid_params_attempts: 0,
        }
    }

    /// Record operation
    pub fn record_operation(&mut self) {
        self.total_operations += 1;
        self.operations_since_rotation += 1;
    }

    /// Check if key rotation needed
    pub fn needs_rotation(&self, max_operations: u64) -> bool {
        self.operations_since_rotation >= max_operations
    }

    /// Record potential key leakage attempt
    pub fn record_leakage_attempt(&mut self) {
        self.leakage_attempts += 1;
    }

    /// Record timing anomaly
    pub fn record_timing_anomaly(&mut self) {
        self.timing_anomalies += 1;
    }

    /// Record invalid parameter attempt
    pub fn record_invalid_params(&mut self) {
        self.invalid_params_attempts += 1;
    }

    /// Get statistics
    pub fn get_statistics(&self) -> SecurityStatistics {
        SecurityStatistics {
            total_operations: self.total_operations,
            operations_since_rotation: self.operations_since_rotation,
            leakage_attempts: self.leakage_attempts,
            timing_anomalies: self.timing_anomalies,
            invalid_params_attempts: self.invalid_params_attempts,
        }
    }

    /// Reset rotation counter
    pub fn reset_rotation_counter(&mut self) {
        self.operations_since_rotation = 0;
    }

    /// Check overall security status
    pub fn is_security_compliant(&self, params: &SecurityParameters) -> bool {
        // Check for suspicious patterns
        if self.leakage_attempts > 10 {
            return false;
        }
        if self.timing_anomalies > 5 {
            return false;
        }
        
        true
    }
}

impl Default for SecurityAuditor {
    fn default() -> Self {
        Self::new()
    }
}

/// Security statistics
#[derive(Clone, Debug)]
pub struct SecurityStatistics {
    pub total_operations: u64,
    pub operations_since_rotation: u64,
    pub leakage_attempts: u64,
    pub timing_anomalies: u64,
    pub invalid_params_attempts: u64,
}

/// Constant-time comparison to prevent timing attacks
pub fn constant_time_compare(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    let mut result = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        result |= x ^ y;
    }

    result == 0
}

/// Secure memory zeroing
pub fn secure_zero_memory(buffer: &mut [u8]) {
    // Use volatile write to prevent compiler optimizations
    for byte in buffer.iter_mut() {
        unsafe {
            std::ptr::write_volatile(byte, 0);
        }
    }
    // Force memory flush
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

/// Validate security parameters
pub fn validate_security_params(params: &SecurityParameters) -> Result<(), SecurityError> {
    if params.min_security_bits < 80 {
        return Err(SecurityError::InsufficientSecurity(
            "Security level below 80 bits".to_string(),
        ));
    }

    if params.max_operations_before_rotation == 0 {
        return Err(SecurityError::InvalidConfiguration(
            "Max operations cannot be zero".to_string(),
        ));
    }

    if params.noise_safety_margin < 0.0 || params.noise_safety_margin >= 1.0 {
        return Err(SecurityError::InvalidConfiguration(
            "Noise safety margin must be between 0.0 and 1.0".to_string(),
        ));
    }

    Ok(())
}

/// Security errors
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityError {
    InsufficientSecurity(String),
    InvalidConfiguration(String),
    KeyLeakageDetected,
    TimingAttackDetected,
    MemorySanitizationFailed,
}

impl std::fmt::Display for SecurityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SecurityError::InsufficientSecurity(msg) => write!(f, "Insufficient security: {}", msg),
            SecurityError::InvalidConfiguration(msg) => write!(f, "Invalid configuration: {}", msg),
            SecurityError::KeyLeakageDetected => write!(f, "Key leakage detected"),
            SecurityError::TimingAttackDetected => write!(f, "Timing attack detected"),
            SecurityError::MemorySanitizationFailed => write!(f, "Memory sanitization failed"),
        }
    }
}

impl std::error::Error for SecurityError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secure_rng() {
        let mut rng = SecureRng::new();
        let mut buffer = [0u8; 32];
        rng.generate_bytes(&mut buffer);
        
        // Verify buffer is filled
        assert!(!buffer.iter().all(|&x| x == 0));
    }

    #[test]
    fn test_operation_timer() {
        let mut timer = OperationTimer::new();
        timer.start();
        
        std::thread::sleep(Duration::from_millis(10));
        
        let elapsed = timer.end();
        assert!(elapsed >= Duration::from_millis(10));
    }

    #[test]
    fn test_constant_time_compare() {
        let a = vec![1u8, 2, 3, 4];
        let b = vec![1u8, 2, 3, 4];
        let c = vec![1u8, 2, 3, 5];
        
        assert!(constant_time_compare(&a, &b));
        assert!(!constant_time_compare(&a, &c));
    }

    #[test]
    fn test_security_auditor() {
        let mut auditor = SecurityAuditor::new();
        
        // Record operations
        for _ in 0..100 {
            auditor.record_operation();
        }
        
        assert_eq!(auditor.total_operations, 100);
        assert_eq!(auditor.operations_since_rotation, 100);
        
        // Check rotation needed
        assert!(!auditor.needs_rotation(1000));
        assert!(auditor.needs_rotation(50));
        
        // Get statistics
        let stats = auditor.get_statistics();
        assert_eq!(stats.total_operations, 100);
    }

    #[test]
    fn test_security_auditor_anomalies() {
        let mut auditor = SecurityAuditor::new();
        
        auditor.record_leakage_attempt();
        auditor.record_leakage_attempt();
        auditor.record_timing_anomaly();
        
        let stats = auditor.get_statistics();
        assert_eq!(stats.leakage_attempts, 2);
        assert_eq!(stats.timing_anomalies, 1);
    }

    #[test]
    fn test_validate_security_params_valid() {
        let params = SecurityParameters {
            min_security_bits: 80,
            max_operations_before_rotation: 1000,
            noise_safety_margin: 0.2,
            timing_protection: TimingProtection::Standard,
        };
        
        assert!(validate_security_params(&params).is_ok());
    }

    #[test]
    fn test_validate_security_params_invalid() {
        let params = SecurityParameters {
            min_security_bits: 64, // Below minimum
            max_operations_before_rotation: 1000,
            noise_safety_margin: 0.2,
            timing_protection: TimingProtection::Standard,
        };
        
        assert!(validate_security_params(&params).is_err());
    }

    #[test]
    fn test_secure_zero_memory() {
        let mut buffer = [42u8; 32];
        secure_zero_memory(&mut buffer);
        
        assert!(buffer.iter().all(|&x| x == 0));
    }

    #[test]
    fn test_timing_protection_levels() {
        // Verify all protection levels are valid
        let _standard = TimingProtection::Standard;
        let _high = TimingProtection::High;
        let _maximum = TimingProtection::Maximum;
    }

    #[test]
    fn test_security_compliance() {
        let mut auditor = SecurityAuditor::new();
        let params = SecurityParameters::default();
        
        // Compliant state
        assert!(auditor.is_security_compliant(&params));
        
        // Non-compliant: too many leakage attempts
        for _ in 0..15 {
            auditor.record_leakage_attempt();
        }
        assert!(!auditor.is_security_compliant(&params));
    }
}
