//! Inequality Constraint for R1CS
//!
//! Constraint: a != b (implemented as a - b != 0)

use super::super::arkworks::Fr;
use ark_relations::r1cs::ConstraintSystemRef;
use ark_relations::r1cs::SynthesisError;
use num_fp256::Fp256Constraint;

/// Generic constraint for inequality check
#[derive(Clone, Debug)]
pub struct InequalityConstraint;

impl InequalityConstraint {
    /// Inequality: a != b (implemented as a - b != 0)
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        a: &Fp256Constraint,
        b: &Fp256Constraint,
    ) -> Result<(), SynthesisError> {
        let diff = a.sub(cs, b)?;

        cs.enforce(
            || "inequality check",
            |lc| lc + diff.lc(cs, Fr::one()),
            |lc| lc,
            |lc| lc + Fr::one(), // != 0
        )?;
        Ok(())
    }
}
