+++
id = "01MAP50GGEQQWMJ41E4MXW7JNM"
version = "0.2.0"
goal = "The motor: bldc_esc"
state = "open"
epics = ["01MAP50GPR9GBBZ5XYWP4NRJN8", "01MAP50HCDMMF7DDJH2P5WYPEB", "01MAP50JX8NDF89T86HA0VQRFW", "01MAP50MPGH63RHD98ZD5T1BZJ", "01MAP50P7JCC24TPS7VQ33F53G", "01MAP50S4WP16V81319S4K203Q", "01MAP50TPFHHTC5BTSQ0415F5M", "01MAP50XMHZJ690ARCEJF0NVG3", "01MAP512G9GY0775CGH6XEKDVG", "01MAP5WP3VV717KTNCEYG42HZ0"]
created = "2026-12-25T08:27:50Z"
updated = "2026-12-25T08:43:14Z"

[[criteria]]
text = "the motor program and its board check with no open row that no waiver names"
bound = false

[[criteria]]
text = "the motor turns in a test, and every claim of the board has a test that can fail"
bound = false

[[criteria]]
text = "the release command makes a folder that is the same on a second run"
bound = false
+++
