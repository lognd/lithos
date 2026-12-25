R10102 reserved_word_as_name
one of the 14 G words (`and`, `or`, `not`, `in`, `before`, `after`, `implies`, `true`, `false`, `none`, `auto`, `use`, `let`, `const`) in a name position (3. Syntax); also the five expression words `orelse`, `catch`, `try`, `else`, `within`; not waivable
fix: write the token as lithos 3.2 states it: `<expected>` (only the bytes of the lexical table, lithos 3.2 Encoding; a literal brace in a string is `\{` or `\}`; no leading zero; one unit symbol or a bracketed compound; a value name in lower_snake case)
