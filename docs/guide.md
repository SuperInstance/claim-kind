# claim-kind guide

## Why the evidence class comes first

A caller often wants to say more than the evidence can carry. A contended timing can be kept. It is not a rate. A hash match can be kept as a derivation record. Replay is still required before this crate admits a derivation claim. A slice view is a picture of one slice. This crate issues no safety claim and no tensor claim.

`admit` looks only at the claim kind and the evidence classes the caller named. It does not measure a GPU, hash a file, or replay a derivation.

## Call

```rust
use claim_kind::{admit, Claim, Evidence};

admit(Claim::Observation, &[Evidence::ContendedTiming]).unwrap();
assert!(admit(Claim::Rate, &[Evidence::ContendedTiming]).is_err());
```

`admit(claim, evidence)` returns `Ok(())` or `Err(Refusal { claim, reason })`.

## Success

`Ok(())` means the named evidence classes are enough for that claim kind, and only for that kind.

| Claim | Admitted when |
|---|---|
| `Rate` | `ExclusiveTiming` is present and `ContendedTiming` is absent |
| `Derivation` | `ReplayMatch` is present |
| `Observation` | at least one of `ContendedTiming`, `IntegerFact`, `NamedGap`, `SliceView`, or `HashMatch` is present |
| `Tensor` | never |
| `Safety` | never |

`Observation` with only `ExclusiveTiming` is refused. Exclusive timing can support a rate claim. It is not one of the named observation classes. The README says a contended timing may be kept as an observation. It does not say exclusive timing alone is an observation.

## Failure

Empty evidence is refused for every claim, with reason `no evidence`.

| Case | Reason |
|---|---|
| `Rate` with any `ContendedTiming`, including together with `ExclusiveTiming` | `contended timing is not a rate` |
| `Rate` without `ExclusiveTiming` | `rate needs an exclusive timing` |
| `Derivation` with only `HashMatch` | `a hash match is a derivation record, and replay is still required` |
| `Derivation` without `ReplayMatch` or `HashMatch` | `derivation needs a replay match` |
| `Tensor` with only `SliceView` | `a slice view is not the tensor` |
| `Tensor` with any other evidence | `this crate issues no tensor claim` |
| `Safety` with any evidence, including `ReplayMatch` | `this crate issues no safety claim` |
| `Observation` with only `ExclusiveTiming` or only `ReplayMatch` | `observation needs a named evidence class` |

## Invariants

- Contended timing in a rate claim refuses even when exclusive timing is also present.
- A hash match does not admit a derivation claim.
- Safety is refused even when `ReplayMatch` is present.
- Empty evidence never admits.
- Admission of a rate claim does not check that the timing was exclusive. The caller named `ExclusiveTiming`.

## Out of scope

GPU occupancy, holder lists, digest computation, derivation replay, tensor storage, slice extraction, and safety certification. Neighbor jobs named in the README are `determinism-cert` and `occupancy-snap`. This crate is the evidence-class gate.

## Does not prove

A passing test is not a proof, a safety claim, or a rate. `Ok(())` on `Claim::Rate` does not prove the device was free. `Ok(())` on `Claim::Derivation` does not prove the replay was honest. `Ok(())` on `Claim::Observation` does not upgrade that observation into a rate, a tensor, or a safety statement.
