# claim-kind

Admit a claim only when the evidence class can support that claim.

A contended timing may be kept as an observation. It is not a rate. A hash match is a derivation record. Replay is still required before this crate admits a derivation claim. A slice view is not the tensor. This crate issues no safety claim.

`determinism-cert` checks cross-device consistency. `occupancy-snap` refuses a rate while GPU holders remain. This crate is the evidence-class gate those two do not own.

```rust
use claim_kind::{admit, Claim, Evidence};

admit(Claim::Observation, &[Evidence::ContendedTiming]).unwrap();
assert!(admit(Claim::Rate, &[Evidence::ContendedTiming]).is_err());
```
