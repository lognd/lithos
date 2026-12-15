//! The fixture carry with the timer nets and bridge roles of a PWM program (quartzite 5.1a,
//! cuprite 7.12).

use regolith_carry::{Carry, SectionName, Value};

/// The nets added before and after `led` of `sensor_board` rev b, in key order: one bridge channel
/// behind gate nets, the second channel wired directly, and the third channel's main output.
const BEFORE: &str = "g_h: { members: [{ pin: q1.g }], type: push_pull }, \
    g_l: { members: [{ pin: q2.g }], type: push_pull }";
const AFTER: &str = "other: { members: [{ pin: r1.p1 }], type: push_pull }, \
    pwm_h: { members: [{ as: tim1.ch1, pin: u2.pa8 }], type: push_pull }, \
    pwm_l: { members: [{ as: tim1.ch1n, pin: u2.pb13 }], type: push_pull }, \
    three: { members: [{ as: tim1.ch3, pin: u2.pa10 }], type: push_pull }, \
    two: { members: [{ as: tim1.ch2, pin: u2.pa9 }], type: push_pull }, \
    two_n: { members: [{ as: tim1.ch2n, pin: u2.pb14 }], type: push_pull }";

const ROLES: &str =
    "{ br: { gate_hi[0]: [g_h], gate_lo[0]: [g_l], pwm_hi[0]: pwm_h, pwm_lo[0]: pwm_l } }";

/// The `nets:` map of `text` with the timer nets around it, in key order.
fn nets_with_pwm(text: &str) -> String {
    let nets = text
        .lines()
        .find_map(|l| l.strip_prefix("nets: "))
        .expect("a nets line");
    let led = nets
        .trim()
        .strip_prefix('{')
        .and_then(|n| n.strip_suffix('}'))
        .expect("a map")
        .trim();
    format!("{{ {BEFORE}, {led}, {AFTER} }}")
}

/// The sense chain `i_a`, as `cup check` writes it: it ends at `adc1.ch(1)`.
const SENSE: &str = "{ i_a: { adc: { block: adc1, channel: 1, net: so_a, pin: mcu.pa0 }, in_modes: [drive], plant: drive_a, quantity: Current, stages: { adc: { function: adc1.ch, parts: [mcu], pins: [mcu.pa0] } }, unchecked: [h1] } }";

/// `carry` with the PWM nets and roles, sealed again.
pub fn with_pwm(mut carry: Carry, text: &str) -> Carry {
    let nets = nets_with_pwm(text);
    let mut values = carry.values().expect("values").clone();
    values.insert("nets", Value::parse(&nets).expect("the nets"));
    values.insert("roles", Value::parse(ROLES).expect("the roles"));
    values.insert("sense_chain", Value::parse(SENSE).expect("the chains"));
    carry.set_section(SectionName::Values, Some(values));
    carry.seal();
    carry
}
