R25009 fixed_precision_lost
trunc between decimal scales is toward zero
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L584); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Accept: `.to(pct<u8>, .trunc)` of a 0.01% count `69.99%` gives `69`, the remainder dropped toward zero; the signed variant is not built, so no negative case. The word is built by N14-L497 (mid `decimal.rs` `Round::Trunc`), so the case is green once written as a run.
