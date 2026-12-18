Q51012 reg_reset_unknown
a galena regmap register with no `=` is zero by declaration
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L570); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Positive case, no refusal: a galena-declared register with no `=` accepts `..reset` and fills 0.
