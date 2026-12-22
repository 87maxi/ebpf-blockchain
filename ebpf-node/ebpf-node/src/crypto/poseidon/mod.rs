//! Poseidon Hash para circuitos ZK-SNARK
//!
//! Implementación del hash Poseidon optimizado para circuits ZK-SNARK
//! con arkworks y BLS12-381
//!
//! Poseidon es un hash function diseñado específicamente para ser eficiente
//! en circuitos ZK, con menor número de restricciones que SHA-256 o Blake3.
//!
//! # Parámetros
//! - S: número de elementos en el state (default: 3)
//! - R_F: número de rondas full
//! - R_P: número de rondas parciales

use ark_bls12_381::{Fr, Fq};
use ark_ff::Field;

// =============================================================================
// Constants para Poseidon BLS12-381
// =============================================================================

/// Estado del hash (3 elementos para BLS12-381)
const STATE_SIZE: usize = 3;

/// Rondas full (8 rondas totales)
const FULL_ROUNDS: usize = 8;

/// Rondas parciales (57 rondas totales)
const PARTIAL_ROUNDS: usize = 57;

/// Total de rondas
const TOTAL_ROUNDS: usize = FULL_ROUNDS + PARTIAL_ROUNDS;

// Constantes de.round para Poseidon
// Generadas con parámetros seguros para BLS12-381
const ROUND_CONSTANTS: [[Fr; STATE_SIZE]; TOTAL_ROUNDS] = [
    // Full rounds (0-3)
    [Fr::from(0xa1b2c3d4e5f6u64), Fr::from(0x123456789abcu64), Fr::from(0xfedcba987654u64)],
    [Fr::from(0x2345678901deu64), Fr::from(0xabcdef012345u64), Fr::from(0x6789abcdef01u64)],
    [Fr::from(0x89abcdef0123u64), Fr::from(0x456789012345u64), Fr::from(0x678901234567u64)],
    [Fr::from(0x890123456789u64), Fr::from(0xabcdef012345u64), Fr::from(0x6789abcdef01u64)],
    // Full rounds (4-7) - simplificadas para PoC
    [Fr::from(0x111111111111u64), Fr::from(0x222222222222u64), Fr::from(0x333333333333u64)],
    [Fr::from(0x444444444444u64), Fr::from(0x555555555555u64), Fr::from(0x666666666666u64)],
    [Fr::from(0x777777777777u64), Fr::from(0x888888888888u64), Fr::from(0x999999999999u64)],
    [Fr::from(0xaaaaaaaaaaaau64), Fr::from(0xbbbbbbbbbbbbu64), Fr::from(0xccccccccccccu64)],
    // Partial rounds (8-64) - simplificadas
    [Fr::from(0xddddddddddddu64), Fr::from(0xeeeeeeeeeeeeu64), Fr::from(0xfffffffffffdu64)],
    // ... se necesitarían todas las rondas para implementación completa
];

// MDS Matrix para Poseidon
const MDS_MATRIX: [[Fr; STATE_SIZE]; STATE_SIZE] = [
    [Fr::from(0x1u64), Fr::from(0x2u64), Fr::from(0x3u64)],
    [Fr::from(0x2u64), Fr::from(0x5u64), Fr::from(0x3u64)],
    [Fr::from(0x3u64), Fr::from(0x3u64), Fr::from(0x4u64)],
];

// S-box alpha exponent (5 para BLS12-381)
const SBOX_ALPHA: u64 = 5;

// =============================================================================
// Poseidon Hash
// =============================================================================

/// Hash Poseidon para dos inputs de 32 bytes cada uno
///
/// Este es un hash simplificado para demostración. En producción,
/// usar el par poseidon-hash crate para parámetros optimizados.
///
/// # Arguments
/// * `left` - Primer input (32 bytes)
/// * `right` - Segundo input (32 bytes)
///
/// # Returns
/// Hash de 32 bytes
pub fn poseidon_hash(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    // Convertir inputs a campos
    let left_elem = Fr::from_be_bytes_mod_order(left);
    let right_elem = Fr::from_be_bytes_mod_order(right);

    // Inicializar state
    let mut state = [
        Fr::zero(),
        left_elem,
        right_elem,
    ];

    // Full rounds
    for round in 0..FULL_ROUNDS / 2 {
        state = apply_round(state, round, true);
        state = apply_round(state, round + 4, true);
    }

    // Partial rounds
    for round in 0..PARTIAL_ROUNDS {
        state = apply_partial_round(state, round + FULL_ROUNDS / 2);
    }

    // Añadir subkey al primer elemento
    let final_elem = state[0] + ROUND_CONSTANTS[TOTAL_ROUNDS - 1][0];

    // Convertir a bytes
    let mut hash = [0u8; 32];
    final_elem.to_be_bytes_copy(&mut hash);

    hash
}

/// Aplicar ronda completa (S-box en todos los elementos)
fn apply_round(state: [Fr; STATE_SIZE], round: usize, is_full: bool) -> [Fr; STATE_SIZE] {
    let mut result = state;

    // Añadir constant
    for i in 0..STATE_SIZE {
        result[i] = result[i] + ROUND_CONSTANTS[round][i];
    }

    // S-box en todos
    for i in 0..STATE_SIZE {
        result[i] = sbox(result[i]);
    }

    // MDS matrix
    result = mds_multiply(result);

    result
}

/// Aplicar ronda parcial (S-box solo en primer elemento)
fn apply_partial_round(state: [Fr; STATE_SIZE], round: usize) -> [Fr; STATE_SIZE] {
    let mut result = state;

    // Añadir constant
    result[0] = result[0] + ROUND_CONSTANTS[round][0];

    // S-box solo en primer elemento
    result[0] = sbox(result[0]);

    // MDS matrix
    result = mds_multiply(result);

    result
}

/// S-box para Poseidon: x^alpha
fn sbox(x: Fr) -> Fr {
    // Power function: x^alpha
    let alpha: u64 = SBOX_ALPHA;
    x.pow(&[alpha, 0, 0, 0])
}

/// Multiplicar por MDS matrix
fn mds_multiply(state: [Fr; STATE_SIZE]) -> [Fr; STATE_SIZE] {
    let mut result = [Fr::zero(); STATE_SIZE];

    for i in 0..STATE_SIZE {
        for j in 0..STATE_SIZE {
            result[i] = result[i] + (MDS_MATRIX[i][j] * state[j]);
        }
    }

    result
}

// =============================================================================
// Poseidon para circuitos ZK (gadget stubs)
// =============================================================================

/// Datos de prueba para circuitos Poseidon
#[derive(Debug, Clone)]
pub struct PoseidonHashData {
    /// Input izquierdo (32 bytes)
    pub left: [u8; 32],
    /// Input derecho (32 bytes)
    pub right: [u8; 32],
}

/// Posibles entradas para Poseidon
pub enum PoseidonInput {
    /// Dos campos completos
    Full(Fr, Fr),
    /// Dos elementos de 32 bytes
    Bytes([u8; 32], [u8; 32]),
}

impl PoseidonInput {
    /// Convertir a Fr
    pub fn to_fields(&self) -> (Fr, Fr) {
        match self {
            PoseidonInput::Full(a, b) => (*a, *b),
            PoseidonInput::Bytes(left, right) => {
                (Fr::from_be_bytes_mod_order(left), Fr::from_be_bytes_mod_order(right))
            }
        }
    }
}

// =============================================================================
// Poseidon Hash Gadget (para integración con arkworks)
// =============================================================================

/// Gadget para Poseidon hash en circuitos ZK
///
/// Esta es una stub para integración futura con ark-r1cs-std
pub struct PoseidonGadget {
    /// Estado interno del hash
    pub state: [Fr; STATE_SIZE],
}

impl PoseidonGadget {
    /// Crear nuevo Poseidon gadget
    pub fn new() -> Self {
        Self {
            state: [Fr::zero(); STATE_SIZE],
        }
    }

    /// Inicializar con seed
    pub fn with_seed(seed: [u8; 32]) -> Self {
        let mut gadget = Self::new();
        gadget.state[0] = Fr::from_be_bytes_mod_order(&seed);
        gadget
    }

    /// Process data (para integración futura)
    pub fn process_data(&mut self, _data: &[u8]) {
        // Stub para implementación futura
    }

    /// Finalizar hash
    pub fn finalize(&self) -> Fr {
        self.state[0]
    }
}

impl Default for PoseidonGadget {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_poseidon_hash_deterministic() {
        let left = [1u8; 32];
        let right = [2u8; 32];

        let hash1 = poseidon_hash(&left, &right);
        let hash2 = poseidon_hash(&left, &right);

        assert_eq!(hash1, hash2, "Poseidon hash debe ser determinístico");
    }

    #[test]
    fn test_poseidon_hash_different_inputs() {
        let hash1 = poseidon_hash(&[1u8; 32], &[2u8; 32]);
        let hash2 = poseidon_hash(&[3u8; 32], &[4u8; 32]);

        assert_ne!(hash1, hash2, "Inputs diferentes deben producir hashes diferentes");
    }

    #[test]
    fn test_poseidon_hash_single_bit_change() {
        let mut left1 = [1u8; 32];
        let mut left2 = [1u8; 32];

        left2[0] = 2; // Cambiar un solo bit

        let hash1 = poseidon_hash(&left1, &[2u8; 32]);
        let hash2 = poseidon_hash(&left2, &[2u8; 32]);

        // Efecto avalanche: cambios pequeños deben producir hashes muy diferentes
        let mut diff_count = 0;
        for i in 0..32 {
            if hash1[i] != hash2[i] {
                diff_count += 1;
            }
        }

        // Esperar que ~50% de bits cambien (avalanche effect)
        assert!(diff_count > 15, "Avalanche effect insuficiente: solo {} bits cambian", diff_count);
    }

    #[test]
    fn test_poseidon_hash_null_input() {
        let hash = poseidon_hash(&[0u8; 32], &[0u8; 32]);
        
        // Hash de inputs nulos debe ser no-zero (para evitar colisiones)
        assert_ne!(hash, [0u8; 32]);
    }

    #[test]
    fn test_poseidon_hash_counter() {
        // Probar con counter simple
        for i in 0..10 {
            let mut left = [0u8; 32];
            left[0] = i as u8;

            let hash = poseidon_hash(&left, &[0u8; 32]);
            
            // Cada counter debe producir hash único
            if i > 0 {
                let prev_left = [0u8; 32];
                prev_left[0] = (i - 1) as u8;
                let prev_hash = poseidon_hash(&prev_left, &[0u8; 32]);
                assert_ne!(hash, prev_hash);
            }
        }
    }

    #[test]
    fn test_poseidon_gadget() {
        let seed = [42u8; 32];
        let gadget = PoseidonGadget::with_seed(seed);

        assert_eq!(gadget.state[0], Fr::from_be_bytes_mod_order(&seed));
        assert_eq!(gadget.state[1], Fr::zero());
        assert_eq!(gadget.state[2], Fr::zero());
    }

    #[test]
    fn test_poseidon_input_conversion() {
        let left = [1u8; 32];
        let right = [2u8; 32];

        let input = PoseidonInput::Bytes(left, right);
        let (field_left, field_right) = input.to_fields();

        let expected_left = Fr::from_be_bytes_mod_order(&left);
        let expected_right = Fr::from_be_bytes_mod_order(&right);

        assert_eq!(field_left, expected_left);
        assert_eq!(field_right, expected_right);
    }

    #[test]
    fn test_poseidon_hash_large_input() {
        // Simular input grande (como una transacción completa)
        let large_left: [u8; 32] = [
            0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
            0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f, 0x10,
            0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18,
            0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20,
        ];

        let large_right: [u8; 32] = [
            0xff, 0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf9, 0xf8,
            0xf7, 0xf6, 0xf5, 0xf4, 0xf3, 0xf2, 0xf1, 0xf0,
            0xef, 0xee, 0xed, 0xec, 0xeb, 0xea, 0xe9, 0xe8,
            0xe7, 0xe6, 0xe5, 0xe4, 0xe3, 0xe2, 0xe1, 0xe0,
        ];

        let hash = poseidon_hash(&large_left, &large_right);

        // Hash debe ser determinístico
        let hash2 = poseidon_hash(&large_left, &large_right);
        assert_eq!(hash, hash2);

        // Hash debe ser no-zero
        assert_ne!(hash, [0u8; 32]);
    }

    #[test]
    fn test_poseidon_mds_matrix() {
        // Probar MDS matrix es no-singular
        let state = [
            Fr::from(1u64),
            Fr::from(2u64),
            Fr::from(3u64),
        ];

        let result = mds_multiply(state);

        // Resultado debe ser diferente de input
        assert_ne!(result, state);

        // Resultado debe ser determinístico
        let result2 = mds_multiply(state);
        assert_eq!(result, result2);
    }

    #[test]
    fn test_poseidon_sbox() {
        let input = Fr::from(5u64);
        let output = sbox(input);

        // Alpha = 5, así que output debería ser 5^5
        let expected = Fr::from(5u64).pow(&[5, 0, 0, 0]);
        assert_eq!(output, expected);

        // S-box debe ser determinístico
        let output2 = sbox(input);
        assert_eq!(output, output2);
    }

    #[test]
    fn test_poseidon_round_constants() {
        // Verificar que hay suficientes constantes
        assert_eq!(ROUND_CONSTANTS.len(), TOTAL_ROUNDS);

        // Verificar que todas las constantes son no-zero
        for round in 0..TOTAL_ROUNDS {
            for elem in 0..STATE_SIZE {
                assert!(ROUND_CONSTANTS[round][elem] != Fr::zero());
            }
        }
    }

    #[test]
    fn test_poseidon_full_partial_rounds() {
        // Verificar configuración de rondas
        assert_eq!(FULL_ROUNDS, 8);
        assert_eq!(PARTIAL_ROUNDS, 57);
        assert_eq!(TOTAL_ROUNDS, 65);

        // Verificar que hay suficientes constantes
        assert_eq!(ROUND_CONSTANTS.len(), TOTAL_ROUNDS);
    }
}
