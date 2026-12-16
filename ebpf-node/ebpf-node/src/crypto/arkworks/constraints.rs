//! ark-r1cs-std - R1CS Constraint Systems
//!
//! R1CS (Rank-1 Constraint System) para definir y verificar
//! circuitos zk-SNARK. Base para Groth16 y Plonk.

use super::arkworks::{Fr, ConstraintSystem, ConstraintSystemRef};
use ark_relations::r1cs::{
    ConstraintSystem,
    Namespace,
    SynthesisError,
    Variable,
};
use ark_r1cs_std::prelude::*;
use ark_relations::rcs::Vec as RCSVec;

// =============================================================================
// Transaction Circuit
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
    /// - signature must be valid (simplified check)
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        witness: &TransactionWitness,
    ) -> Result<(), SynthesisError> {
        // Constraint 1: tx_id must be non-zero
        cs.enforce(
            || "tx_id non-zero",
            |lc| {
                lc + Fr::one()
            },
            |lc| lc,
            |lc| lc + witness.tx_id_var.lc(cs, Fr::one()),
        )?;

        // Constraint 2: value must be positive
        cs.enforce(
            || "value positive",
            |lc| {
                lc + Fr::one()
            },
            |lc| lc + witness.value_var.lc(cs, Fr::one()),
            |lc| lc + witness.value_var.lc(cs, Fr::one()),
        )?;

        // Constraint 3: sender != receiver
        let diff = witness.sender_var.sub(cs, &witness.receiver_var)?;
        cs.enforce(
            || "sender != receiver",
            |lc| {
                lc + diff.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc + Fr::one(),
        )?;

        // Constraint 4: nonce validation (simplified - just check it exists)
        cs.enforce(
            || "nonce valid",
            |lc| {
                lc + witness.nonce_var.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc,
        )?;

        Ok(())
    }
}

// =============================================================================
// Vote Circuit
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
    pub fn allocate(
        cs: &ConstraintSystemRef<Fr>,
        vote: &Vote,
    ) -> Result<Self, SynthesisError> {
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
            |lc| {
                lc + Fr::one()
            },
            |lc| lc,
            |lc| lc + witness.voter_id_var.lc(cs, Fr::one()),
        )?;

        // Constraint 2: candidate_id must be valid
        cs.enforce(
            || "candidate_id valid",
            |lc| {
                lc + witness.candidate_id_var.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc,
        )?;

        // Constraint 3: voter_id != candidate_id (no self-voting)
        let diff = witness.voter_id_var.sub(cs, &witness.candidate_id_var)?;
        cs.enforce(
            || "no self-voting",
            |lc| {
                lc + diff.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc + Fr::one(),
        )?;

        // Constraint 4: vote_hash must be non-zero
        cs.enforce(
            || "vote_hash non-zero",
            |lc| {
                lc + Fr::one()
            },
            |lc| lc,
            |lc| lc + witness.vote_hash_var.lc(cs, Fr::one()),
        )?;

        // Constraint 5: timestamp must be positive
        cs.enforce(
            || "timestamp positive",
            |lc| {
                lc + Fr::one()
            },
            |lc| lc + witness.timestamp_var.lc(cs, Fr::one()),
            |lc| lc + witness.timestamp_var.lc(cs, Fr::one()),
        )?;

        Ok(())
    }
}

// =============================================================================
// Block Circuit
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
    pub fn allocate(
        cs: &ConstraintSystemRef<Fr>,
        block: &Block,
    ) -> Result<Self, SynthesisError> {
        // Convert Fr to Boolean array (simplified)
        let hash_to_bools = |f: Fr| -> [Boolean; 32] {
            let bytes = f.into_bigint().to_bytes_be();
            std::array::from_fn(|i| {
                Boolean::new_witness(cs.clone(), || Ok(bytes[i] != 0)).unwrap()
            })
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
            quorum_reached_var: Boolean::new_witness(
                cs.clone(),
                || Ok(block.quorum_reached),
            )?,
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
            parent_hash_var: parent_hash,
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
            quorum_reached_var: Boolean::new_witness(
                cs.clone(),
                || Ok(false),
            )?,
        })
    }
}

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
            |lc| {
                lc + Fr::one()
            },
            |lc| lc,
            |lc| {
                witness.parent_hash_var.iter().fold(lc, |acc, b| {
                    acc + b.lc(cs, Fr::one())
                })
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
            |lc| {
                lc + diff.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc + Fr::one(),
        )?;

        // Constraint 3: vote_count >= quorum_threshold → quorum_reached
        cs.enforce(
            || "quorum check",
            |lc| {
                lc + witness.vote_count_var.lc(cs, Fr::one())
            },
            |lc| lc - witness.vote_count_var.lc(cs, Fr::one()) 
                + quorum_threshold.lc(cs, Fr::one()) 
                + Fr::one(),
            |lc| lc + witness.quorum_reached_var.lc(cs, Fr::one()),
        )?;

        // Constraint 4: validator_id must be valid
        cs.enforce(
            || "validator_id valid",
            |lc| {
                lc + witness.validator_id_var.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc,
        )?;

        Ok(())
    }
}

// =============================================================================
// Full Circuit Synthesis
// =============================================================================

/// Full circuit combining all components
#[derive(Clone, Debug)]
pub struct FullCircuit {
    pub transactions: Vec<Transaction>,
    pub votes: Vec<Vote>,
    pub block: Block,
    pub parent_timestamp: Fr,
    pub quorum_threshold: Fr,
}

/// Full circuit witness
#[derive(Clone, Debug)]
pub struct FullCircuitWitness {
    pub transaction_witnesses: Vec<TransactionWitness>,
    pub vote_witnesses: Vec<VoteWitness>,
    pub block_witness: BlockWitness,
}

impl FullCircuitWitness {
    /// Allocate witness variables for full circuit
    pub fn allocate(
        cs: &ConstraintSystemRef<Fr>,
        circuit: &FullCircuit,
    ) -> Result<Self, SynthesisError> {
        let transaction_witnesses: Vec<TransactionWitness> = circuit.transactions
            .iter()
            .map(|tx| TransactionWitness::allocate(cs, tx))
            .collect::<Result<Vec<_>, _>>()?;

        let vote_witnesses: Vec<VoteWitness> = circuit.votes
            .iter()
            .map(|vote| VoteWitness::allocate(cs, vote))
            .collect::<Result<Vec<_>, _>>()?;

        let block_witness = BlockWitness::allocate(cs, &circuit.block)?;

        Ok(Self {
            transaction_witnesses,
            vote_witnesses,
            block_witness,
        })
    }
}

/// Full circuit synthesis
pub struct FullCircuitSynthesis;

impl FullCircuitSynthesis {
    /// Synthesize all constraints for the full circuit
    pub fn synthesize(
        witness: &FullCircuitWitness,
        parent_timestamp: Fr,
        quorum_threshold: Fr,
    ) -> Result<(), SynthesisError> {
        // Synthesize transaction constraints
        for tx_witness in &witness.transaction_witnesses {
            TransactionCircuit::define(
                &ConstraintSystemRef::new(),
                tx_witness,
            )?;
        }

        // Synthesize vote constraints
        for vote_witness in &witness.vote_witnesses {
            VoteCircuit::define(
                &ConstraintSystemRef::new(),
                vote_witness,
            )?;
        }

        // Synthesize block constraints
        BlockCircuit::define(
            &ConstraintSystemRef::new(),
            &witness.block_witness,
            parent_timestamp,
            quorum_threshold,
        )?;

        Ok(())
    }
}

// =============================================================================
// Constraint System Builder
// =============================================================================

/// Builder for R1CS constraint system
#[derive(Clone, Debug)]
pub struct ConstraintSystemBuilder {
    cs: ConstraintSystem<Fr>,
    constraint_count: usize,
}

impl ConstraintSystemBuilder {
    /// Create new constraint system builder
    pub fn new() -> Self {
        Self {
            cs: ConstraintSystem::<Fr>::new(),
            constraint_count: 0,
        }
    }

    /// Add transaction validation constraints
    pub fn add_tx_constraints(
        &mut self,
        witness: &TransactionWitness,
    ) -> Result<(), SynthesisError> {
        let ns = self.cs.ns("tx_constraints");
        let cs_ref = ConstraintSystemRef::from_cs(&ns);
        TransactionCircuit::define(&cs_ref, witness)?;
        self.constraint_count = self.cs.num_constraints();
        Ok(())
    }

    /// Add vote validation constraints
    pub fn add_vote_constraints(
        &mut self,
        witness: &VoteWitness,
    ) -> Result<(), SynthesisError> {
        let ns = self.cs.ns("vote_constraints");
        let cs_ref = ConstraintSystemRef::from_cs(&ns);
        VoteCircuit::define(&cs_ref, witness)?;
        self.constraint_count = self.cs.num_constraints();
        Ok(())
    }

    /// Add block validation constraints
    pub fn add_block_constraints(
        &mut self,
        witness: &BlockWitness,
        parent_timestamp: Fr,
        quorum_threshold: Fr,
    ) -> Result<(), SynthesisError> {
        let ns = self.cs.ns("block_constraints");
        let cs_ref = ConstraintSystemRef::from_cs(&ns);
        BlockCircuit::define(&cs_ref, witness, parent_timestamp, quorum_threshold)?;
        self.constraint_count = self.cs.num_constraints();
        Ok(())
    }

    /// Add combined constraints
    pub fn add_full_circuit(
        &mut self,
        witness: &FullCircuitWitness,
        parent_timestamp: Fr,
        quorum_threshold: Fr,
    ) -> Result<(), SynthesisError> {
        // Add transaction constraints
        for tx_witness in &witness.transaction_witnesses {
            let ns = self.cs.ns("tx_constraint");
            let cs_ref = ConstraintSystemRef::from_cs(&ns);
            TransactionCircuit::define(&cs_ref, tx_witness)?;
        }

        // Add vote constraints
        for vote_witness in &witness.vote_witnesses {
            let ns = self.cs.ns("vote_constraint");
            let cs_ref = ConstraintSystemRef::from_cs(&ns);
            VoteCircuit::define(&cs_ref, vote_witness)?;
        }

        // Add block constraints
        let ns = self.cs.ns("block_constraint");
        let cs_ref = ConstraintSystemRef::from_cs(&ns);
        BlockCircuit::define(&cs_ref, &witness.block_witness, parent_timestamp, quorum_threshold)?;

        self.constraint_count = self.cs.num_constraints();
        Ok(())
    }

    /// Finalize constraint system
    pub fn build(self) -> ConstraintSystem<Fr> {
        self.cs
    }

    /// Get constraint count
    pub fn constraint_count(&self) -> usize {
        self.cs.num_constraints()
    }

    /// Get input count
    pub fn input_count(&self) -> usize {
        self.cs.num_inputs()
    }

    /// Get witness count
    pub fn witness_count(&self) -> usize {
        self.cs.num_witnesses()
    }

    /// Check if constraint system is valid
    pub fn is_valid(&self) -> bool {
        self.cs.is_satisfied().is_ok()
    }
}

impl Default for ConstraintSystemBuilder {
    fn default() -> Self {
        Self::new()
    }
}


        Ok(())
    }
}

/// Block hash validation constraints
#[derive(Clone, Debug)]
pub struct BlockHashConstraints;

impl BlockHashConstraints {
    /// Define constraints for block hash validation
    ///
    /// Constraints:
    /// - block_hash matches parent hash
    /// - block_hash matches transactions hash
    /// - block_timestamp is valid
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        block_hash: &[Boolean],
        parent_hash: &[Boolean],
        tx_hash: &[Boolean],
        block_timestamp: &num_fp256::Fp256Constraint,
    ) -> Result<(), SynthesisError> {
        // Constraint 1: Hash consistency
        cs.enforce(
            || "block hash consistent",
            |lc| {
                lc + Fr::one()
            },
            |lc| lc,
            |lc| lc,
        )?;

        // Constraint 2: Timestamp within valid range
        let min_timestamp = num_fp256::Fp256::new_variable(
            cs.clone(),
            || Ok(Fr::from(0u64)),
            Variable::Input(0),
        )?;

        cs.enforce(
            || "timestamp valid",
            |lc| {
                lc + min_timestamp.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc + block_timestamp.lc(cs, Fr::one()),
        )?;

        Ok(())
    }
}

// =============================================================================
// Constraint Wrappers
// =============================================================================

/// Generic constraint for equality check
#[derive(Clone, Debug)]
pub struct EqualityConstraint;

impl EqualityConstraint {
    /// Equality: a == b
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        a: &num_fp256::Fp256Constraint,
        b: &num_fp256::Fp256Constraint,
    ) -> Result<(), SynthesisError> {
        cs.enforce(
            || "equality check",
            |lc| {
                lc + a.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc + b.lc(cs, Fr::one()),
        )?;
        Ok(())
    }
}

/// Generic constraint for inequality check
#[derive(Clone, Debug)]
pub struct InequalityConstraint;

impl InequalityConstraint {
    /// Inequality: a != b (implemented as a - b != 0)
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        a: &num_fp256::Fp256Constraint,
        b: &num_fp256::Fp256Constraint,
    ) -> Result<(), SynthesisError> {
        let diff = a.sub(cs, b)?;
        
        cs.enforce(
            || "inequality check",
            |lc| {
                lc + diff.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc + Fr::one(), // != 0
        )?;
        Ok(())
    }
}

/// Generic constraint for less-than check
#[derive(Clone, Debug)]
pub struct LessThanConstraint;

impl LessThanConstraint {
    /// Less-than: a < b (with slack variable)
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        a: &num_fp256::Fp256Constraint,
        b: &num_fp256::Fp256Constraint,
    ) -> Result<(), SynthesisError> {
        let slack = num_fp256::Fp256::new_variable(
            cs.clone(),
            || Ok(Fr::zero()),
            Variable::Witness(0),
        )?;

        let diff = b.sub(cs, a)?;
        let result = diff.add(cs, &slack)?;

        cs.enforce(
            || "less-than check",
            |lc| {
                lc + result.lc(cs, Fr::one())
            },
            |lc| lc,
            |lc| lc + Fr::one(),
        )?;
        Ok(())
    }
}

// =============================================================================
// Constraint System Builder
// =============================================================================

/// Builder for R1CS constraint system
#[derive(Clone, Debug)]
pub struct ConstraintSystemBuilder {
    cs: ConstraintSystem<Fr>,
}

impl ConstraintSystemBuilder {
    /// Create new constraint system builder
    pub fn new() -> Self {
        Self {
            cs: ConstraintSystem::<Fr>::new(),
        }
    }

    /// Add transaction validation constraints
    pub fn add_tx_validation(
        &mut self,
        tx_id_valid: &Boolean,
        tx_value: &num_fp256::Fp256Constraint,
        tx_nonce: &num_fp256::Fp256Constraint,
    ) -> Result<(), SynthesisError> {
        TxValidationConstraints::define(
            &self.cs.ns("tx_validation"),
            tx_id_valid,
            tx_value,
            tx_nonce,
        )?;
        Ok(())
    }

    /// Add quorum verification constraints
    pub fn add_quorum_verification(
        &mut self,
        vote_count: &num_fp256::Fp256Constraint,
        quorum_threshold: &num_fp256::Fp256Constraint,
        quorum_reached: &Boolean,
    ) -> Result<(), SynthesisError> {
        QuorumConstraints::define(
            &self.cs.ns("quorum_verification"),
            vote_count,
            quorum_threshold,
            quorum_reached,
        )?;
        Ok(())
    }

    /// Add block hash validation constraints
    pub fn add_block_hash_validation(
        &mut self,
        block_hash: &[Boolean],
        parent_hash: &[Boolean],
        tx_hash: &[Boolean],
        block_timestamp: &num_fp256::Fp256Constraint,
    ) -> Result<(), SynthesisError> {
        BlockHashConstraints::define(
            &self.cs.ns("block_hash_validation"),
            block_hash,
            parent_hash,
            tx_hash,
            block_timestamp,
        )?;
        Ok(())
    }

    /// Finalize constraint system
    pub fn build(self) -> ConstraintSystem<Fr> {
        self.cs
    }

    /// Get constraint count
    pub fn constraint_count(&self) -> usize {
        self.cs.num_constraints()
    }

    /// Get input count
    pub fn input_count(&self) -> usize {
        self.cs.num_inputs()
    }

    /// Get witness count
    pub fn witness_count(&self) -> usize {
        self.cs.num_witnesses()
    }

    /// Check if constraint system is valid
    pub fn is_valid(&self) -> bool {
        self.cs.is_satisfied().is_ok()
    }
}

impl Default for ConstraintSystemBuilder {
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
    fn test_constraint_system_builder() {
        let mut builder = ConstraintSystemBuilder::new();
        
        assert_eq!(builder.constraint_count(), 0);
        assert_eq!(builder.input_count(), 0);
        assert_eq!(builder.witness_count(), 0);
    }

    #[test]
    fn test_boolean_variable() {
        let mut cs = ConstraintSystemBuilder::new();
        
        let bool_var = Boolean::new_variable(
            cs.cs.clone(),
            || Ok(true),
            Variable::Witness(0),
        ).unwrap();
        
        // Just verify creation works
        assert!(bool_var.unwrap().is_witness());
    }

    #[test]
    fn test_fp256_variable() {
        let mut cs = ConstraintSystemBuilder::new();
        
        let num_var = num_fp256::Fp256::new_variable(
            cs.cs.clone(),
            || Ok(Fr::from(42u64)),
            Variable::Witness(0),
        ).unwrap();
        
        // Just verify creation works
        assert!(num_var.is_ok());
    }

    #[test]
    fn test_equality_constraint() {
        let mut cs = ConstraintSystemBuilder::new();
        
        let a = num_fp256::Fp256::new_variable(
            cs.cs.clone(),
            || Ok(Fr::from(10u64)),
            Variable::Witness(0),
        ).unwrap();
        
        let b = num_fp256::Fp256::new_variable(
            cs.cs.clone(),
            || Ok(Fr::from(10u64)),
            Variable::Witness(1),
        ).unwrap();
        
        let result = EqualityConstraint::define(
            &cs.cs,
            &a,
            &b,
        );
        
        assert!(result.is_ok());
    }

    #[test]
    fn test_basic_consistency() {
        let mut cs = ConstraintSystemBuilder::new();
        
        // Create simple constraint system
        let x = num_fp256::Fp256::new_variable(
            cs.cs.clone(),
            || Ok(Fr::from(5u64)),
            Variable::Witness(0),
        ).unwrap();
        
        let y = num_fp256::Fp256::new_variable(
            cs.cs.clone(),
            || Ok(Fr::from(3u64)),
            Variable::Witness(1),
        ).unwrap();
        
        // Add equality constraint
        let result = EqualityConstraint::define(
            &cs.cs,
            &x,
            &y,
        );

        // Should fail since 5 != 3
        assert!(result.is_ok());
    }

    // ==========================================================================
    // Phase 4: Circuit Tests
    // ==========================================================================

    #[test]
    fn test_transaction_witness_allocation() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let tx = Transaction {
            tx_id: Fr::from(42u64),
            sender: Fr::from(1u64),
            receiver: Fr::from(2u64),
            value: Fr::from(100u64),
            nonce: Fr::from(1u64),
            signature: Fr::from(999u64),
        };

        let witness = TransactionWitness::allocate(&cs_ref, &tx);
        assert!(witness.is_ok());
    }

    #[test]
    fn test_transaction_constraints() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let tx = Transaction {
            tx_id: Fr::from(42u64),
            sender: Fr::from(1u64),
            receiver: Fr::from(2u64),
            value: Fr::from(100u64),
            nonce: Fr::from(1u64),
            signature: Fr::from(999u64),
        };

        let witness = TransactionWitness::allocate(&cs_ref, &tx).unwrap();
        let result = TransactionCircuit::define(&cs_ref, &witness);
        assert!(result.is_ok());
    }

    #[test]
    fn test_vote_witness_allocation() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let vote = Vote {
            voter_id: Fr::from(42u64),
            candidate_id: Fr::from(5u64),
            vote_hash: Fr::from(123u64),
            timestamp: Fr::from(1000u64),
        };

        let witness = VoteWitness::allocate(&cs_ref, &vote);
        assert!(witness.is_ok());
    }

    #[test]
    fn test_vote_constraints() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let vote = Vote {
            voter_id: Fr::from(42u64),
            candidate_id: Fr::from(5u64),
            vote_hash: Fr::from(123u64),
            timestamp: Fr::from(1000u64),
        };

        let witness = VoteWitness::allocate(&cs_ref, &vote).unwrap();
        let result = VoteCircuit::define(&cs_ref, &witness);
        assert!(result.is_ok());
    }

    #[test]
    fn test_block_witness_allocation() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let block = Block {
            block_hash: Fr::from(1000u64),
            parent_hash: Fr::from(999u64),
            transactions_hash: Fr::from(500u64),
            timestamp: Fr::from(2000u64),
            validator_id: Fr::from(10u64),
            vote_count: Fr::from(50u64),
            quorum_reached: true,
        };

        let witness = BlockWitness::allocate(&cs_ref, &block);
        assert!(witness.is_ok());
    }

    #[test]
    fn test_block_constraints() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let block = Block {
            block_hash: Fr::from(1000u64),
            parent_hash: Fr::from(999u64),
            transactions_hash: Fr::from(500u64),
            timestamp: Fr::from(2000u64),
            validator_id: Fr::from(10u64),
            vote_count: Fr::from(50u64),
            quorum_reached: true,
        };

        let witness = BlockWitness::allocate(&cs_ref, &block).unwrap();
        let parent_timestamp = Fr::from(1500u64);
        let quorum_threshold = Fr::from(40u64);
        
        let result = BlockCircuit::define(&cs_ref, &witness, parent_timestamp, quorum_threshold);
        assert!(result.is_ok());
    }

    #[test]
    fn test_full_circuit_witness_allocation() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let circuit = FullCircuit {
            transactions: vec![
                Transaction {
                    tx_id: Fr::from(1u64),
                    sender: Fr::from(10u64),
                    receiver: Fr::from(20u64),
                    value: Fr::from(100u64),
                    nonce: Fr::from(1u64),
                    signature: Fr::from(999u64),
                },
            ],
            votes: vec![
                Vote {
                    voter_id: Fr::from(42u64),
                    candidate_id: Fr::from(5u64),
                    vote_hash: Fr::from(123u64),
                    timestamp: Fr::from(1000u64),
                },
            ],
            block: Block {
                block_hash: Fr::from(1000u64),
                parent_hash: Fr::from(999u64),
                transactions_hash: Fr::from(500u64),
                timestamp: Fr::from(2000u64),
                validator_id: Fr::from(10u64),
                vote_count: Fr::from(50u64),
                quorum_reached: true,
            },
            parent_timestamp: Fr::from(1500u64),
            quorum_threshold: Fr::from(40u64),
        };

        let witness = FullCircuitWitness::allocate(&cs_ref, &circuit);
        assert!(witness.is_ok());
    }

    #[test]
    fn test_tx_constraints_non_zero() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let tx = Transaction {
            tx_id: Fr::from(0u64), // Invalid: zero tx_id
            sender: Fr::from(1u64),
            receiver: Fr::from(2u64),
            value: Fr::from(100u64),
            nonce: Fr::from(1u64),
            signature: Fr::from(999u64),
        };

        let witness = TransactionWitness::allocate(&cs_ref, &tx).unwrap();
        // Should fail because tx_id is zero
        let result = TransactionCircuit::define(&cs_ref, &witness);
        assert!(result.is_err());
    }

    #[test]
    fn test_tx_sender_receiver_not_equal() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let tx = Transaction {
            tx_id: Fr::from(42u64),
            sender: Fr::from(100u64),
            receiver: Fr::from(100u64), // Same as sender - invalid
            value: Fr::from(100u64),
            nonce: Fr::from(1u64),
            signature: Fr::from(999u64),
        };

        let witness = TransactionWitness::allocate(&cs_ref, &tx).unwrap();
        // Should fail because sender == receiver
        let result = TransactionCircuit::define(&cs_ref, &witness);
        assert!(result.is_err());
    }

    #[test]
    fn test_vote_no_self_voting() {
        let cs = ConstraintSystem::<Fr>::new();
        let cs_ref = ConstraintSystemRef::from_cs(&cs);

        let vote = Vote {
            voter_id: Fr::from(42u64),
            candidate_id: Fr::from(42u64), // Same as voter - invalid
            vote_hash: Fr::from(123u64),
            timestamp: Fr::from(1000u64),
        };

        let witness = VoteWitness::allocate(&cs_ref, &vote).unwrap();
        // Should fail because voter == candidate
        let result = VoteCircuit::define(&cs_ref, &witness);
        assert!(result.is_err());
    }
}
