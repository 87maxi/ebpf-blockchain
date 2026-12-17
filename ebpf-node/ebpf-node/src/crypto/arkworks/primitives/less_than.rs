//! Less-than Constraint for R1CS
//!
//! Constraint: a < b (with slack variable)

use super::super::arkworks::Fr;
use ark_relations::r1cs::SynthesisError;
use ark_relations::r1cs::{ConstraintSystemRef, Variable};
use num_fp256::Fp256Constraint;

/// Generic constraint for less-than check
#[derive(Clone, Debug)]
pub struct LessThanConstraint;

impl LessThanConstraint {
    /// Less-than: a < b (with slack variable)
    pub fn define(
        cs: &ConstraintSystemRef<Fr>,
        a: &Fp256Constraint,
        b: &Fp256Constraint,
    ) -> Result<(), SynthesisError> {
        let slack =
            num_fp256::Fp256::new_variable(cs.clone(), || Ok(Fr::zero()), Variable::Witness(0))?;

        let diff = b.sub(cs, a)?;
        let result = diff.add(cs, &slack)?;

        cs.enforce(
            || "less-than check",
            |lc| lc + result.lc(cs, Fr::one()),
            |lc| lc,
            |lc| lc + Fr::one(),
        )?;
        Ok(())
    }
}
