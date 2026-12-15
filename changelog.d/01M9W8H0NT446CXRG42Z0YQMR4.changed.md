W5: the adc2 continuous take and the channel reads of the converters.

`board.adc2.take(continuous, sample_time: 0.5us)` is a free-running converter: no trigger route
and no vector are held, overwrite on overrun is set, and the report states the age bound of a
read, `(k + 1) * t_conv - t_sample` for k channels. `adc.ch(n).sense(from: board.<chain>,
bandwidth:, alias_margin:)` reads a channel of a sense chain: the chain's converter and channel
must match (`Q03501 pin_role_unavailable`), a channel is read once (`Q43001
resource_taken_twice`), and startup programs each channel's sample time and the regular
sequence. A converter's startup is three functions so each frame stays inside one `sub sp`.
`adc2` and its `OVRMOD` field are added to the part facts. `qz check` of `bldc_esc` now stops at
the tim3 encoder count.
