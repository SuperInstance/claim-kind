//! Admit a claim only when the supplied evidence class can support it.
//!
//! A hash match is a derivation record. A slice view is a picture.
//! A contended timing is an observation. None of those is a rate, a
//! safety certificate, or the full tensor.

/// What the caller wants to say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claim {
    /// A throughput or latency rate.
    Rate,
    /// A replayed derivation record.
    Derivation,
    /// The full tensor or universe.
    Tensor,
    /// A safety or seaworthiness statement.
    Safety,
    /// A kept observation that does not upgrade itself.
    Observation,
}

/// What the caller actually has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence {
    /// A timing taken while other holders shared the device.
    ContendedTiming,
    /// A timing taken with the device otherwise free, holders named.
    ExclusiveTiming,
    /// A digest matched a previously recorded digest.
    HashMatch,
    /// A second machine replayed the derivation and matched the tip.
    ReplayMatch,
    /// A picture of one slice, with the unused axes named.
    SliceView,
    /// An integer fact lifted from a checked sentence.
    IntegerFact,
    /// The query named the gap that stopped it.
    NamedGap,
}

/// Why a claim was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub claim: Claim,
    pub reason: &'static str,
}

/// Admit `claim` from `evidence`, or refuse with the missing class.
pub fn admit(claim: Claim, evidence: &[Evidence]) -> Result<(), Refusal> {
    if evidence.is_empty() {
        return Err(Refusal {
            claim,
            reason: "no evidence",
        });
    }
    match claim {
        Claim::Safety => Err(Refusal {
            claim,
            reason: "this crate issues no safety claim",
        }),
        Claim::Rate => {
            if evidence.contains(&Evidence::ContendedTiming) {
                return Err(Refusal {
                    claim,
                    reason: "contended timing is not a rate",
                });
            }
            if evidence.contains(&Evidence::ExclusiveTiming) {
                Ok(())
            } else {
                Err(Refusal {
                    claim,
                    reason: "rate needs an exclusive timing",
                })
            }
        }
        Claim::Derivation => {
            if evidence.contains(&Evidence::ReplayMatch) {
                Ok(())
            } else if evidence.contains(&Evidence::HashMatch) {
                Err(Refusal {
                    claim,
                    reason: "a hash match is a derivation record, and replay is still required",
                })
            } else {
                Err(Refusal {
                    claim,
                    reason: "derivation needs a replay match",
                })
            }
        }
        Claim::Tensor => {
            if evidence.iter().all(|item| *item == Evidence::SliceView) {
                Err(Refusal {
                    claim,
                    reason: "a slice view is not the tensor",
                })
            } else {
                Err(Refusal {
                    claim,
                    reason: "this crate issues no tensor claim",
                })
            }
        }
        Claim::Observation => {
            if evidence.iter().any(|item| {
                matches!(
                    item,
                    Evidence::ContendedTiming
                        | Evidence::IntegerFact
                        | Evidence::NamedGap
                        | Evidence::SliceView
                        | Evidence::HashMatch
                )
            }) {
                Ok(())
            } else {
                Err(Refusal {
                    claim,
                    reason: "observation needs a named evidence class",
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contended_timing_cannot_be_a_rate() {
        let err = admit(Claim::Rate, &[Evidence::ContendedTiming]).unwrap_err();
        assert_eq!(err.reason, "contended timing is not a rate");
    }

    #[test]
    fn exclusive_timing_can_support_a_rate_claim() {
        admit(Claim::Rate, &[Evidence::ExclusiveTiming]).unwrap();
    }

    #[test]
    fn hash_match_is_not_yet_a_derivation() {
        let err = admit(Claim::Derivation, &[Evidence::HashMatch]).unwrap_err();
        assert!(err.reason.contains("replay"));
    }

    #[test]
    fn replay_match_admits_a_derivation_record() {
        admit(Claim::Derivation, &[Evidence::ReplayMatch]).unwrap();
    }

    #[test]
    fn slice_view_is_not_the_tensor() {
        let err = admit(Claim::Tensor, &[Evidence::SliceView]).unwrap_err();
        assert_eq!(err.reason, "a slice view is not the tensor");
    }

    #[test]
    fn safety_is_always_refused() {
        let err = admit(
            Claim::Safety,
            &[Evidence::ReplayMatch, Evidence::IntegerFact],
        )
        .unwrap_err();
        assert_eq!(err.reason, "this crate issues no safety claim");
    }

    #[test]
    fn contended_timing_can_be_kept_as_an_observation() {
        admit(Claim::Observation, &[Evidence::ContendedTiming]).unwrap();
    }

    #[test]
    fn empty_evidence_is_refused() {
        let err = admit(Claim::Observation, &[]).unwrap_err();
        assert_eq!(err.reason, "no evidence");
    }
}
