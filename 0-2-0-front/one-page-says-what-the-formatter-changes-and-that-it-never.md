+++
id = "01MAP51M3S49H4P42716N945ZK"
title = "One page says what the formatter changes and that it never changes a word"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:27Z"
updated = "2026-12-25T08:28:27Z"
idempotency_key = "plan-1-0-F-133"
aliases = ["plan F-133"]
labels = ["1.0", "area-f"]
scope = ["docs/spec/lithos/03_syntax/3_2_lexical_grammar.md", "docs/spec/quartzite/01_core_language", "docs/spec/lithos/10_tools/10_1_lithos_cli.md"]

[[acceptance]]
text = "Lithos 3.2 lists each change with one example, says that no spelling is ever replaced (a fix of a message is applied by the editor or by hand) and that a line is never broken for its length; the sentence of 2.6 on applied fixes is gone. A test runs the formatter on each example."
bound = false
+++

Part of: The formatter gives each file its one layout and never changes a word.

Rules: lithos 3.2, 10.1; quartzite 2.6.

Red test: regolith-syntax::fmt::the_examples_of_the_page_hold.

Rulings: F-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

2.6 says that the formatter applies spelling fixes, 3.2 that it is a function of the tree alone: one of the two has to go.
