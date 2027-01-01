# claim-kind agent contract

## Call

- `admit(claim, evidence) -> Result<(), Refusal>`
- `Claim`: `Rate`, `Derivation`, `Tensor`, `Safety`, `Observation`
- `Evidence`: `ContendedTiming`, `ExclusiveTiming`, `HashMatch`, `ReplayMatch`, `SliceView`, `IntegerFact`, `NamedGap`
- `Refusal { claim, reason }`

## Success

`Ok(())` admits that claim kind from those evidence classes. It does not return a rate, a digest, a tensor, or a safety certificate.

- `Rate` admits only when `ExclusiveTiming` is present and `ContendedTiming` is absent.
- `Derivation` admits only when `ReplayMatch` is present.
- `Observation` admits when at least one of `ContendedTiming`, `IntegerFact`, `NamedGap`, `SliceView`, or `HashMatch` is present.
- `Tensor` and `Safety` never admit.

## Failure

`Err(Refusal)` names the claim and a static reason. Empty evidence returns `no evidence` for every claim.

- `Rate` with `ExclusiveTiming` and `ContendedTiming` together refuses: `contended timing is not a rate`.
- `Derivation` with only `HashMatch` refuses: replay is still required.
- `Safety` with `ReplayMatch` refuses: this crate issues no safety claim.
- `Observation` with only `ExclusiveTiming` refuses: `observation needs a named evidence class`. The README names contended timing as a keepable observation. It does not claim exclusive-only observation admits.

## Invariants

- Contended timing is never a rate, even beside exclusive timing.
- A hash match is a derivation record. Replay is still required.
- A slice view is not the tensor.
- Safety is always refused.
- The crate trusts the caller's evidence labels. It does not re-measure them.

## Out of scope

Measuring timings, listing GPU holders, hashing, replaying proofs, storing tensors, and issuing safety or seaworthiness statements.

## Does not prove

A passing test is not a proof, a safety claim, or a rate. Admission of `Claim::Rate` does not prove exclusive occupancy. Admission of `Claim::Derivation` does not prove the tip. Admission of `Claim::Observation` does not upgrade the observation.
