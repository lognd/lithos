### Q19902 lint_naming
Status: current

Rule: naming convention (quartzite 2.1, 2.6). Layer: quartzite stage 1 (CST/AST).

Stub (ticket ~C2NSS8F; was a full case): the refusing source `fn ReadRaw(v: u8) -> u8 { v }` is the kernel's `R10106 name_case_invalid` (lithos 3.2 Identifiers: "case is checked per position"), which `tools/grammar` raises first, so the source never reaches this lint. Every name that breaks the convention of quartzite 2.1 by its first letter is that kernel code; what the lint alone refuses (a type name that is `[A-Z][A-Za-z0-9]*` but not UpperCamel, a value name that is `[a-z][a-z0-9_]*` but not snake_case) is not defined by 2.1, so no refusing source can be chosen from the spec. Reported to the 2.1 owner.
