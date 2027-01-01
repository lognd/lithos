# 40.7 Discretization of a derived plant

Status: current

34.5 runs `(.. * plant * ..).to(z, 1kHz, .zoh)`. Four rules. (1) Residual per step: `x_{k+1} = Ad x_k + Bd u_k + w_k` with `|w_k| <= (int_0^T |e^(A s)| ds) * r` entrywise; 34.4 item 8 uses `w_k` as the disturbance (pendulum at 1 kHz, rounded up: `[4.384e-8 rad, 8.766e-5 rad/s]`; the integral with `r = 0.0876815` gives `[4.3833e-8, 8.7659e-5]`, and `T r = 8.76815e-5` (printed outward as 8.769e-5) would be a looser bound, not the integral). (2) Parameter correlation: Van Loan `expm` over `Affine` entries is nonlinear and falls to an interval hull (11.1), so z-domain certificates see independent intervals; the pack uses vertex enumeration (34.4 item 5) when the source count allows, else hull certificates, and prints which. (3) Intersample: `E` is checked against `box` shrunk per row by `T * sup |f_i(box)|`. (4) The input rows of `box` become half-spaces on `u = -K x` and on the delayed `u`.

