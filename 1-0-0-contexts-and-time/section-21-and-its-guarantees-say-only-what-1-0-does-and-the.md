+++
id = "01MAP55KANT85ZNPRX9Y95D7VJ"
title = "Section 21 and its guarantees say only what 1.0 does, and the rest stands on the page Later"
type = "docs"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54WWTRTK8JPKQN9NK9TKM"
reporter = "logandapp"
created = "2026-12-25T08:30:37Z"
updated = "2026-12-25T08:30:37Z"
idempotency_key = "plan-1-0-C-164"
aliases = ["plan C-164"]
labels = ["1.0", "area-c"]
scope = ["docs/spec/quartzite/04_execution_model/s21_*/**", "docs/spec/quartzite/07_systems_and_kernel/s39_*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZK3VF9PBHGZVWT4XJR5W"

[[links]]
kind = "blocked-by"
target = "01MAP4ZRD098XXANFSA424Q9WX"

[[links]]
kind = "blocked-by"
target = "01MAP52HYFE7JDCZC9J63MJWG3"

[[links]]
kind = "blocked-by"
target = "01MAP52N77BMQ8JZVRRZGTS8P5"

[[links]]
kind = "blocked-by"
target = "01MAP52Q7Q2KRPAV1QTYHGR82X"

[[acceptance]]
text = "Section 21 holds the two rules about waits, one table of watchdog rules and the age check; the liveness check C1, `sleep_until`, `atomic` and several cores stand on the page Later. The rows of G5, G9, G10 and G13 name the job that attacks each."
bound = false
+++

Part of: Sections 20 to 22 and the cases of this area say what 1.0 does and nothing else.

Rules: 21; 39.2.

Red test: none: tools/gates.py and the job that checks every example of a page.

The lead designer gives the new wording of G5 and G13 with the answer on waits. 21.3 and 21.3a are written already; leave them.
