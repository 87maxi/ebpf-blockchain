//! Vote types module
//! Contains Vote and SignedVote types

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::config::types::{ValidatorId, TxId};

/// Vote structure for consensus with strongly-typed identifiers
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Vote {
    pub tx_id: TxId,
    pub voter_id: ValidatorId,
    pub timestamp: u64,
    pub validator_id: ValidatorId,
}

impl Vote {
    /// Create byte representation for signing/verification
    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_string(self).unwrap_or_default().into_bytes()
    }

    /// Create a new vote with strongly-typed identifiers
    pub fn new(tx_id: TxId, voter_id: ValidatorId, validator_id: ValidatorId) -> Self {
        Self {
            tx_id,
            voter_id,
            validator_id,
            timestamp: crate::config::node::get_current_timestamp(),
        }
    }
}

/// Signed vote for consensus with cryptographic signature
#[derive(Clone, Debug)]
pub struct SignedVote {
    pub vote: Vote,
    pub signature: Signature,
}

impl Serialize for SignedVote {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("SignedVote", 2)?;
        state.serialize_field("vote", &self.vote)?;
        let sig_bytes: Vec<u8> = self.signature.to_bytes().to_vec();
        state.serialize_field("signature", &sig_bytes)?;
        state.end()
    }
}

impl<'de> Deserialize<'de> for SignedVote {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::{self, MapAccess};
        struct SignedVoteVisitor;

        impl<'de> serde::de::Visitor<'de> for SignedVoteVisitor {
            type Value = SignedVote;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("struct SignedVote")
            }

            fn visit_map<V>(self, mut map: V) -> Result<SignedVote, V::Error>
            where
                V: MapAccess<'de>,
            {
                let mut vote: Option<Vote> = None;
                let mut signature_bytes: Option<Vec<u8>> = None;

                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "vote" => {
                            if vote.is_some() {
                                return Err(serde::de::Error::duplicate_field("vote"));
                            }
                            vote = Some(map.next_value()?);
                        }
                        "signature" => {
                            if signature_bytes.is_some() {
                                return Err(serde::de::Error::duplicate_field("signature"));
                            }
                            signature_bytes = Some(map.next_value()?);
                        }
                        _ => {
                            let _ = map.next_value::<serde::de::IgnoredAny>();
                        }
                    }
                }

                let vote = vote.ok_or_else(|| serde::de::Error::missing_field("vote"))?;
                let signature_bytes =
                    signature_bytes.ok_or_else(|| serde::de::Error::missing_field("signature"))?;
                let signature =
                    Signature::from_slice(&signature_bytes).map_err(serde::de::Error::custom)?;

                Ok(SignedVote { vote, signature })
            }
        }

        deserializer.deserialize_struct("SignedVote", &["vote", "signature"], SignedVoteVisitor)
    }
}
