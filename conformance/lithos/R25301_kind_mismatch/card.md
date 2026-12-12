R25301 kind_mismatch
same dimension, different kind (`N*m` with `J`), or unequal dimensions in a sum, a difference, a comparison or a store: every kind fixes its dimension, so a dimension mismatch is a missing row of the
fix: convert explicitly (`<expr>.as(<kind>)`) or change the declared kind
