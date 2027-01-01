# 12.3 Parts on a bus

Status: current

A part on I2C or SPI is described once in a *part* profile (`bno055.qzf`), authored from its datasheet and shared across every board that mounts it (section 16.1):

```qzp
unit dps = deg/s;                                        // module unit alias (2.3), read by the unit check
part bno055 {
    bus i2c { addr: [0x28, 0x29], max: 400kHz, clock_stretch: <= 100us }
    bank via(PAGE_ID) entry unknown;                       // two register pages; a warm MCU reset does not reset the part
    identity CHIP_ID == 0xA0;
    reset via(pin: nrst, active: .low, pulse: 10us) settle 650ms;
    reset via(register: SYS_TRIGGER.RST_SYS) settle 650ms;
    config volatile; readback true;
    register PAGE_ID @ 0x07: u8 rw bank .all;
    register CHIP_ID @ 0x00: u8 ro = 0xA0 bank 0;
    layout Gyr: le { x: dps<fixed<i16, frac: 4>>, y: dps<fixed<i16, frac: 4>>, z: dps<fixed<i16, frac: 4>> }
    register GYR_DATA @ 0x14: Gyr ro burst bank 0;
    register TEMP @ 0x34: i8 ro bank 0;
    register OPR_MODE @ 0x3D: OprMode rw requires(settle(600ms, after: .write)) bank 0;   // vendor driver
    register SYS_TRIGGER @ 0x3F: SysTrigger wo bank 0;
    mode via(OPR_MODE) legal [.imu, .ndof, .amg];             // the program picks one; .config is the reset mode
    channel gyro: GYR_DATA as vec<dps<fixed<i16, frac: 4>>, 3> noise 0.1dps rate <= 100Hz ready(STATUS.GYR_RDY | pin.int) bandwidth 32Hz requires(OPR_MODE != .config);
    channel temp: TEMP as degC<i8> noise 1K requires(OPR_MODE != .config);
    erratum e1 { affects: rev(0x00..=0x03), summary: "..", workaround: "..", source: "BNO055 errata v1.1" }
}
```

Evidence for the example profile: the register addresses and the two-page split are checked against the Bosch BNO055 driver header (PAGE_ID 0x07, CHIP_ID 0x00, TEMP 0x34, OPR_MODE 0x3D, SYS_TRIGGER 0x3F, page 0 and page 1 register sets) [A]. The other profile facts (that `PAGE_ID` is reachable from both pages, the 650 ms settle after a reset, on which section 1's supervisor time, watchdog gap and startup time rest, and that the part does not update its output registers in its configuration mode) are example values [R]; a shipped `bno055.qzf` takes each from the datasheet as a bound [B], and `qz profile conform` checks it on the bench (section 31).

The mode-switch settle is 600 ms because the part vendor's own driver waits that long after leaving configuration mode: boschsensortec/BNO055_driver@6c5d87b771b1a002518ef82231608dcab0d75d30 (repository HEAD, read as text) has `bno055.h:847` `#define BNO055_MODE_SWITCHING_DELAY (600)` and `:848` `BNO055_CONFIG_MODE_SWITCHING_DELAY ((u8)20)`, and `bno055.c:8346-8349` comments "Config mode to other operation mode switching required delay of 600ms" before waiting it. adafruit/Adafruit_BNO055@1b1af096747d74d7a7b79b751cd70eefeee5813e waits 30 ms in `setMode()` (`Adafruit_BNO055.cpp:171-175`) and, after the `SYS_TRIGGER` reset, 30 ms and then polls `CHIP_ID` until it reads 0xA0 (`:112-118`), with no fixed 650 ms. A community thread's quotation of the datasheet's mode table (7 ms out of configuration mode, 19 ms into it) gives 19 ms, which looks conservative; the vendor's code waits 30 times longer. The profile takes the vendor's value and section 1 pays for it (1.2): a profile settle is a bound, so where a source gives only a typical value the profile takes the largest value any source waits, and the 650 ms reset settle is taken the same way (Adafruit polls `CHIP_ID` instead, which the profile does not rely on).

