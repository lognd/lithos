R00810 signature_invalid
a `measured` carry whose `signed_by` key is absent from the manifest, whose signature does not verify, whose ledger `appended_at` (for an imported report under a `labs` key, its covered `signed_at`) l
fix: re-derive the carry with the pinned toolchain (`lithos derive <carry>`, `lithos derive --relock <carry>` for a locked one); never edit a `.lart` file by hand
