Status: current

Rule: An `Obligation@1` row with no `proved` or `refuted(..)` proof from its prover is refused at the ledger join under the owning product's code (CANON K3).

Refused, `C53808 panic_path_unproved`: `proofs = []` (carries/carries.toml)

Fix: `proofs = [{ id = "quartzite:t.current.proof.panic_path.hard_fault", proves = "cuprite:t.hard_fault", outcome = "proved" }]` (carries/carries.toml)
