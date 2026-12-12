### 12.5 Sharing a sensor

One task owns the sensor and publishes its latest reading into a `shared`; it is an ordinary run line:

```quartzite
shared batt_readings: mV<u16> +/- auto = 0mV;
run std.publish(batt, batt_readings, wait: 2ms) every 100ms deadline 100ms budget 50us;
```

`std.publish` is the std task `task publish<Q>(s: Sensor<Q>, out: shared Q, wait: Duration) { let r = s.read() within wait orelse return; out.write(r); }`: a row of the RTA like any other, with its budget written (rule 15: a context is parameters plus schedule plus budget; G8 reads a written row, not a generated one), and a late or failed read keeps the last value and is listed as a discarding handler (G11). Consumers take `batt_readings: shared mV<u16> +/- auto`; the rely (section 30) is explicit. The 50 us is an example budget (one conversion start, a lock and a store; the conversion itself suspends). A declaration keyword `mux batt_readings: shared T from batt every 100ms`, which would generate the same task at the lowest priority with no written budget, is `Q20307 spelling_sensor_shared_mux`, and the fix-it writes the two lines above with `budget` left for the author.

**`Latest<T>`, the latest-value parameter.** A task parameter `x: Latest<T>` is the std spelling of a read-only view of a `shared` object of type `?T` declared with the initializer `none` (`shared cmd: ?DriveCmd = none;`); the run line binds that object (`run bus(cmd) every 1ms ..`), and the contexts that write it are ordinary `shared` writers under 21.1. `x.get()` is `x.read()` (a lock around a copy, 21.1) and returns `none` until the first write, so `let c = cmd.get() orelse return;` ends a release that has nothing to act on. The view has no `write`, so the reading context cannot write the object; its age (21.5), ceiling and rely are those of the `shared` object. `Latest` adds no keyword and no code: it is the shape `std.publish` above produces when the published value is optional.

