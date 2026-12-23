R10201 syntax_unexpected
a state bracket (rule X9, quartzite) that is not a state set, at most one `->` with its states, and `, on <outcome> -> <states>` exits: a `[` after the type path with a space, an empty bracket, a state that is not capitalized, a second arrow, an exit with no outcome or arrow, `<..>` after the bracket, a state written inside `<..>`, `Dev @2[Open]` (3. Syntax, grammar section 5); not waivable
fix: write the bracket tight after the type, `Valve[Closed -> Open]`
