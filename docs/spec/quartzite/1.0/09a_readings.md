# 9a. Readings: converters and sensors

Status: current | checked

A *reading* is a number from outside: the voltage of a battery, the rate of a gyro, the temperature of the air. This page says how a program gets one, from a converter of the chip or from a part on a bus, when it is new, and what is given when there is none.

## 9a.1 What you write and what you read

```quartzite
let adc1 = board.adc1.claim(min_sample_time: 0.5us);
let batt = adc1.ch(1).sense(from: board.batt);

task guard(batt: Sensor<auto>, low: Output) {
    match batt.read() {
        ok(v) => low.set(v.hi < 3300mV),
        _ => low.set(true),
    }
}

run guard(batt, board.low_led) every 1s budget 20us;
```

The commonest mistake is to take the call for the number:

```text
Q25802 fallible_used_as_plain: `batt.read()` can also be `none` or `Timeout`; here a plain number has to stand
  --> batt.qz:5:12
5 |     low.set(batt.read().hi < 3300mV);
  |             ^^^^^^^^^^^
  = note: say what happens then with `match`, or hand it on with `try`
```

## 9a.2 What a reading is

- **A reading is what the sensor measures, in its unit, with two ends:** the volts at the battery, not those at the pin. The true value at the moment of the sample lies from `v.lo` to `v.hi`, if each part keeps the numbers of its file. `v.nominal` is the middle between them.
- The ends come from the tolerances of all parts on the way, the leakage at the pin, the sample, the count itself, and **the error of the converter**, which the part file of the processor states in counts: `adc: { .., error: 7 }`. Without this number the row is open.
- A comparison names one end, around the whole side: `v.hi < 3300mV` says *surely below*, `v.lo < 3300mV` *perhaps below*, `(5V - v).hi < 2V` *surely*. `v < 3300mV` is `R25406 end_not_chosen`.
- A place that keeps the ends says so: `let v: mV<u16> +/- auto = try batt.read();`. Into a plain `mV<u16>` goes `v.nominal`; the reading itself is `R25401 uncertainty_dropped` there.
- **`read()` never gives an old value.** Two calls never give the same measurement. If there is no new one it is `none`; if the measurement went wrong it is an error. An encoder is the exception: it has a place at every moment, and `enc.read()` gives it (9c.4).
- **Every `read()` ends by itself,** so none needs a `within`. The report prints the longest time of each.
- A sensor belongs to one task. Others get its value through a `shared` object, with an `age` if it must not be too old (chapter 13).
- A converter channel, an encoder and a part on a bus are all a `Sensor<auto>` in the header of a task.

## 9a.3 Converters

`adc1.ch(1).sense(from: board.batt)` names a chain of the board file: the net at the pin, the divider or the amplifier in front of it, and the unit. An analog net alone gives the voltage at the pin. If the net belongs to another channel it is `Q07101 pin_use_missing`.

```quartzite
let adc1 = board.adc1.claim(min_sample_time: 0.5us, trigger: tim1.update);
let ia = adc1.ch(1).sense(from: board.i_a);
let ib = adc1.ch(2).sense(from: board.i_b);

let adc2 = board.adc2.claim(continuous, min_sample_time: 1us);
let knob = adc2.ch(3).share(from: board.knob);

adc1.eos -> run current(ia, ib, enc, pwm) deadline 40us budget 25us;
```

`min_sample_time:` is how long the converter is joined to the pin at least. It takes its next longer time: 0.5us become 24.5 clocks, 0.57us, at 42.5 MHz. One that is longer than its longest is `Q43018 sample_time_too_long`: `16us` is refused there, `14us` accepted. A pin behind a large resistance needs a long time, or a capacitor and then a pause between two samples. Both are a row of the board, `C53708`: 4.2V behind two times 1 Mohm and 100nF may be read every 20.7ms; `continuous`, with a second channel, would read them as 1.7V.

| In the claim | It converts | `read()` |
|---|---|---|
| nothing more | when it is read | begins the conversion and stays until it has ended: about 1us on an STM32G474, 104us on an ATmega. This is processor time of the task |
| `continuous` | all its channels in turn, without a pause | gives the newest result that has come since the last call. If none has, it stays for the next one, for one turn at most |
| `trigger: tim1.update` | all its channels once after each event, in the order of their `sense` lines | gives the results of this event, and only in the task that `adc1.eos` starts |

- `adc1.eos` starts the task when the last channel has been converted. A `read()` of such a channel in any other context is `Q31105 read_without_eos`: it could get one value from before an event and one from behind it.
- **That task ends before the next event.** From then on the converter writes over the results, and the timer takes over the duties. So its deadline is at most the time from the last result to the next event, at the fast end of the clock: 47.8us for two channels behind `at: 20kHz`. This is also its deadline when none is written; a longer one is `Q34504 deadline_exceeds_period`. Four channels with a sample of 5us leave 25.3us, so there `deadline 40us` is refused. **A late release of this task is a panic,** with `on .error -> count(..)` too: it would go on with the results of two events. There is no `on .late`. A late release is found at its end or at the next tick (14.4): until then one set of duties from mixed measurements can go out, and then the program panics.
- The first channel is sampled at the event, each other one a conversion later. The report prints each time. `offset:` is no key, `Q20327 arguments_mismatch`: a sample starts at its trigger.
- A conversion that does not end in its time is `error.Timeout`.
- A `continuous` converter that stood still in a sleep (10b.4) begins anew and throws away what it had.
- Several tasks may read one converter. A conversion is a section for all of them (12.3).
- **Where the pin stops and the world goes on, a reading is `none`.** The netlist says from which to which share of the reference the pin follows what is measured, and whether that can go on beyond (cuprite 3.4). An amplifier stops short of its supply, a divider on a plug can get more than the converter sees. A count that reaches such an end, by less than the error of the converter, is no value. A shunt of 1 mohm with a gain of 20 and an amplifier that stops 150mV before its supply gives values up to 77A, and for 192A `none`.
- At an end where the net cannot go on, such as 0V behind a divider to ground, each count is a value, and no end of a reading lies beyond it.
- The map of a chain may be a table, such as that of a thermistor. Then the reading is a temperature, and outside the table it is `none`.
- **`share(from: board.knob)` gives the voltage at the pin as a share of the reference,** 0% to 100%. For a potentiometer on the supply that is also the reference the error of the supply cancels out: in the middle 49.8% to 50.2%, where the volts would be good to 2 percent.

```quartzite
task dim(knob: Sensor<auto>, led: Pwm) {
    match knob.read() {
        ok(v) => { led.duty(v.nominal.to(Duty, .round)) commit at tim2.update; },
        _ => { led.duty(0%) commit at tim2.update; },
    }
}
```

On the RP2040 the converter runs at a rate and fills a ring (chapter 7b):

```quartzite
let adc = board.adc.claim(rate: 10kHz, inputs: [board.ain0, board.ain1, board.ain2]);
adc.data -> samples: ring<u16, 192>;
samples.part -> run show(samples, board.ain0) budget 1ms;
```

- `rate:` counts for each input; here 30,000 samples a second. The places of the ring follow the inputs in turn, and each part begins with the first one. A part that cannot hold all of them equally often is `Q31301 stream_element_layout_mismatch`: `ring<u16, 64>` is refused, `ring<u16, 192>` accepted.
- A chain may be handed to a task: with `knob: Chain` in its header `knob.value(count)` gives the reading for a count of the ring, or `none` as above.
- If the converter loses a sample, the places tell the inputs no longer apart. That is a panic at the arrow.
- A sample in which this converter found an error of its own has its highest bit set, and `knob.value(count)` gives `none` for it.

## 9a.4 Parts on a bus

```quartzite
let i2c1 = board.i2c1.claim(speed: 400kHz);
let air = board.air.claim(mode: .precise);
let gyro = board.imu.claim(sck: 8MHz, mode: .rate_1khz);

board.imu_int.rising -> run rate_loop(gyro, pwm) deadline 500us budget 200us
    on .error -> count(lost, consecutive: 5, then: panic);
```

The board file says which part it is, on which bus, with which address or select line. The part file says how the part is started, read and converted (16.6). The program claims it by its name on the board.

- A part with several modes needs one: `Q27209 part_mode_missing` lists them, an unknown one is `Q27212 part_mode_unknown`. What the bus wants to know stands on pages 9b and 9d.
- **The start brings every part up** (15.2): it gives the part the time that it needs after power comes, resets it, reads its identity, writes its mode, and reads back what it wrote. Several parts wait side by side.
- **A part that fails there does not stop the program.** Each `read()` gives `error.NoDevice` until a task has called `gyro.start()`, which does the same steps again and can fail like them.
- `m.rate.x` is a field of the reading as the part file names it, with its unit and its ends. A field without a map is a plain number.
- `air` takes a command and answers 9ms later. `air.read()` gives the command, waits as long as the part file says, and fetches the answer. Meanwhile the bus is free.
- A pin by which a part says that it has something new starts the task that reads it. It needs no `every >=`, because the part file has its highest rate (10.5).
- A task with a period that is shorter than that of the part is `Q34809 sensor_rate_below_reader`, for `none` would be its usual answer. Both count with their tolerances: for a part with 1 kHz +/- 10% `every 1ms` is refused, `every 2ms` accepted, which skips measurements.

| `read()` gives | when |
|---|---|
| `none` | the part has nothing new |
| `error.NoDevice` | the part did not start: no answer, the identity of another part, a register that does not keep what was written, or, at a `read()`, the register named by `recheck:` (16a.2) with another value than the start wrote: the part fell back into its reset mode |
| `error.Nack` | the part does not acknowledge (I2C) |
| `error.Bus` | a line is held low, or somebody else pulls at it (I2C, 9b.4) |
| `error.Timeout` | the transaction did not end in its time (I2C) |
| `error.Checksum` | the check byte does not fit |

None of these is repeated by the driver. The next `read()` begins from the start, whatever went wrong.

## 9a.5 What this rests on

- `ref/readings.py` is the reference for 9a.2 and 9a.3: the ends and the middle for a count, when it is `none`, which measurement a call gives, the time that a trigger leaves, what a late release does. `ref/readings.txt` has 377 questions. `ref/readings_attack.c` tries every corner of the ranges and runs the registers of the converter clock by clock. Both agree on 120,000 random questions, and each of 34 wrong versions was found.
- 20 million circuits out of parts inside their limits, with a converter that is off by up to 7 counts: no reading without the true value in it, and none of an amplifier that had stopped.
- Data sheets put the step to a count half a count in front of it or at it. So a count stands for all from half a count below to one above.
- The sample time of 9a.3 is chosen by the rule of 9.3, `ref/rates.py`; the errors of a transaction are those of `ref/i2c.py` (9b.4).
- That two calls never give one measurement: a conversion or a transaction belongs to the call that began it; with a trigger the event belongs to the one release that it starts; for `continuous` and for a part the flag of the new result is taken with the result.
- To check: RM0440, chapter ADC (the end of a sequence, the flag behind a read of the result); the data sheet of the RP2040, 4.9 (the order of the inputs behind an overrun, the mark of a wrong conversion, and its error, which has steps); the error of each converter in counts (DS12288, DS40002061).

Not claimed: anything about the time between two samples; that noise from outside stays inside the ends; that a part on SPI which comes off after the start is noticed: its bus has no answer, all ones or zeros can look like a reading, and only a check byte or the identity, which `gyro.start()` reads again, shows it.
