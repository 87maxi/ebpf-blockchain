//! Equality Constraint for R1CS
//!
//! Constraint: a == b

use super::super::arkworks::Fr;
use ark_relations::r1cs::ConstraintSystemRef;
use ark_relations::r1cs::SynthesisError;
use num_fp256::Fp256Constraint;

/// Generic constraint for equality check
#[derive(Clone, Debug)]
pub struct EqualityConstraint;

impl EqualityConstraint {
    /// Equality: a == b
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        a: &Fp256Constraint,
        b: &Fp256Constraint,
    ) -> Result<(), SynthesisError> {
        cs.enforce(
            || "equality check",
            |lc| lc + a.lc(cs, Fr::one()),
            |lc| lc,
            |lc| lc + b.lc(cs, Fr::one()),
        )?;
        Ok(())
    }
}
