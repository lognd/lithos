# 16.3 The netlist and electrical checks

Status: current

Since 1.0: [3. What a program knows of its board](../../../cuprite/1.0/03_netlist.md) goes before this text.

The board netlist is written in cuprite's net grammar and elaborated by cuprite into the `board_netlist` carry ([cuprite](../../../cuprite/)); its value forms, slots, net types and import rules are cuprite's. A fragment, as the checks below read it:

```cuprite
net sda1: open_drain { u2.pb9 as i2c1.sda, u3.sda, r_sda.p2 }        // r_sda: 2.2kohm +/- 1% to v3v3
net imu_nrst: push_pull { u2.pb7 as gpio.out active_low, u3.nreset, r_rst.p2 }
net led: push_pull { u2.pa5 as gpio.out, r_led.p1, r_ledpd.p1 } safe(off: low);   // r_ledpd: 100kohm to gnd
net temp_in: analog { u2.pa1 as adc1.in2, r_th.p2, c_t.p1 }
net batt_div: analog { u2.pa0 as adc1.in1, r_bt.p2, r_bb.p1, c_bat.p1 }
parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }
unused { u3.int }: nc;
```

The program reads members through the carry (`board.led`, `board.batt_div.ratio`). A derived value is one affine form over the parts it names: `board.batt_div.ratio` is `r_bb / (r_bt + r_bb)` with each resistor entering once, so the two appearances of `r_bb` cancel correctly (section 1).

Electrical checks split by the fact they protect (CANON K3, code-owner rule).

**Board checks are cuprite's.** A check whose inputs are the netlist and the part facets alone is a cuprite ERC row, run at cuprite build over the whole case space (power mode x rail state x corner); a refuted row fails that build, so a program only ever reads a board whose rows hold or carry their `unproved: <what>` status. Quartzite does not repeat them:

| Check | Cuprite row |
| --- | --- |
| every pin connected or covered by an `unused` line (`unused { .. }: nc;` for a pin left open) | E1 `C50101 unconnected_pin` |
| two push-pull drivers on one net; an open-drain net with zero or two pull paths | E3 `C50301 driver_contention`, `C50302 pull_wrong` |
| a net above a pin's operating or `abs_max` voltage (a 5 V net on a pin that is not 5 V tolerant; over-voltage into an ADC input) | E5 `C50501 pin_voltage` |
| LED, pin, port and package current against the ratings | E6 `C50601 current_rating` |
| driver output levels against receiver thresholds, an MCU output into a part input of lower `io_voltage` included; a FET gate's receiver threshold is the voltage its `rds_on` is rated at, not `Vth` | E8 `C50801 logic_level` |
| a check needing a parasitic the board does not declare: the dependent claim is `unproved: missing_fact`, never skipped | E9 `C50901 missing_parasitic` |
| I2C address collision on one bus, from strap nets | E10 `C51001 bus_conflict` |
| gate-net ringing, rail droop and settle on a load step, regulator stability | cuprite network and rail claims (PDN analysis is a later cuprite tier) |

The quartzite codes these checks carried are retired and never reused; s32 and the code registry list each with its successor row (N14-Q149): `Q03502 elec_push_pull_contention`, `Q03503 elec_open_drain_no_pull_up`, `Q03506 elec_net_over_pin_voltage`, `Q03507 elec_output_over_input_voltage`, `Q03508 elec_led_pin_current_exceeded`, `Q03509 elec_led_if_max_exceeded`, `Q03510 elec_port_current_exceeded`, `Q03515 elec_i2c_address_collision`, `Q03520 elec_adc_input_overvoltage`, `Q03521 elec_gate_drive_below_rating`, `Q03522 elec_gate_ringing`, `Q03523 elec_dead_time_below_switching`, `Q03524 elec_rail_droop`, `Q03525 elec_ldo_stability`, `Q03527 elec_rail_settle`, `Q07107 fact_fet_rds_on_rating_missing`, `Q07212 decision_net_parasitics_missing`. The controller dead time of a bridge is not a netlist check: it is the cuprite-derived `dead_time` row the K6a commit owner proves (CANON K6b; refuted `C53703 dead_time_short`, absent `C53722 dead_time_unproved`), with the dead time solved by the PWM channel claim (s05).

**Firmware checks are quartzite's.** A check whose input includes a choice the program makes (a pin mode, an internal pull, a bus speed, an SPI clock and edge pair, a read) runs at quartzite stage 0 over the carry, the part facets and the program, unless noted:

- An internal pull-up and pull-down both enabled on one pin (`Q03504 elec_pull_up_and_down`); an internal pull enabled on a net that already has an external one, or whose combined pull exceeds a part's sink spec (`Q03505 elec_internal_pull_redundant`, always).
- SPI fit at the configuration the program chooses (12.4): the `(idle, sample)` pair producible by the master (`Q03511 elec_spi_mode_unproducible`), the chosen clock against every slave's `max` (`Q03512 elec_spi_clock_above_max`), CS polarity against the net's declared polarity (`Q03513 elec_spi_cs_polarity_mismatch`), setup and hold at the slave (`Q03514 elec_setup_violation`, `Q03526 elec_hold_violation`, 16.4).
- I2C fit at the speed the claim chooses: the speed grade against every part's `max` (`Q03516 elec_i2c_speed_above_part_max`), rise time at that speed (`Q03517 elec_bus_rise_time`, 16.4). Cuprite's E10 checks rise time at the mode the board declares; quartzite checks it at the speed the program runs, so a board fit for 100 kHz refuses a 400 kHz claim.
- A digital output configured on an analog net (`Q03518 elec_analog_net_digital_output`); a digital input buffer left on for an analog net (`Q03519 elec_analog_net_digital_buffer_on`): the pin mode is chosen from the net, not the program.
- A digital input on a net whose voltage interval reaches into the pin's `[Vil max, Vih min]` band reads three-valued (`.inside`), and a read with no arm for `.inside` is `Q03528 elec_digital_read_in_threshold_band: btn_sense: net 1.2V..1.9V overlaps Vil 0.99V..Vih 2.31V; the read can be either level; handle .inside or move the threshold` (the same shape as `R25406 end_not_chosen`).
- Configuring as an output a pin that the board lists in `unused { .. }: nc;` or covers only by an `unused <part>:` line is `Q03529 elec_output_on_undeclared_pin: pb3 is configured as output and the board lists it as unused; declare its net in the board or stop driving it` (B16.7).
