+++
id = "01MAM4AT1T8BB4JVTPJHY8JR1F"
title = "quartzite case Q07011 fact_bool_spelling: minimal workspace case, qz driver"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAMPW4SYD74S6S9W6DPSZ"
reporter = "logandapp"
created = "2026-12-24T13:37:30Z"
updated = "2026-12-25T06:49:15Z"
scope = ["conformance/quartzite/Q07011_fact_bool_spelling/accept/lithos.toml", "conformance/quartzite/Q07011_fact_bool_spelling/accept/pkgs/lib.arm/cortex_m4.qzp", "conformance/quartzite/Q07011_fact_bool_spelling/accept/pkgs/lib.arm/lithos.toml", "conformance/quartzite/Q07011_fact_bool_spelling/accept/pkgs/lib.arm/nvic.qzp", "conformance/quartzite/Q07011_fact_bool_spelling/accept/pkgs/lib.arm/scb.qzp", "conformance/quartzite/Q07011_fact_bool_spelling/accept/pkgs/lib.st/lithos.toml", "conformance/quartzite/Q07011_fact_bool_spelling/accept/pkgs/lib.st/stm32g474.qzf", "conformance/quartzite/Q07011_fact_bool_spelling/accept/src/main.qz", "conformance/quartzite/Q07011_fact_bool_spelling/card.md", "conformance/quartzite/Q07011_fact_bool_spelling/expect.toml", "conformance/quartzite/Q07011_fact_bool_spelling/refuse/lithos.toml", "conformance/quartzite/Q07011_fact_bool_spelling/refuse/pkgs/lib.arm/cortex_m4.qzp", "conformance/quartzite/Q07011_fact_bool_spelling/refuse/pkgs/lib.arm/lithos.toml", "conformance/quartzite/Q07011_fact_bool_spelling/refuse/pkgs/lib.arm/nvic.qzp", "conformance/quartzite/Q07011_fact_bool_spelling/refuse/pkgs/lib.arm/scb.qzp", "conformance/quartzite/Q07011_fact_bool_spelling/refuse/pkgs/lib.st/lithos.toml", "conformance/quartzite/Q07011_fact_bool_spelling/refuse/pkgs/lib.st/stm32g474.qzf", "conformance/quartzite/Q07011_fact_bool_spelling/refuse/src/main.qz", "conformance/quartzite/_pending/Q07011_fact_bool_spelling/accept/pkgs/lib.st/stm32g474.qzf", "conformance/quartzite/_pending/Q07011_fact_bool_spelling/card.md", "conformance/quartzite/_pending/Q07011_fact_bool_spelling/expect.toml", "conformance/quartzite/_pending/Q07011_fact_bool_spelling/refuse/pkgs/lib.st/stm32g474.qzf", "crates/quartzite/quartzite-corpus/tests/pending_q07011.rs", "crates/quartzite/qz/tests/fact_case.rs", "design/caps/lithos.grmb"]

[[acceptance]]
text = "The case Q07011 fact_bool_spelling leaves _pending with a minimal workspace (src/ beside pkgs/) on each side, and a qz test refuses the refuse side at the printed position and accepts the accept side without Q07011"
bound = true
+++

Move the pending case up now that qz check emits Q07011 on a minimal fact set; position is the one the reader prints.
