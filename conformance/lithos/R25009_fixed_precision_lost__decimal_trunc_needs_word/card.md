R25009 fixed_precision_lost
a decimal coarsening conversion needs a rounding word
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L584); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: a `.to` between decimal scales that coarsens and names no rounding word; the message offers `.trunc`. Accept: the same `.to(.., .trunc)`.
