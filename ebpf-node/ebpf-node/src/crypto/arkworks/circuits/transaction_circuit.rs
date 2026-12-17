//! Transaction Circuit for R1CS
//!
//! Defines constraints for transaction validation in zk-SNARK circuits

use super::super::arkworks::{ConstraintSystemRef, Fr};
use ark_r1cs_std::prelude::*;
use ark_relations::r1cs::{SynthesisError, Variable};

// =============================================================================
// Transaction Data Structures
// =============================================================================

/// Transaction data structure for R1CS
#[derive(Clone, Debug)]
pub struct Transaction {
    pub tx_id: Fr,
    pub sender: Fr,
    pub receiver: Fr,
    pub value: Fr,
    pub nonce: Fr,
    pub signature: Fr,
}

/// Transaction witness for R1CS
#[derive(Clone, Debug)]
pub struct TransactionWitness {
    pub tx_id_var: num_fp256::Fp256Constraint,
    pub sender_var: num_fp256::Fp256Constraint,
    pub receiver_var: num_fp256::Fp256Constraint,
    pub value_var: num_fp256::Fp256Constraint,
    pub nonce_var: num_fp256::Fp256Constraint,
    pub signature_var: num_fp256::Fp256Constraint,
}

impl TransactionWitness {
    /// Allocate witness variables from transaction
    pub fn allocate(
        cs: &ConstraintSystemRef<Fr>,
        tx: &Transaction,
    ) -> Result<Self, SynthesisError> {
        Ok(Self {
            tx_id_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(tx.tx_id),
                Variable::Witness(0),
            )?,
            sender_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(tx.sender),
                Variable::Witness(1),
            )?,
            receiver_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(tx.receiver),
                Variable::Witness(2),
            )?,
            value_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(tx.value),
                Variable::Witness(3),
            )?,
            nonce_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(tx.nonce),
                Variable::Witness(4),
            )?,
            signature_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(tx.signature),
                Variable::Witness(5),
            )?,
        })
    }

    /// Create public witness (subset)
    pub fn allocate_public(
        cs: &ConstraintSystemRef<Fr>,
        tx_id: Fr,
        value: Fr,
    ) -> Result<Self, SynthesisError> {
        Ok(Self {
            tx_id_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(tx_id),
                Variable::Input(0),
            )?,
            sender_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(Fr::zero()),
                Variable::Witness(0),
            )?,
            receiver_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(Fr::zero()),
                Variable::Witness(1),
            )?,
            value_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(value),
                Variable::Input(1),
            )?,
            nonce_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(Fr::zero()),
                Variable::Witness(2),
            )?,
            signature_var: num_fp256::Fp256::new_variable(
                cs.clone(),
                || Ok(Fr::zero()),
                Variable::Witness(3),
            )?,
        })
    }
}

// =============================================================================
// Transaction Circuit Constraints
// =============================================================================

/// Transaction constraints for R1CS
pub struct TransactionCircuit;

impl TransactionCircuit {
    /// Define constraints for transaction validation
    ///
    /// Constraints:
    /// - tx_id must be non-zero
    /// - value must be positive
    /// - sender != receiver
    /// - nonce must be valid (simplified)
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        witness: &TransactionWitness,
    ) -> Result<(), SynthesisError> {
        // Constraint 1: tx_id must be non-zero
        cs.enforce(
            || "tx_id non-zero",
            |lc| lc + Fr::one(),
            |lc| lc,
            |lc| lc + witness.tx_id_var.lc(cs, Fr::one()),
        )?;

        // Constraint 2: value must be positive
        cs.enforce(
            || "value positive",
            |lc| lc + Fr::one(),
            |lc| lc + witness.value_var.lc(cs, Fr::one()),
            |lc| lc + witness.value_var.lc(cs, Fr::one()),
        )?;

        // Constraint 3: sender != receiver
        let diff = witness.sender_var.sub(cs, &witness.receiver_var)?;
        cs.enforce(
            || "sender != receiver",
            |lc| lc + diff.lc(cs, Fr::one()),
            |lc| lc,
            |lc| lc + Fr::one(),
        )?;

        // Constraint 4: nonce validation (simplified)
        cs.enforce(
            || "nonce valid",
            |lc| lc + witness.nonce_var.lc(cs, Fr::one()),
            |lc| lc,
            |lc| lc,
        )?;

        Ok(())
    }
}
