R10106 name_case_invalid
a declared value name that is not `[a-z][a-z0-9_]*`, a declared type name that is not capitalized or a registered builtin, or a name with a leading `_` (3. Syntax); not waivable
fix: write the token as lithos 3.2 states it: `<expected>` (only the bytes of the lexical table, lithos 3.2 Encoding; a literal brace in a string is `\{` or `\}`; no leading zero; one unit symbol or a bracketed compound; a value name in lower_snake case)
