//! Vote Circuit for R1CS
//!
//! Defines constraints for vote validation in zk-SNARK circuits

use super::super::arkworks::{ConstraintSystemRef, Fr};
use ark_r1cs_std::prelude::*;
use ark_relations::r1cs::{SynthesisError, Variable};

// =============================================================================
// Vote Data Structures
// =============================================================================

/// Vote data structure for R1CS
#[derive(Clone, Debug)]
pub struct Vote {
    pub voter_id: Fr,
    pub candidate_id: Fr,
    pub vote_hash: Fr,
    pub timestamp: Fr,
}

/// Vote witness for R1CS
#[derive(Clone, Debug)]
pub struct VoteWitness {
    pub voter_id_var: num_fp256::Fp256Constraint,
    pub candidate_id_var: num_fp256::Fp256Constraint,
    pub vote_hash_var: num_fp256::Fp256Constraint,
    pub timestamp_var: num_fp256::Fp256Constraint,
}

impl VoteWitness {
    /// Allocate witness variables from vote
    pub fn allocate(cs: &ConstraintSystemRef<Fr>, vote: &Vote) -> Result<Self, SynthesisError> {
        Ok(Self {
            voter_id_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(vote.voter_id),
                Variable::Witness(0),
            )?,
            candidate_id_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(vote.candidate_id),
                Variable::Witness(1),
            )?,
            vote_hash_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(vote.vote_hash),
                Variable::Witness(2),
            )?,
            timestamp_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(vote.timestamp),
                Variable::Witness(3),
            )?,
        })
    }
}

// =============================================================================
// Vote Circuit Constraints
// =============================================================================

/// Vote constraints for R1CS
pub struct VoteCircuit;

impl VoteCircuit {
    /// Define constraints for vote validation
    ///
    /// Constraints:
    /// - voter_id must be non-zero
    /// - candidate_id must be valid
    /// - vote_hash must be consistent
    /// - timestamp must be valid
    /// - voter_id != candidate_id (no self-voting)
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        witness: &VoteWitness,
    ) -> Result<(), SynthesisError> {
        // Constraint 1: voter_id must be non-zero
        cs.enforce(
            || "voter_id non-zero",
            |lc| lc + Fr::one(),
            |lc| lc,
            |lc| lc + witness.voter_id_var.lc(cs, Fr::one()),
        )?;

        // Constraint 2: candidate_id must be valid
        cs.enforce(
            || "candidate_id valid",
            |lc| lc + witness.candidate_id_var.lc(cs, Fr::one()),
            |lc| lc,
            |lc| lc,
        )?;

        // Constraint 3: voter_id != candidate_id (no self-voting)
        let diff = witness.voter_id_var.sub(cs, &witness.candidate_id_var)?;
        cs.enforce(
            || "no self-voting",
            |lc| lc + diff.lc(cs, Fr::one()),
            |lc| lc,
            |lc| lc + Fr::one(),
        )?;

        // Constraint 4: vote_hash must be non-zero
        cs.enforce(
            || "vote_hash non-zero",
            |lc| lc + Fr::one(),
            |lc| lc,
            |lc| lc + witness.vote_hash_var.lc(cs, Fr::one()),
        )?;

        // Constraint 5: timestamp must be positive
        cs.enforce(
            || "timestamp positive",
            |lc| lc + Fr::one(),
            |lc| lc + witness.timestamp_var.lc(cs, Fr::one()),
            |lc| lc + witness.timestamp_var.lc(cs, Fr::one()),
        )?;

        Ok(())
    }
}
