R10105 literal_prefix_case_confusable
two literals in one file that differ only in the case of a prefix (`1mV`, `1MV`) (3. Syntax); not waivable
fix: write the token as lithos 3.2 states it: `<expected>` (only the bytes of the lexical table, lithos 3.2 Encoding; a literal brace in a string is `\{` or `\}`; no leading zero; one unit symbol or a bracketed compound; a value name in lower_snake case)
