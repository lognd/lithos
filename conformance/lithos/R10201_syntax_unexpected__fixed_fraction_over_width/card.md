R10201 syntax_unexpected
a fixed<iW, frac: n> whose fraction is over the width (signed at most W-1, unsigned at most W); not waivable
fix: write at most `fixed<i16, frac: 15>`

Refuse: `fixed<i16, frac: 16>` at 1:9.
Accept: `fixed<u16, frac: 16>`.
