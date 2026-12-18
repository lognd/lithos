R25001 narrowing_without_mode
shared pct initial value outside the interval
fix: write the accepted form stated in the card

Status: current. Stub: written before the check is built (decision N14-L585); the sources below are the case to turn into refuse/ and accept/ when the check lands.

Refuse: a shared object field `pct<u16, 0%..=100%>` with initial `120%`. Accept: `100%`.
