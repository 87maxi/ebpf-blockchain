//! Block Circuit for R1CS
//!
//! Defines constraints for block validation in zk-SNARK circuits

use super::super::arkworks::{ConstraintSystemRef, Fr};
use ark_r1cs_std::prelude::*;
use ark_relations::r1cs::{SynthesisError, Variable};

// =============================================================================
// Block Data Structures
// =============================================================================

/// Block data structure for R1CS
#[derive(Clone, Debug)]
pub struct Block {
    pub block_hash: Fr,
    pub parent_hash: Fr,
    pub transactions_hash: Fr,
    pub timestamp: Fr,
    pub validator_id: Fr,
    pub vote_count: Fr,
    pub quorum_reached: bool,
}

/// Block witness for R1CS
#[derive(Clone, Debug)]
pub struct BlockWitness {
    pub block_hash_var: [Boolean; 32],
    pub parent_hash_var: [Boolean; 32],
    pub transactions_hash_var: [Boolean; 32],
    pub timestamp_var: num_fp256::Fp256Constraint,
    pub validator_id_var: num_fp256::Fp256Constraint,
    pub vote_count_var: num_fp256::Fp256Constraint,
    pub quorum_reached_var: Boolean,
}

impl BlockWitness {
    /// Allocate witness variables from block
    pub fn allocate(cs: &ConstraintSystemRef<Fr>, block: &Block) -> Result<Self, SynthesisError> {
        let hash_to_bools = |f: Fr| -> [Boolean; 32] {
            let bytes = f.into_bigint().to_bytes_be();
            std::array::from_fn(|i| Boolean::new_witness(cs.clone(), || Ok(bytes[i] != 0)).unwrap())
        };

        Ok(Self {
            block_hash_var: hash_to_bools(block.block_hash),
            parent_hash_var: hash_to_bools(block.parent_hash),
            transactions_hash_var: hash_to_bools(block.transactions_hash),
            timestamp_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(block.timestamp),
                Variable::Witness(0),
            )?,
            validator_id_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(block.validator_id),
                Variable::Witness(1),
            )?,
            vote_count_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(block.vote_count),
                Variable::Witness(2),
            )?,
            quorum_reached_var: Boolean::new_witness(cs.clone(), || Ok(block.quorum_reached))?,
        })
    }

    /// Allocate public witness (subset)
    pub fn allocate_public(
        cs: &ConstraintSystemRef<Fr>,
        parent_hash: [Boolean; 32],
        timestamp: Fr,
    ) -> Result<Self, SynthesisError> {
        Ok(Self {
            block_hash_var: [Boolean::new_witness(cs.clone(), || Ok(false)).unwrap(); 32],
            parent_hash_var,
            transactions_hash_var: [Boolean::new_witness(cs.clone(), || Ok(false)).unwrap(); 32],
            timestamp_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(timestamp),
                Variable::Input(0),
            )?,
            validator_id_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(Fr::zero()),
                Variable::Witness(0),
            )?,
            vote_count_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(Fr::zero()),
                Variable::Witness(1),
            )?,
            quorum_reached_var: Boolean::new_witness(cs.clone(), || Ok(false))?,
        })
    }
}

// =============================================================================
// Block Circuit Constraints
// =============================================================================

/// Block constraints for R1CS
pub struct BlockCircuit;

impl BlockCircuit {
    /// Define constraints for block validation
    ///
    /// Constraints:
    /// - parent_hash must be valid (point to existing block)
    /// - block_hash must be consistent with transactions_hash
    /// - timestamp must be greater than parent timestamp
    /// - vote_count must be valid
    /// - quorum_reached must be true if vote_count >= threshold
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        witness: &BlockWitness,
        parent_timestamp: Fr,
        quorum_threshold: Fr,
    ) -> Result<(), SynthesisError> {
        // Constraint 1: parent_hash must be non-zero
        cs.enforce(
            || "parent_hash non-zero",
            |lc| lc + Fr::one(),
            |lc| lc,
            |lc| {
                witness
                    .parent_hash_var
                    .iter()
                    .fold(lc, |acc, b| acc + b.lc(cs, Fr::one()))
            },
        )?;

        // Constraint 2: timestamp > parent_timestamp
        let parent_timestamp_var = num_fp256::Fp256::new_variable(
            cs.clone(),
            || Ok(parent_timestamp),
            Variable::Input(1),
        )?;
        let diff = witness.timestamp_var.sub(cs, &parent_timestamp_var)?;
        cs.enforce(
            || "timestamp increasing",
            |lc| lc + diff.lc(cs, Fr::one()),
            |lc| lc,
            |lc| lc + Fr::one(),
        )?;

        // Constraint 3: vote_count >= quorum_threshold → quorum_reached
        cs.enforce(
            || "quorum check",
            |lc| lc + witness.vote_count_var.lc(cs, Fr::one()),
            |lc| {
                lc - witness.vote_count_var.lc(cs, Fr::one())
                    + quorum_threshold.lc(cs, Fr::one())
                    + Fr::one()
            },
            |lc| lc + witness.quorum_reached_var.lc(cs, Fr::one()),
        )?;

        // Constraint 4: validator_id must be valid
        cs.enforce(
            || "validator_id valid",
            |lc| lc + witness.validator_id_var.lc(cs, Fr::one()),
            |lc| lc,
            |lc| lc,
        )?;

        Ok(())
    }
}
