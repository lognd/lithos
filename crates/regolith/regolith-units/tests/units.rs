//! IC-UNITS: dimensions, the unit table, prefixes, affine temperature, kinds (lithos 4.3, CANON K22).

use regolith_num::Exact;
use regolith_units::{Base, Dim, Op, Quantity, UnitError, UnitTable};

fn d(s: &str) -> Exact {
    Exact::from_decimal(s).unwrap()
}

fn table() -> UnitTable {
    UnitTable::core().unwrap()
}

fn q(t: &UnitTable, mag: &str, unit: &str) -> Quantity {
    Quantity::new(d(mag), t.parse_unit(unit).unwrap())
}

fn conv(t: &UnitTable, mag: &str, from: &str, to: &str) -> Result<Exact, UnitError> {
    t.convert(&q(t, mag, from), &t.parse_unit(to).unwrap())
        .map(|x| x.mag().clone())
}

#[test]
fn every_registry_symbol_resolves() {
    let t = table();
    let tsv = include_str!("../../../../docs/spec/lithos/registry/units.tsv");
    let mut n = 0;
    for line in tsv.lines().skip(1) {
        let sym = line.split('\t').next().unwrap();
        assert!(
            t.parse_unit(sym).is_ok(),
            "registry symbol {sym:?} missing from units.toml"
        );
        n += 1;
    }
    assert!(n >= 80);
}

#[test]
fn provenance_line() {
    assert!(
        UnitTable::CORE_TOML
            .lines()
            .any(|l| l.contains("seeded_from"))
    );
}

#[test]
fn m_is_metre_never_minute() {
    let t = table();
    let m = t.parse_unit("m").unwrap();
    assert_eq!(m.dim(), Dim::base(Base::M));
    assert_eq!(m.scale(), &Exact::one());
    assert_eq!(conv(&t, "1", "min", "s").unwrap(), d("60"));
    assert_eq!(conv(&t, "1", "d", "s").unwrap(), d("86400"));
    assert_eq!(conv(&t, "1", "h", "min").unwrap(), d("60"));
}

#[test]
fn prefixes_are_case_sensitive() {
    let t = table();
    assert_eq!(conv(&t, "1", "mohm", "ohm").unwrap(), d("0.001"));
    assert_eq!(conv(&t, "1", "Mohm", "ohm").unwrap(), d("1000000"));
    assert_eq!(conv(&t, "1", "mV", "V").unwrap(), d("0.001"));
    assert_eq!(conv(&t, "1", "MV", "V").unwrap(), d("1000000"));
    assert_eq!(conv(&t, "1", "kg", "g").unwrap(), d("1000"));
    assert_eq!(conv(&t, "1", "mm", "m").unwrap(), d("0.001"));
    assert_eq!(conv(&t, "1", "um", "m").unwrap(), d("0.000001"));
    assert_eq!(conv(&t, "1", "KiB", "bit").unwrap(), d("8192"));
    assert_eq!(conv(&t, "1", "kB", "B").unwrap(), d("1000"));
    assert_eq!(
        t.parse_unit("MOHM").unwrap_err().code(),
        "R25313 unit_unknown"
    );
    assert_eq!(
        t.parse_unit("furlong").unwrap_err().code(),
        "R25313 unit_unknown"
    );
}

#[test]
fn no_centi_deci_deca_hecto() {
    let t = table();
    for s in ["cs", "dm", "dam", "hm", "cg"] {
        assert_eq!(
            t.parse_unit(s).unwrap_err().code(),
            "R25313 unit_unknown",
            "{s}"
        );
    }
    assert_eq!(conv(&t, "1", "cm", "m").unwrap(), d("0.01"));
    // Binary prefixes only on bit and B.
    assert_eq!(
        t.parse_unit("Kim").unwrap_err().code(),
        "R25313 unit_unknown"
    );
    // No prefix on a `none` symbol.
    assert_eq!(
        t.parse_unit("kpsi").unwrap_err().code(),
        "R25313 unit_unknown"
    );
}

#[test]
fn whole_symbol_shadows_prefix_split() {
    let t = table();
    // min is a minute, not milli-inch; cd is candela, not centi-day; dB is decibel.
    assert_eq!(t.parse_unit("min").unwrap().dim(), Dim::base(Base::S));
    assert_eq!(t.parse_unit("cd").unwrap().dim(), Dim::base(Base::Cd));
    assert_eq!(t.parse_unit("mil").unwrap().dim(), Dim::base(Base::M));
    // Nm^3 is one symbol; Nm alone is not a unit.
    assert!(t.parse_unit("Nm^3").is_ok());
    assert_eq!(
        t.parse_unit("Nm").unwrap_err().code(),
        "R25313 unit_unknown"
    );
}

#[test]
fn delta_marker_on_pressure() {
    let t = table();
    // kdPa is kilo-delta-pascal, never deci.
    assert_eq!(conv(&t, "1", "kdPa", "dPa").unwrap(), d("1000"));
    assert_eq!(conv(&t, "1", "dbar", "dPa").unwrap(), d("100000"));
    assert_ne!(
        t.parse_unit("dPa").unwrap().kind(),
        t.parse_unit("Pa").unwrap().kind()
    );
}

#[test]
fn compound_units() {
    let t = table();
    let n = t.parse_unit("N").unwrap();
    let kgms2 = t.parse_unit("kg*m/s^2").unwrap();
    assert_eq!(n.dim(), kgms2.dim());
    assert_eq!(
        t.parse_unit("V*A").unwrap().dim(),
        t.parse_unit("W").unwrap().dim()
    );
    assert_eq!(conv(&t, "3.3", "V/kohm", "mA").unwrap(), d("3.3"));
    assert_eq!(
        conv(&t, "1", "km/h", "m/s").unwrap(),
        Exact::ratio(5, 18).unwrap()
    );
    assert_eq!(conv(&t, "1", "kWh", "J").unwrap(), d("3600000"));
    assert_eq!(conv(&t, "1", "mm^2", "m^2").unwrap(), d("0.000001"));
    assert_eq!(conv(&t, "1", "1/ms", "Hz").unwrap(), d("1000"));
    assert_eq!(conv(&t, "2", "(m/s)/s", "m/s^2").unwrap(), d("2"));
    // Rational exponents: V/sqrt(Hz) is a dimension.
    assert!(t.parse_unit("m/m").unwrap().dim().is_dimensionless());
    assert!(!t.parse_unit("m").unwrap().dim().is_dimensionless());
    assert!(Dim::dimensionless().is_dimensionless());
    let vrthz = t.parse_unit("V/Hz^(1/2)").unwrap();
    let e = vrthz.dim().exponent(Base::S);
    assert_eq!(e, (-5, 2));
    assert_eq!(
        conv(&t, "1", "uV/Hz^(1/2)", "V/Hz^(1/2)").unwrap(),
        d("0.000001")
    );
    assert_eq!(
        conv(&t, "1", "V/MHz^(1/2)", "V/Hz^(1/2)").unwrap(),
        d("0.001")
    );
    // A fractional power of an irrational scale is not exact.
    assert!(t.parse_unit("kHz^(1/2)").is_err());
    for bad in ["", "m*", "/s", "m^", "m^(1/0)", "(m", "m)", "m**s", "m^x"] {
        assert!(t.parse_unit(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn imperial_units_exact() {
    let t = table();
    assert_eq!(conv(&t, "1", "in", "mm").unwrap(), d("25.4"));
    assert_eq!(conv(&t, "1", "ft", "in").unwrap(), d("12"));
    assert_eq!(conv(&t, "1000", "mil", "in").unwrap(), d("1"));
    assert_eq!(conv(&t, "1", "lb", "kg").unwrap(), d("0.45359237"));
    assert_eq!(conv(&t, "16", "oz", "lb").unwrap(), d("1"));
    assert_eq!(conv(&t, "1", "kgf", "N").unwrap(), d("9.80665"));
    assert_eq!(conv(&t, "1", "lbf", "N").unwrap(), d("4.4482216152605"));
    assert_eq!(
        conv(&t, "1", "psi", "Pa").unwrap(),
        d("4.4482216152605").checked_div(&d("0.00064516")).unwrap()
    );
    assert_eq!(conv(&t, "1", "atm", "kPa").unwrap(), d("101.325"));
    assert_eq!(conv(&t, "1", "bar", "kPa").unwrap(), d("100"));
}

#[test]
fn angles_are_exact_through_pi() {
    let t = table();
    let pi = Exact::pi(1);
    assert_eq!(
        conv(&t, "15", "deg", "rad").unwrap(),
        Exact::ratio(1, 12).unwrap().checked_mul(&pi).unwrap()
    );
    assert_eq!(conv(&t, "1", "rev", "deg").unwrap(), d("360"));
    assert_eq!(
        conv(&t, "60", "rpm", "rad/s").unwrap(),
        Exact::from_int(2).checked_mul(&pi).unwrap()
    );
    assert_eq!(
        t.parse_unit("sr").unwrap().dim().exponent(Base::Rad),
        (2, 1)
    );
}

#[test]
fn angle_exponent_mismatch() {
    let t = table();
    // Hz has angle exponent 0, rad/s has +1.
    assert_eq!(
        t.parse_unit("Hz").unwrap().dim().exponent(Base::Rad),
        (0, 1)
    );
    assert_eq!(
        t.parse_unit("rad/s").unwrap().dim().exponent(Base::Rad),
        (1, 1)
    );
    let e = conv(&t, "50", "Hz", "rad/s").unwrap_err();
    assert_eq!(e.code(), "R25314 angle_exponent_mismatch");
    let e = conv(&t, "3000", "rpm", "Hz").unwrap_err();
    assert_eq!(e.code(), "R25314 angle_exponent_mismatch");
}

#[test]
fn unequal_dimension_is_kind_mismatch() {
    let t = table();
    assert_eq!(
        conv(&t, "1", "m", "s").unwrap_err().code(),
        "R25301 kind_mismatch"
    );
    assert_eq!(
        conv(&t, "1", "V", "A").unwrap_err().code(),
        "R25301 kind_mismatch"
    );
}

#[test]
fn affine_temperature() {
    let t = table();
    assert_eq!(conv(&t, "25", "degC", "K").unwrap(), d("298.15"));
    assert_eq!(conv(&t, "0", "K", "degC").unwrap(), d("-273.15"));
    assert_eq!(conv(&t, "1", "mK", "K").unwrap(), d("0.001"));
    let c = t.parse_unit("degC").unwrap();
    assert_eq!(c.symbol(), "degC");
    assert_eq!(c.offset(), Some(&d("273.15")));
    assert_eq!(t.parse_unit("K").unwrap().offset(), None);
    // A compound has no offset.
    assert_eq!(t.parse_unit("degC/s").unwrap().offset(), None);
    // A delta never converts to an absolute.
    assert_eq!(
        conv(&t, "25", "ddegC", "degC").unwrap_err().code(),
        "R25301 kind_mismatch"
    );
    assert_eq!(
        conv(&t, "25", "ddegC", "K").unwrap_err().code(),
        "R25301 kind_mismatch"
    );
    // Inside a compound, K is a delta.
    assert_eq!(conv(&t, "2", "K/W", "K/mW").unwrap(), d("0.002"));
}

#[test]
fn kinds_of_equal_dimension_do_not_mix() {
    let t = table();
    // Gauge to absolute only through boundary.p_ref.
    assert_eq!(
        conv(&t, "1", "psig", "Pa").unwrap_err().code(),
        "R25301 kind_mismatch"
    );
    assert_eq!(conv(&t, "1", "barg", "kPag").unwrap(), d("100"));
    // Voltage kinds convert only through to(kind, method).
    assert_eq!(
        conv(&t, "1", "Vrms", "Vpk").unwrap_err().code(),
        "R25301 kind_mismatch"
    );
    assert_eq!(conv(&t, "1", "kVrms", "Vrms").unwrap(), d("1000"));
    // Apparent and reactive power are not watts.
    assert_eq!(
        conv(&t, "1", "VA", "W").unwrap_err().code(),
        "R25301 kind_mismatch"
    );
    // A kind-free unit keeps the quantity's kind.
    let x = t
        .convert(&q(&t, "2", "kVrms"), &t.parse_unit("V").unwrap())
        .unwrap();
    assert_eq!(x.mag(), &d("2000"));
    assert_eq!(x.kind(), t.kind_id("voltage_rms").unwrap());
    let e = t.convert(&x, &t.parse_unit("Vpk").unwrap()).unwrap_err();
    assert_eq!(e.code(), "R25301 kind_mismatch");
    // Standard volume needs reference conditions.
    assert_eq!(
        conv(&t, "1", "Nm^3", "L").unwrap_err().code(),
        "R25301 kind_mismatch"
    );
}

#[test]
fn kind_op_is_table_lookup() {
    let t = table();
    let abs = t.kind_id("temperature_absolute").unwrap();
    let delta = t.kind_id("temperature_delta").unwrap();
    assert_eq!(t.kind_op(abs, Op::Sub, abs).unwrap(), delta);
    assert_eq!(t.kind_op(abs, Op::Add, delta).unwrap(), abs);
    assert_eq!(t.kind_op(delta, Op::Add, abs).unwrap(), abs);
    assert_eq!(t.kind_op(delta, Op::Add, delta).unwrap(), delta);
    // Absolutes do not scale or add.
    assert_eq!(
        t.kind_op(abs, Op::Add, abs).unwrap_err().code(),
        "R25303 absolute_in_delta_position"
    );
    assert_eq!(
        t.kind_op(abs, Op::Mul, t.kind_free()).unwrap_err().code(),
        "R25303 absolute_in_delta_position"
    );
    // A missing row between two named kinds is the refusal.
    let gauge = t.kind_id("pressure_gauge").unwrap();
    let pabs = t.kind_id("pressure_absolute").unwrap();
    assert_eq!(
        t.kind_op(gauge, Op::Add, pabs).unwrap_err().code(),
        "R25301 kind_mismatch"
    );
    let vrms = t.kind_id("voltage_rms").unwrap();
    let vpk = t.kind_id("voltage_peak").unwrap();
    assert_eq!(
        t.kind_op(vrms, Op::Add, vpk).unwrap_err().code(),
        "R25301 kind_mismatch"
    );
    assert_eq!(t.kind_op(vrms, Op::Add, vrms).unwrap(), vrms);
    // The kind-free kind composes with anything not absolute.
    let free = t.kind_free();
    assert_eq!(t.kind_op(free, Op::Mul, free).unwrap(), free);
    assert_eq!(t.kind_op(vrms, Op::Add, free).unwrap(), vrms);
}

const FRAG: &str = r#"
[[kind]]
name = "stress"
dim = "Pa"

[[unit]]
symbol = "ksi"
def = "psi"
scale = "1000"
kind = "stress"
prefixes = "none"
"#;

#[test]
fn fragments_add_rows() {
    let t = UnitTable::load(UnitTable::CORE_TOML, &[("H", FRAG)]).unwrap();
    assert_eq!(
        t.parse_unit("ksi").unwrap().kind(),
        t.kind_id("stress").unwrap()
    );
    assert!(UnitTable::core().unwrap().parse_unit("ksi").is_err());
}

#[test]
fn duplicate_symbol_is_a_build_failure() {
    let dup = "[[unit]]\nsymbol = \"m\"\nbase = \"m\"\nprefixes = \"si\"\n";
    assert!(UnitTable::load(UnitTable::CORE_TOML, &[("F", dup)]).is_err());
    assert!(UnitTable::load(UnitTable::CORE_TOML, &[("F", FRAG), ("Q", FRAG)]).is_err());
    // A kind whose units disagree on dimension is a build failure.
    let bad = "[[unit]]\nsymbol = \"zz\"\ndef = \"s\"\nkind = \"length\"\nprefixes = \"none\"\n";
    assert!(UnitTable::load(UnitTable::CORE_TOML, &[("F", bad)]).is_err());
    assert!(UnitTable::load("not = [toml", &[]).is_err());
}

#[test]
fn dim_algebra_is_public_for_bands() {
    // IC-UNITS: Dim is a rational exponent vector; bands (IC-BAND) combine dimensions under
    // mul/div/pow, so the algebra is part of the public contract.
    let t = table();
    let m = Dim::base(Base::M);
    let s = Dim::base(Base::S);
    let v = m.div(&s).unwrap();
    assert_eq!(v, t.parse_unit("m/s").unwrap().dim());
    assert_eq!(v.mul(&s).unwrap(), m);
    assert_eq!(m.div(&m).unwrap(), Dim::dimensionless());
    assert_eq!(m.pow(2, 1).unwrap(), m.mul(&m).unwrap());
    let half = m.pow(1, 2).unwrap();
    assert_eq!(half.exponent(Base::M), (1, 2));
    assert_eq!(half.mul(&half).unwrap(), m);
    assert_eq!(m.pow(-2, 4).unwrap().exponent(Base::M), (-1, 2));
    assert_eq!(
        m.pow(1, 0),
        None,
        "zero root is refused, not a bogus exponent"
    );
    let huge = m.pow(i32::MAX, 1).unwrap();
    assert_eq!(huge.mul(&m), None, "exponent overflow is None");
}
