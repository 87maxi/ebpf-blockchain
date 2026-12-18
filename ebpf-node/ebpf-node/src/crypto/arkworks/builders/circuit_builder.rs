//! Constraint System Builder for R1CS
//!
//! Builder pattern for constructing and managing R1CS constraint systems

use super::super::arkworks::{ConstraintSystemRef, Fr};
use crate::crypto::arkworks::circuits::*;
use ark_relations::r1cs::{ConstraintSystem, SynthesisError};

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
    pub fn add_vote_constraints(&mut self, witness: &VoteWitness) -> Result<(), SynthesisError> {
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

    /// Add combined constraints for full circuit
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
        BlockCircuit::define(
            &cs_ref,
            &witness.block_witness,
            parent_timestamp,
            quorum_threshold,
        )?;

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
