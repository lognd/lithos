# 1.1 What tier v0.5 adds

Status: current

The sample integrates the IMU's gyro into a shared attitude. It needs the Lie-group kernel (14.3) and a bound on float error carried across releases, so it is a v0.5 program (0.5). Its spelling, not checked in 1.2:

```quartzite
shared att_q: rot3<f32, repr: quat> = rot3.identity on .fault -> init;
task attitude(imu: Sensor<auto>, q: shared rot3<f32, repr: quat>) {
    let w = imu.gyro.read() catch return;                      // (vec<dps<fixed<i16, frac: 4>>, 3> +/- e)!(BusError | Stale)
    let dw = (w * period).to(so3<f32>, .round);                // `period` is the run line's `every` (20.1)
    lock q { q = (q + dw).renormalize(); }                     // rot3 + so3: right-plus
}
run attitude(imu, att_q) every 10ms budget 400us frame 256B on .fault -> restart(max: 3, within: 10s, then: panic);
```

`imu` then has two readers and becomes one task reading both channels or a `std.publish` row (12.5). Under the store rules the store into `q` accumulates `dw`'s bound every release; without an inductive error bound across releases the engine reports `unknown`, which is why this half is v0.5.

