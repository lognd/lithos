# 26. Security

Status: current

- `Untrusted<T>` for anything from outside (`Q28501 untrusted_used_unparsed`): `parse` yields `Unverified<T>`; `verify(sig, key)` yields `T` (`Q48509 unverified_used`). `inside syscall` fn parameters are untrusted and the function is `no_trap`; `UserSlice<T>` reads are untrusted on every access (TOCTOU is a type: a validated value is a copy, section 4.2). [I-75]
- `secret T`: no branch, index, `==`, trap or division on it; only profile constant-time operations (`Q48501 secret_branch`, `Q48502 secret_index`, `Q48503 secret_equality`, `Q48504 secret_trap`, `Q48505 secret_division` and `Q48506 secret_non_ct_op`); no copy out of secret storage (`Q48508 secret_copied_out`); `ct_eq ct_select declassify`; wiped on scope exit by a store the optimizer cannot remove (the emitter marks it; the binary verifier checks it is present); `#[place(secret)]` wiped by startup and `on_panic`. Source discipline plus a post-link checker; the report says so. [I-76, I-77]
- `hbool` (wide-distance encoding) and `hardened if` only on `hbool` (`Q28502 hardened_if_on_bool`); `debug_lock` exact-match decode; `load_secret` dominated by `DebugLocked` (`Q48507 secret_load_not_debug_locked`).
- Hardening: inserted after optimization (LIR), laundered through opaque asm at emission, verified on the binary (N independent checks, K instructions apart). A property the optimizer may destroy is inserted after it, made opaque to it, and verified on the binary.
- A string or byte literal in a `secret` position is `Q28503 secret_literal_in_source`: `secret literal in source; load from a provisioned slot`. [I-79]
- Debug access policy (`fuses`, `APPROTECT`, readout protection) is declared in the program (16.1; a `fixed` record taken `from fuses` holds only unlocked values, `Q52003 lock_in_image`) and the release variant requires it to be declared (`Q08102 release_debug_policy_missing`). [I-74]

**B26.1 -- the kernel indexed by a client number.** oxidecomputer/hubris@88617a27 (2024), @6c7fed96. [I-24, I-56]

Rust: `let reg = &NVIC.iser[irq as usize / 32];   // irq from the client`
Quartzite:
```quartzite
fn irq_control(irq: Untrusted<u16>) -> void!UsageError inside syscall {
    let irq = irq.parse(int<0..=nvic.max_irq>) catch return error.UsageError;
    nvic.iser[irq / 32].set(irq % 32);
}
```
Why: the unchecked spelling does not exist inside a `inside syscall` fn.

**B26.2 -- `memcmp` on the MAC.** [I-76] Coda Hale, "A lesson in timing attacks".

C: `if (memcmp(mac, expected, 16) == 0) accept();   // early exit leaks the matching prefix length`
Quartzite, naive: `if mac == expected { accept(); }` with `expected: secret [16]u8` -- `Q48503 secret_equality`: `'==' on secret; use ct_eq`.
Quartzite, correct: `if ct_eq(mac, expected) { accept(); }` -- and the binary verifier checks the emitted compare is the profile's constant-time sequence.
Why: the insecure spelling is refused and the secure one is verified where the optimizer could have undone it.

Conformance cases for every code this section emits are in [cards/CARDS.md](../cards/CARDS.md).
