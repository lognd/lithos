# 34.4 Certificates

Status: current

Every certificate is a regolith `lti` checker function returning a status (27.4), used from a `require` claim. Ordered by cost; the checker picks the cheapest that is exact for the input's structure and says which it used. Items 1-4, 6, 7 and 9 are total (U and T) and run inline (v0). Items 5, 8 and 10 rest on a float solve for `P`: the solve is a producer whose `P` enters as a `derived` carry (34.0; v0.5), and the check that follows it (the outward-rounded Cholesky, the closed-form `c`, the interval residual) is total and runs inline on every build, so a stale or edited `P` is refuted, never trusted:

1. **Degree and properness invariance**: the leading coefficient interval excludes zero over the tolerance box (precondition of everything below). Exact.
2. **Order-2 discrete stability**: the Jury triangle is convex in `(a1, a2)`, so a coefficient box is stable iff its four vertices are. Exact.
3. **Continuous stability with independent coefficient intervals**: Routh on the four Kharitonov polynomials. Exact for independent intervals, conservative when coefficients share parameters.
4. **Continuous or discrete stability with affine coefficients**: the Edge Theorem (Bartlett, Hollot, Huang): Routh or Jury on every exposed edge of the polytope. Exact for affine dependence; exponential in the parameter count, so the checker refuses above a declared parameter count and falls to 5 (v0.5) or 6. **Kharitonov does not transfer to the `z` domain** (a bilinear map turns an interval family into an affine one); the checker never applies it there.
5. **Quadratic stability over vertices** (Boyd et al.): one `P > 0` with the Lyapunov inequality at every vertex matrix, solved in float by the producer, then **verified** inline by an exact or outward-rounded Cholesky of `P` and of the residual. Sufficient only; parameter-dependent Lyapunov functions are a later checker behind the same signature.
6. **Cheap spectral bounds**: interval Gershgorin, `rho(|A|) < 1`. Sufficient, linear cost, the fallback for large systems.
7. **Delay and jitter robustness**: small-gain with `|T(jw)| * min(w tau, 2) < 1` over a frequency grid with interval evaluation, `tau` from the budget and the RTA. Sound and conservative.
8. **Invariant set**: the largest ellipsoid `x'Px <= c` inside the half-spaces of actuator saturation, sensor range (`rails`), the linearization domain and state limits (`c = min_i b_i^2 / (a_i' P^-1 a_i)`, closed form), with robust positive invariance under the declared disturbance, the sensor reading's bound (10.1), quantization and the linearization residual as bounded inputs (S-procedure). Returns the set and the binding constraint. Polyhedral maximal admissible sets (Gilbert and Tan) are a later LP-backed checker.
9. **Sampling-zero warning**: relative degree >= 3 under `.zoh` with the design cancelling or inverting plant zeros: the discretized zeros are enclosed and any unstable one is reported.
10. **Lyapunov solve verification**: every Bartels-Stewart or Schur solve is followed by an interval residual check, so no certificate rests on float alone (Rump's verified-computation pattern).

Statuses are `proved | proved_under([..]) | unknown | refuted(vertex, witness) | bounded(n)`; a claim whose certificate returns `refuted(..)` is `Q26201 require_refuted`, and one that returns `unknown` is a ledger row `unproved: <certificate>`. The report prints `P`, `c`, the active constraint, margins with and without delay, and which certificate was used.
