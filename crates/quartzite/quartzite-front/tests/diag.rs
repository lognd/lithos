//! Rows 124 and 125 of the slice 3 plan section 7 D (package WP-FD, ticket ~XJPRPJP).
//!
//! Row 124: one input per code stages 0 to 2 raise; each diagnostic renders through the one printer
//! (`render_text`, `render_json`), its message holds no template placeholder left unfilled, and its
//! span names the input file with a line and column inside it (rule D1 of plan 3.3).
//! Row 125: a form outside the subset is refused with its place (finding F5, decision N14-L417), in
//! a program source and in a fact file.
//!
//! Inputs: the `e2e/blinky` fact list and carry, and `examples/blinky/blinky/blinky.qz`, each edited
//! in memory by one string replacement; no file under `conformance/` is written.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Board, FactDb, File, FrontDefect, FrontFailure, bind_board, check_program, check_test_names,
    compile_facts,
};
use regolith_carry::{Carry, KindRegistry, PROFILE_V1, parse};
use regolith_diag::{Diagnostic, Registry, Symbol, render_json, render_text};
use regolith_num::Exact;

const SOURCE_TOML: &str = "conformance/quartzite/_toolchain/e2e/blinky/source.toml";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";
const FACTS_UNSUPPORTED: &str = "conformance/quartzite/_toolchain/src/facts_unsupported";

/// Template text a row prints as written, for the user to fill: not a placeholder of the printer.
const LITERAL_IN_TEMPLATE: [&str; 9] = [
    "<yyyy-mm-dd>",
    // the `Q10329` row writes the spelling it asks for
    "<auto>",
    "<rig scope>",
    "<dur>",
    // the `Q25511`, `Q25517` and `R25009` rows name the widths it refuses
    "<u7>",
    "<u8>",
    "<i7>",
    "<u32>",
    "<u64>",
];

type Inputs = Vec<(String, Vec<u8>)>;

mod common;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The fact files of `e2e/blinky/source.toml`, in its order, with their bytes.
fn fact_files() -> Inputs {
    let toml = String::from_utf8(read(SOURCE_TOML)).expect("source.toml");
    toml.lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split('"').next())
        .filter(|p| {
            Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("qzp") || e.eq_ignore_ascii_case("qzf"))
        })
        .map(|p| (p.to_owned(), read(p)))
        .collect()
}

fn compile(files: &Inputs) -> Result<FactDb, FrontFailure> {
    let fs: Vec<File<'_>> = files
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    compile_facts(&fs)
}

fn carry() -> Carry {
    parse(&read(CARRY), KindRegistry::builtin(), &[PROFILE_V1]).expect("the fixture carry")
}

fn world(files: &Inputs) -> (FactDb, Board) {
    let facts = compile(files).unwrap_or_else(|e| panic!("facts: {e:?}"));
    let board = bind_board(&Symbol::new("board"), &carry(), &facts)
        .unwrap_or_else(|e| panic!("board: {e:?}"));
    (facts, board)
}

/// Stages 0 to 2 on blinky with `lets` appended, over the board with timer nets.
fn pwm_program(lets: &str) -> (Got, Inputs) {
    let files = fact_files();
    let db = compile(&files).expect("the g4 facts");
    let text = String::from_utf8(read(CARRY)).expect("ASCII");
    let board = bind_board(
        &Symbol::new("board"),
        &common::with_pwm(carry(), &text),
        &db,
    )
    .unwrap_or_else(|e| panic!("board: {e:?}"));
    let src = format!("{}\n{lets}", blinky()).into_bytes();
    let input = [File {
        path: BLINKY,
        bytes: &src,
    }];
    let got = user(check_program(&Symbol::new("blinky"), &input, &board, &db));
    (got, vec![(BLINKY.to_owned(), src.clone())])
}

/// The g4 facts with the serial fixtures laid over them: a `usart1` with its gate and kernel clock,
/// the `usart1` alternate functions of `pa9` and `pa10`, and the `uart` kernel clock (not verified).
fn serial_facts() -> Inputs {
    let serial = |n: &str| read(&format!("conformance/quartzite/_fixtures/serial/{n}"));
    let mut files = fact_files();
    for (path, bytes) in &mut files {
        if path.ends_with("usart_v2.qzp") {
            *bytes = serial("usart_v2.qzp");
        } else if path.ends_with("rcc_g4.qzp") {
            *bytes = serial("rcc_g4.qzp");
        } else if path.ends_with("stm32g474.qzf") {
            let text = String::from_utf8(std::mem::take(bytes)).expect("ASCII");
            *bytes = text
                .replace(
                    "pa9: { port: gpioa, bit: 9, af: { tim1.ch2: 6 } }",
                    "pa9: { port: gpioa, bit: 9, af: { tim1.ch2: 6, usart1.tx: 7 } }",
                )
                .replace(
                    "pa10: { port: gpioa, bit: 10, af: { tim1.ch3: 6 } }",
                    "pa10: { port: gpioa, bit: 10, af: { tim1.ch3: 6, usart1.rx: 7 } }",
                )
                .replace("timer: 170MHz,", "timer: 170MHz, uart: 170MHz,")
                .replace(
                    "peripheral usart1: USART_V2 @ 0x4001_3800 { }",
                    "peripheral usart1: USART_V2 @ 0x4001_3800 { gate: rcc.APB2ENR.USART1EN; kernel: uart; }",
                )
                .into_bytes();
        }
    }
    files
}

/// Blinky with one usart claim line appended, over the serial facts.
fn serial_program(take: &str) -> (Got, Inputs) {
    let files = serial_facts();
    let (db, board) = world(&files);
    let src = format!("{}\n{take}\n", blinky()).into_bytes();
    let input = [File {
        path: BLINKY,
        bytes: &src,
    }];
    let got = user(check_program(&Symbol::new("blinky"), &input, &board, &db));
    (got, vec![(BLINKY.to_owned(), src.clone())])
}

fn serial_cases() -> Vec<Case> {
    let lets = |args: &str| {
        serial_program(&format!(
            "let console = board.usart1.claim({args}, tx: board.pa9, rx: board.pa10);"
        ))
    };
    vec![
        case(
            "a baud the kernel clock cannot reach",
            "Q06101",
            lets("baud: 10_900_000, frame: .8n1, tx_queue: 64"),
        ),
        case(
            "a usart claim without a frame",
            "Q07206",
            lets("baud: 115_200, tx_queue: 64"),
        ),
        case(
            "a usart claim without a tx_queue",
            "Q07211",
            lets("baud: 115_200, frame: .8n1"),
        ),
        case(
            "an i2c claim without a speed",
            "Q07207",
            serial_program("let bus = board.i2c1.claim();"),
        ),
    ]
}

/// Blinky with one i2c claim line appended, over the g4 facts with the I2C timing table (fixtures,
/// not verified) and a carry that states `bus` as its `i2c_bus`.
fn i2c_program(take: &str, bus: &str) -> (Got, Inputs) {
    let i2c = |n: &str| read(&format!("conformance/quartzite/_fixtures/i2c/{n}"));
    let mut files = serial_facts();
    for (path, bytes) in &mut files {
        if path.ends_with("i2c_v2.qzp") {
            *bytes = i2c("i2c_v2.qzp");
        } else if path.ends_with("stm32g474.qzf") {
            let text = String::from_utf8(std::mem::take(bytes)).expect("ASCII");
            *bytes = text
                .replace("timer: 170MHz,", "timer: 170MHz, i2c: 170MHz,")
                .replace(
                    "peripheral i2c1: I2C_V2 @ 0x4000_5400 { }",
                    "peripheral i2c1: I2C_V2 @ 0x4000_5400 { gate: rcc.APB1ENR1.I2C1EN; kernel: i2c; }",
                )
                .into_bytes();
        }
    }
    let db = compile(&files).expect("the i2c facts");
    let text = String::from_utf8(read(CARRY)).expect("ASCII");
    let mut carry = common::with_pwm(carry(), &text);
    let mut values = carry.values().expect("values").clone();
    values.insert(
        "i2c_bus",
        regolith_carry::Value::parse(bus).expect("the bus"),
    );
    carry.set_section(regolith_carry::SectionName::Values, Some(values));
    carry.seal();
    let board =
        bind_board(&Symbol::new("board"), &carry, &db).unwrap_or_else(|e| panic!("board: {e:?}"));
    let src = format!("{}\n{take}\n", blinky()).into_bytes();
    let input = [File {
        path: BLINKY,
        bytes: &src,
    }];
    let got = user(check_program(&Symbol::new("blinky"), &input, &board, &db));
    (got, vec![(BLINKY.to_owned(), src.clone())])
}

fn i2c_cases() -> Vec<Case> {
    let bus = "{ i2c1: { fall: 80ns, rise: 250ns } }";
    vec![
        case(
            "an i2c bus slower than the timing row assumes",
            "Q03517",
            i2c_program(
                "let bus = board.i2c1.claim(speed: 400kHz);",
                "{ i2c1: { fall: 80ns, rise: 400ns } }",
            ),
        ),
        case(
            "an i2c speed the timing table lacks",
            "Q07009",
            i2c_program("let bus = board.i2c1.claim(speed: 350kHz);", bus),
        ),
    ]
}

/// Blinky with one spi claim line appended, over the g4 facts with the SPI block (fixtures, not
/// verified against a datasheet) and a `spi1` row on a 170 MHz kernel clock.
fn spi_program(take: &str) -> (Got, Inputs) {
    let spi = |n: &str| read(&format!("conformance/quartzite/_fixtures/spi/{n}"));
    let mut files = serial_facts();
    for (path, bytes) in &mut files {
        if path.ends_with("rcc_g4.qzp") {
            *bytes = spi("rcc_g4.qzp");
        } else if path.ends_with("stm32g474.qzf") {
            let text = String::from_utf8(std::mem::take(bytes)).expect("ASCII");
            *bytes = format!(
                "{}\nperipheral spi1: SPI_V2 @ 0x4001_3000 {{ gate: rcc.APB2ENR.SPI1EN; kernel: spi; }}\n",
                text.replace("timer: 170MHz,", "timer: 170MHz, spi: 170MHz,")
            )
            .into_bytes();
        }
    }
    files.push((
        "conformance/quartzite/_fixtures/g4/spi_v2.qzp".to_owned(),
        spi("spi_v2.qzp"),
    ));
    files.sort();
    let (db, board) = world(&files);
    let src = format!("{}\n{take}\n", blinky()).into_bytes();
    let input = [File {
        path: BLINKY,
        bytes: &src,
    }];
    let got = user(check_program(&Symbol::new("blinky"), &input, &board, &db));
    (got, vec![(BLINKY.to_owned(), src.clone())])
}

fn spi_cases() -> Vec<Case> {
    vec![
        case(
            "an spi sck above the part's max",
            "Q03512",
            spi_program("let bus = board.spi1.claim(sck: 12MHz, max: 10MHz);"),
        ),
        case(
            "an spi claim without an sck",
            "Q07208",
            spi_program("let bus = board.spi1.claim(max: 10MHz);"),
        ),
        case(
            "an spi sck no divider reaches",
            "Q07009",
            spi_program("let bus = board.spi1.claim(sck: 600kHz, max: 10MHz);"),
        ),
    ]
}

fn pwm_cases() -> Vec<Case> {
    const T: &str = "let t = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center);\n";
    let after = |rest: &str| pwm_program(&format!("{T}{rest}\n"));
    vec![
        case(
            "a timer claimed twice",
            "Q43001",
            after(T.replace("let t", "let u").trim_end()),
        ),
        case(
            "the pair pins of a channel claimed apart",
            "Q43003",
            after(
                "let a = t.ch(1).pwm(out: board.g_h);\nlet o = board.g_l.output(initial: false);",
            ),
        ),
        case(
            "a channel handle in two places of a pwm3",
            "Q43005",
            after(
                "let a = t.ch(1).pwm(out: board.g_h);\nlet c = t.ch(3).pwm(out: board.three);\n\
                 let p = std.pwm3(a, c, a);",
            ),
        ),
        case(
            "a pair with no dead time",
            "Q43015",
            after("let a = t.ch(1).pwm(out: board.g_h, out_n: board.g_l);"),
        ),
        case(
            "a constant startup duty outside 0% to 100%",
            "Q25513",
            after("let a = t.ch(1).pwm(out: board.g_h, duty: 150%);"),
        ),
        case(
            "an ADC trigger event the timer does not have",
            "Q03306",
            after("let a = board.adc1.claim(trigger: t.nonsense, min_sample_time: 0.5us);"),
        ),
        case(
            "an ADC trigger with no route row",
            "Q03301",
            after("let a = board.adc1.claim(trigger: t.break, min_sample_time: 0.5us);"),
        ),
        case(
            "an ADC sample time the facet does not list",
            "Q43018",
            after("let a = board.adc1.claim(trigger: t.update, min_sample_time: 0.3us);"),
        ),
        case(
            "a continuous ADC sample time the facet does not list",
            "Q43018",
            after("let a = board.adc1.claim(continuous, min_sample_time: 0.3us);"),
        ),
        case(
            "a sense chain that ends at another channel",
            "Q03501",
            after(
                "let a = board.adc1.claim(continuous, min_sample_time: 0.5us);\n\
                 let s = a.ch(2).sense(from: board.i_a, bandwidth: 2kHz, alias_margin: 20dB);",
            ),
        ),
        case(
            "a rate no divider makes",
            "Q43016",
            pwm_program("let t = board.tim1.claim(at: 20000.1Hz..=20000.2Hz, count: .center);\n"),
        ),
        case(
            "a dead time between two ticks",
            "Q43017",
            after("let a = t.ch(1).pwm(out: board.g_h, out_n: board.g_l, dead_time: 2ns..=3ns);"),
        ),
        case(
            "an out net on no timer pin",
            "R20201",
            after("let a = t.ch(1).pwm(out: board.other);"),
        ),
        case(
            "a pin of another channel",
            "Q07009",
            after("let a = t.ch(1).pwm(out: board.two);"),
        ),
    ]
}

fn blinky() -> String {
    String::from_utf8(read(BLINKY)).expect("UTF-8")
}

/// Blinky whose task takes a `Latest<u8>` and reads it with `catch return` (Q20324).
fn catch_on_a_get() -> (Got, Inputs) {
    program(
        &blinky_with(
            "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }",
            "task blink(led: Pin[Output], l: Latest<u8>) { let v = l.get() catch return; led.set(true); }",
        )
        .replace("run blink(board.led) ", "run blink(board.led, board.led) "),
    )
}

/// Blinky with `from` replaced by `to` once; `from` must be there.
fn blinky_with(from: &str, to: &str) -> String {
    let s = blinky();
    assert!(s.contains(from), "blinky.qz holds `{from}`");
    s.replacen(from, to, 1)
}

/// The fact list with the file ending in `name` passed through `f`.
fn facts_with(name: &str, f: impl Fn(Vec<u8>) -> Vec<u8>) -> Inputs {
    let mut files = fact_files();
    let hit = files
        .iter_mut()
        .find(|(p, _)| p.ends_with(name))
        .unwrap_or_else(|| panic!("no fact file {name}"));
    hit.1 = f(std::mem::take(&mut hit.1));
    files
}

fn replace_bytes(b: &[u8], from: &str, to: &[u8]) -> Vec<u8> {
    let at = b
        .windows(from.len())
        .position(|w| w == from.as_bytes())
        .unwrap_or_else(|| panic!("`{from}` is not in the file"));
    [&b[..at], to, &b[at + from.len()..]].concat()
}

/// What a run gave, as the user diagnostics or a description of anything else.
type Got = Result<Vec<Diagnostic>, String>;

fn user<T: std::fmt::Debug>(r: Result<T, FrontFailure>) -> Got {
    match r {
        Err(FrontFailure::User(ds)) => Ok(ds),
        Err(FrontFailure::Defect(d)) => Err(format!("a tool defect, not a user diagnostic: {d}")),
        Ok(v) => Err(format!("accepted: {:.120}", format!("{v:?}"))),
    }
}

/// Stages 0 to 2 on `src` as `blinky.qz`, over `facts`.
fn program_over(facts: &Inputs, src: &[u8]) -> (Got, Inputs) {
    let (db, board) = world(facts);
    let files = [File {
        path: BLINKY,
        bytes: src,
    }];
    let got = user(check_program(&Symbol::new("blinky"), &files, &board, &db));
    (got, vec![(BLINKY.to_owned(), src.to_vec())])
}

fn program(src: &str) -> (Got, Inputs) {
    program_over(&fact_files(), src.as_bytes())
}

/// The name check of one test source over blinky.
fn test_names(src: &str) -> (Got, Inputs) {
    let facts = fact_files();
    let (db, board) = world(&facts);
    let prog = blinky().into_bytes();
    let files = [File {
        path: BLINKY,
        bytes: &prog,
    }];
    let checked = check_program(&Symbol::new("blinky"), &files, &board, &db).expect("blinky");
    let test = File {
        path: "tests/t.qz",
        bytes: src.as_bytes(),
    };
    let ds = check_test_names(&[test], &checked, &board, &db);
    let got = if ds.is_empty() {
        Err("accepted".to_owned())
    } else {
        Ok(ds)
    };
    (
        got,
        vec![("tests/t.qz".to_owned(), src.as_bytes().to_vec())],
    )
}

fn facts_run(files: Inputs) -> (Got, Inputs) {
    (user(compile(&files)), files)
}

/// One input and the code it must raise. `located: false` is a run whose input has no path the
/// frozen signature receives (`bind_board` takes a `Carry`, not a file); its span is not checked.
struct Case {
    name: &'static str,
    code: &'static str,
    got: Got,
    inputs: Inputs,
    located: bool,
}

fn case(name: &'static str, code: &'static str, run: (Got, Inputs)) -> Case {
    Case {
        name,
        code,
        got: run.0,
        inputs: run.1,
        located: true,
    }
}

/// The saturating-product refusal (Q25515, decisions N14-L490, N14-L499).
fn sat_cases() -> Vec<Case> {
    vec![case(
        "a saturating product whose corners pass 63 bits",
        "Q25515",
        program(&blinky_with(
            "static on: bool = false;",
            "static on: bool = false; static a: u32 = 0; static b: u32 = 0; let q = a *| b;",
        )),
    )]
}

fn reset_cases() -> Vec<Case> {
    vec![
        case(
            "a boolean fact written yes",
            "Q07011",
            facts_run(facts_with("stm32g474.qzf", |b| {
                replace_bytes(&b, "exec: true", b"exec: yes")
            })),
        ),
        case(
            "a reset value wider than its register",
            "Q07010",
            facts_run(facts_with("nvic.qzp", |b| {
                replace_bytes(&b, "_: u23 };", b"_: u23 } = 0x1_0000_0000;")
            })),
        ),
        case(
            "a signed reset value",
            "Q07010",
            facts_run(facts_with("nvic.qzp", |b| {
                replace_bytes(&b, "_: u23 };", b"_: u23 } = -1;")
            })),
        ),
    ]
}

const POLICY_IDENTITY: &str = r#"startup.identity: unchecked assumed(because: "the board states no identity to compare", expires: "2027-12-31"), waivers: 1"#;

/// The rows of the outcome-spelling refusals in a fn signature.
fn outcome_spelling_cases() -> Vec<Case> {
    vec![
        case(
            "an outcome error set with a bare `|`",
            "Q10208",
            program(&format!("{}fn f(k: u8) -> u8!A | B;\n", blinky())),
        ),
        case(
            "a `none` member in an error set",
            "Q10301",
            program(&format!("{}fn f(k: u8) -> u8!(A | none);\n", blinky())),
        ),
        case(
            "a `none` member in an error item",
            "Q10301",
            program(&format!("{}error E = A | none;\n", blinky())),
        ),
        case(
            "a lone `!` for an inferred set",
            "Q10318",
            program(&format!("{}fn f(k: u8) -> u8!;\n", blinky())),
        ),
        case(
            "`!?` for an outcome",
            "Q10324",
            program(&format!("{}fn f(k: u8) -> u8!?;\n", blinky())),
        ),
        case(
            "an error set declared twice",
            "Q25812",
            program(&format!("{}error E = A;\nerror E = B;\n", blinky())),
        ),
        case(
            "a bare set name that no declaration gives",
            "Q25813",
            program(&format!("{}fn f(k: u8) -> u8!Nope;\n", blinky())),
        ),
        case(
            "a member payload restated differently",
            "Q25814",
            program(&format!(
                "{}error E = V(u8);\nerror F = E | V(u16);\n",
                blinky()
            )),
        ),
        case(
            "`<..>` for an inferred argument",
            "Q10329",
            program(&format!("{}fn f(s: Sensor<..>);\n", blinky())),
        ),
    ]
}

/// The rows of the old fixed-point spellings (N14-M240).
fn spelling_cases() -> Vec<Case> {
    vec![
        case(
            "an old fixed-point spelling (N14-M240)",
            "R25224",
            program(&blinky_with(
                "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }",
                "task blink(led: Pin[Output]) { static s: sq<3, 12> = 0; static on: bool = false; on = not on; led.set(on); }",
            )),
        ),
        case(
            "a stored integer wider than 64 bits (N14-M240)",
            "R25223",
            program(&blinky_with(
                "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }",
                "task blink(led: Pin[Output]) { static s: fixed<i70, frac: 30> = 0; static on: bool = false; on = not on; led.set(on); }",
            )),
        ),
    ]
}

/// The rows of the items block: one input per item-level code.
#[allow(clippy::too_many_lines)] // one case per item-level code
fn item_cases() -> Vec<Case> {
    let policy_identity = POLICY_IDENTITY;
    vec![
        // ---- items ----
        case(
            "a retired runtime spelling (E8)",
            "R10214",
            program(&blinky_with(
                "tick: periodic(board.tim6, at: 1kHz),",
                "tick: board.tim6 at 1kHz periodic,",
            )),
        ),
        case(
            "a misspelt board name (E9)",
            "R20201",
            program(&blinky_with("run blink(board.led)", "run blink(board.lde)")),
        ),
        case(
            "a test that drives a net the board does not have",
            "R20201",
            test_names("test t runs [sim] {\n    drive board.no_such_net: 3.3V;\n}\n"),
        ),
        case(
            "an expect that reads program state, not a probe",
            "Q18212",
            test_names("test t runs [sim] {\n    expect e: blink.on == 0;\n}\n"),
        ),
        case(
            "a bare literal for a period",
            "R25201",
            program(&blinky_with("every 500ms", "every 500")),
        ),
        case(
            "a variant within a set nothing declares",
            "R26324",
            program(&blinky_with(
                "run blink(board.led)",
                "variant v within(nothing);\nrun blink(board.led)",
            )),
        ),
        case(
            "a term that is never retired",
            "R26327",
            program(&blinky_with(
                "run blink(board.led)",
                "unmodelled s { t: delay on x = band(1ms..=2ms) source(\"a\") retire: never }\nrun blink(board.led)",
            )),
        ),
        case(
            "a band of no width",
            "R26328",
            program(&blinky_with(
                "run blink(board.led)",
                "unmodelled s { t: delay on x = band(+-0ms) source(\"a\") retire: sim }\nrun blink(board.led)",
            )),
        ),
        case(
            "a unit not in the table",
            "R25313",
            program(&blinky_with("every 500ms", "every 500qs")),
        ),
        case(
            "a frequency for a period",
            "R25301",
            program(&blinky_with("every 500ms", "every 500Hz")),
        ),
        case(
            "a `?T` read from a Latest and used as a plain argument",
            "Q25802",
            program(&blinky_with(
                "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }",
                "task blink(led: Pin[Output], l: Latest<u8>) { let v = twice(l.get(), 1); led.set(true); }",
            )),
        ),
        case("`catch` on a `get()`", "Q20324", catch_on_a_get()),
        case(
            "an assignment to a shared parameter outside a lock",
            "Q34101",
            program(
                &blinky_with(
                    "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }",
                    "shared cnt: u8 = 0; task blink(led: Pin[Output], n: shared u8) { n = 1; led.set(true); }",
                )
                .replacen("run blink(board.led) ", "run blink(board.led, cnt) ", 1),
            ),
        ),
        case(
            "a bare reading compared as a bool",
            "R25406",
            program(&blinky_with(
                "task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }",
                "task blink(led: Pin[Output], s: Sensor<auto>) { let v = s.read() catch return; if v > 3V { led.set(true); } }",
            )),
        ),
        case(
            "a `vec` with the sizes first (R2-08)",
            "Q25715",
            program(&format!("{}\nfn pick(a: vec<3, f32>) {{ }}\n", blinky())),
        ),
        case(
            "a `mat` with the sizes first (R2-08)",
            "Q25715",
            program(&format!("{}\nfn pick(a: mat<3, 4, f32>) {{ }}\n", blinky())),
        ),
        case(
            "a `qr` with the sizes first (R2-08)",
            "Q25715",
            program(&format!("{}\nfn pick(a: qr<3, 4, f32>) {{ }}\n", blinky())),
        ),
        case(
            "a `banded` with the sizes first (R2-08)",
            "Q25715",
            program(&format!("{}\nfn pick(a: banded<8, f32, lower: 1, upper: 2>) {{ }}\n", blinky())),
        ),
        case(
            "a `chol` with the sizes first (R2-08)",
            "Q25715",
            program(&format!("{}\nfn pick(a: chol<3, f32>) {{ }}\n", blinky())),
        ),
        case(
            "a `spd` with the sizes first (R2-08)",
            "Q25715",
            program(&format!("{}\nfn pick(a: spd<3, f32>) {{ }}\n", blinky())),
        ),
        case(
            "a state in angle brackets (R2-02)",
            "Q20311",
            program(&format!("{}\nfn pick(a: Flash<Locked>) {{ }}\n", blinky())),
        ),
        case(
            "a borrowed state in angle brackets (R2-01)",
            "Q20311",
            program(&format!("{}\nfn pick(a: &mut Flash<Locked>) {{ }}\n", blinky())),
        ),
        case(
            "a state set in angle brackets (R2-02)",
            "Q20311",
            program(&format!("{}\nfn pick(a: Valve<Closed | Open>) {{ }}\n", blinky())),
        ),
        case(
            "an adc state in angle brackets (R2-06)",
            "Q20311",
            program(&format!("{}\nfn pick(a: Adc<Calibrated>) {{ }}\n", blinky())),
        ),
        case(
            "the old storage keyword `state` in a task body (B4)",
            "Q20322",
            program(&format!(
                "{}\ntask old() {{ state on: bool = false; }}\n",
                blinky()
            )),
        ),
        case(
            "states joined by a comma (R2-02)",
            "Q20312",
            program(&format!("{}\nfn pick(a: Valve[Closed, Open]) {{ }}\n", blinky())),
        ),
        case(
            "a state bracket repeated (R2-02)",
            "Q20313",
            program(&format!("{}\nfn pick(a: Valve[Closed][Open]) {{ }}\n", blinky())),
        ),
        case(
            "the C array habit (R2-02)",
            "Q20320",
            program(&format!("{}\nfn pick(buf: u8[64]) {{ }}\n", blinky())),
        ),
        case(
            "the C array habit as a return type (R2-02)",
            "Q20320",
            program(&format!("{}\nfn pick() -> f32[4] {{ }}\n", blinky())),
        ),
        case(
            "an array habit on a user type name",
            "Q20320",
            program(&format!("{}\nfn pick(buf: Foo[3]) {{ }}\n", blinky())),
        ),
        case(
            "a dma mode as a state bracket",
            "Q20321",
            program(&format!("{}\nfn pick(d: Dma[Coherent]) {{ }}\n", blinky())),
        ),
        case(
            "a mode as a state bracket (R2-06)",
            "Q20321",
            program(&format!("{}\nfn pick(u: Usart[Tx]) {{ }}\n", blinky())),
        ),
        case(
            "a borrowed handle with a state set and no arrow (R2-02)",
            "Q20323",
            program(&format!("{}\nfn pick(a: &mut Valve[Open | Closed]) {{ }}\n", blinky())),
        ),
        case(
            "a shared borrowed handle with a state set and no arrow (R2-02)",
            "Q20323",
            program(&format!("{}\nfn pick(a: &Valve[Open | Closed]) {{ }}\n", blinky())),
        ),
        case(
            "a bare `Output` as a parameter type (R2-07)",
            "R20201",
            program(&blinky_with("led: Pin[Output]", "led: Output")),
        ),
        case(
            "an `Output<PA5>` as a parameter type (R2-07)",
            "R20201",
            program(&blinky_with("led: Pin[Output]", "led: Output<PA5>")),
        ),
        case(
            "a bare `Input` as a parameter type (R2-07)",
            "R20201",
            program(&blinky_with("led: Pin[Output]", "led: Input")),
        ),
        case(
            "a bare unit as a type",
            "R20102",
            program(&format!("{}\nconst f: Hz = 20kHz;\n", blinky())),
        ),
        case(
            "a widening store without a mode",
            "R25001",
            program(&blinky_with(
                "static on: bool = false;",
                "static on: bool = false; static n: i8 = 0; n = n + n;",
            )),
        ),
        case(
            "an integer const outside its type",
            "Q25102",
            program(&format!("{}\nconst n: u8 = 300;\n", blinky())),
        ),
        case(
            "a coarser scale without a rounding word",
            "R25009",
            program(&blinky_with(
                "static on: bool = false;",
                "static on: bool = false; static a: fixed<i16, frac: 11> = 0; static b: fixed<i16, frac: 15> = 0; a = b;",
            )),
        ),
        case(
            "a wrap over a decimal scale",
            "Q25517",
            program(&blinky_with(
                "static on: bool = false;",
                "static on: bool = false; static a: pct<u16> = 0%; static b: pct<u8> = 0%; b = a.to(pct<u8>, .wrap);",
            )),
        ),
        case(
            "two scales in one operation",
            "Q25505",
            program(&blinky_with(
                "static on: bool = false;",
                "static on: bool = false; static a: fixed<i16, frac: 11> = 0; static b: fixed<i16, frac: 15> = 0; static c: fixed<i32, frac: 15> = 0; c = a + b;",
            )),
        ),
        case(
            "a pct width that cannot hold 100%",
            "Q25511",
            program(&format!("{}\nfn small(x: pct<u5>) -> pct<u5> {{ x }}\n", blinky())),
        ),
        case(
            "a ranged pct whose bound is off the 0.01% step",
            "Q25514",
            program(&format!(
                "{}\nfn small(x: pct<u16, 0%..=100.005%>) -> pct<u16> {{ x }}\n",
                blinky()
            )),
        ),
        case(
            "a wrap out of a decimal scale in a fn body",
            "Q25517",
            program(&format!(
                "{}\nfn narrow(x: pct<u16>) -> pct<u8> {{ return x.to(pct<u8>, .wrap); }}\n",
                blinky()
            )),
        ),
        case(
            "a bare number where a pct value is expected",
            "Q25512",
            program(&blinky_with(
                "static on: bool = false;",
                "static on: bool = false; static p: pct<u16> = 5;",
            )),
        ),
        case(
            "a bare slash on numbers",
            "Q25304",
            program(&blinky_with(
                "static on: bool = false;",
                "static on: bool = false; static a: i16 = 0; let q = a / 2;",
            )),
        ),
        case(
            "a divisor that may be zero",
            "Q45301",
            program(&blinky_with(
                "static on: bool = false;",
                "static on: bool = false; static a: i16 = 0; static d: u8 = 1; let q = a /_ d;",
            )),
        ),
        case(
            "a constant index outside the array (D21)",
            "Q45302",
            program(&blinky_with(
                "runtime {",
                "fn second(v: [2]V<fixed<i16, frac: 11>>) -> V<fixed<i16, frac: 11>> { return v[2]; }\nruntime {",
            )),
        ),
        case(
            "a sum beyond 64 bits (D18)",
            "R25101",
            program(&blinky_with(
                "runtime {",
                "fn big(a: fixed<i32, frac: 0>) -> fixed<i32, frac: 0> { return ((a * a) + (a * a) + (a * a) + (a * a) + (a * a) + (a * a) + (a * a) + (a * a) + (a * a)).to(fixed<i32, frac: 0>, .round); }\nruntime {",
            )),
        ),
        case(
            "an auto bound into a plain result (D19)",
            "R25401",
            program(&blinky_with(
                "runtime {",
                "fn keep(x: A<fixed<i16, frac: 11>> +/- auto) -> A<fixed<i16, frac: 11>> { return x; }\nruntime {",
            )),
        ),
        case(
            "no startup identity decision",
            "Q07216",
            program(&blinky_with(policy_identity, "waivers: 0")),
        ),
        case(
            "check over a facet with no revision id",
            "Q07119",
            under_check_run(&without_line("revision_id {")),
        ),
        case(
            "waivers over the ceiling",
            "R26344",
            program(&blinky_with("waivers: 1 }", "waivers: 0 }")),
        ),
        case(
            "an empty `because:`",
            "Q10207",
            program(&blinky_with(
                r#"because: "the board states no identity to compare", expires: "2027-12-31""#,
                r#"because: """#,
            )),
        ),
        case(
            "a waiver without `expires:`",
            "Q10211",
            program(&blinky_with(
                r#"because: "the board states no identity to compare", expires: "2027-12-31""#,
                r#"because: "no strap""#,
            )),
        ),
        case(
            "an unwaived relaxation of a std entry",
            "Q17203",
            program(&blinky_with(
                "task.budget: explicit,",
                "supervision.watchdog: optional,",
            )),
        ),
        case(
            "a deleted policy entry",
            "Q10321",
            program(&blinky_with(
                "task.budget: explicit,",
                "timing.overrun: fault,",
            )),
        ),
        case(
            "lint level `warn`",
            "Q10323",
            program(&blinky_with("task.budget: explicit,", "lint.naming: warn,")),
        ),
        case(
            "a run line without a deadline, `task.deadline` unset",
            "Q37209",
            program(&blinky_with("task.deadline: period, ", "")),
        ),
        case(
            "`board.reset_cause` on a part with no reset_cause record",
            "Q07009",
            {
                let facts = facts_with("stm32g474.qzf", |b| {
                    let t = String::from_utf8(b).expect("ASCII");
                    t.lines()
                        .filter(|l| !l.starts_with("reset_cause "))
                        .collect::<Vec<_>>()
                        .join("\n")
                        .into_bytes()
                });
                program_over(&facts, blinky().as_bytes())
            },
        ),
    ]
}

/// The rows of the stage 0 block: one input per fact-file code.
fn stage0_cases() -> Vec<Case> {
    vec![
        // ---- stage 0, the fact files ----
        case("the architecture file twice", "Q07003", {
            let mut files = fact_files();
            let arch = files[0].clone();
            files.push((
                format!("{}.again.qzp", arch.0.trim_end_matches(".qzp")),
                arch.1,
            ));
            facts_run(files)
        }),
        case("a block no file states", "Q07009", {
            let mut files = fact_files();
            files.retain(|(p, _)| !p.ends_with("iwdg_v1.qzp"));
            facts_run(files)
        }),
        case(
            "a non-ASCII byte in a fact file",
            "R10101",
            facts_run(facts_with("nvic.qzp", |b| {
                replace_bytes(&b, "register STIR", "register ST\u{e9}IR".as_bytes())
            })),
        ),
        case(
            "a fact file that is not UTF-8",
            "R10101",
            facts_run(facts_with("nvic.qzp", |b| {
                replace_bytes(&b, "register STIR", b"register ST\xffIR")
            })),
        ),
        case(
            "a token the fact grammar does not allow",
            "R10201",
            facts_run(facts_with("nvic.qzp", |b| {
                replace_bytes(&b, "register STIR @ 0xE00", b"register STIR @ @ 0xE00")
            })),
        ),
        case("a clock plan the part does not state", "Q07121", {
            let files = fact_files();
            let db = compile(&files).expect("the g4 facts");
            let got = match db.clock_plan(&Exact::from_int(16_000_000)) {
                Err(ds) => Ok(ds),
                Ok(p) => Err(format!("answered: {p:?}")),
            };
            (got, files)
        }),
    ]
}

/// The rows of the type-argument order by resolution (R2-08): one input per resolved reading.
fn elem_order_cases() -> Vec<Case> {
    vec![
        case(
            "a declared integer const first and the type later (R2-08, by resolution)",
            "Q25715",
            program(&format!(
                "{}\nconst rows: u8 = 3;\nfn pick(a: vec<rows, f32>) {{ }}\n",
                blinky()
            )),
        ),
        case(
            "declared integer consts for the sizes of a `mat` written first (R2-08, by resolution)",
            "Q25715",
            program(&format!(
                "{}\nconst rows: u8 = 3;\nconst cols: u8 = 4;\nfn pick(a: mat<rows, cols, f32>) {{ }}\n",
                blinky()
            )),
        ),
    ]
}

/// The old `Frame` spellings, refused as the other handles are (R2-02).
fn frame_cases() -> Vec<Case> {
    vec![
        case(
            "a frame state in angle brackets (R2-02)",
            "Q20311",
            program(&format!("{}\nfn pick(a: Frame<Owned>) {{ }}\n", blinky())),
        ),
        case(
            "a stale frame state in angle brackets (R2-02)",
            "Q20311",
            program(&format!("{}\nfn pick(a: Frame<Stale>) {{ }}\n", blinky())),
        ),
    ]
}

fn cases() -> Vec<Case> {
    let mut v = vec![
        // ---- stage 1, the program source (plan 3.3 E6, E7) ----
        case(
            "a lone CR (E6)",
            "R10101",
            program(&blinky_with("on = not on;", "on = not on;\r")),
        ),
        case(
            "a byte that is not UTF-8 (lithos 3.2 Encoding)",
            "R10101",
            {
                let src = replace_bytes(blinky().as_bytes(), "led.set(on);", b"led.set(on); \xff");
                program_over(&fact_files(), &src)
            },
        ),
        case(
            "a `;` dropped after `led.set(on)` (E7)",
            "R10201",
            program(&blinky_with("led.set(on);", "led.set(on)")),
        ),
        case(
            "an extra `}` after the task",
            "R10201",
            program(&blinky_with("led.set(on); }", "led.set(on); } }")),
        ),
    ];
    v.extend(item_cases());
    v.extend(spelling_cases());
    v.extend(outcome_spelling_cases());
    v.extend(frame_cases());
    v.extend(elem_order_cases());
    v.extend(stage0_cases());
    // ---- the board's unconnected MCU pins and no `pins.unused` entry ----
    v.push({
        let files = fact_files();
        let db = compile(&files).expect("the g4 facts");
        let text = String::from_utf8(read(CARRY))
            .expect("ASCII")
            .replacen("unused: { u2: analog }", "unused: {}", 1)
            .replacen("\nnets: ", "\nnc: [u2.pa3]\nnets: ", 1);
        // The edit leaves the carry's hashes stale; nothing here reads them.
        let c = parse(text.as_bytes(), KindRegistry::builtin(), &[PROFILE_V1]).expect("a carry");
        let board = bind_board(&Symbol::new("board"), &c, &db).expect("bound");
        let src = blinky().into_bytes();
        let sources = [File {
            path: BLINKY,
            bytes: &src,
        }];
        let got = user(check_program(&Symbol::new("blinky"), &sources, &board, &db));
        Case {
            name: "an unconnected MCU pin and no unused-pin policy",
            code: "Q07104",
            got,
            inputs: vec![(BLINKY.to_owned(), src)],
            located: true,
        }
    });

    // ---- stage 0, the board carry: no path reaches `bind_board` ----
    let unlocated = |name, code, f: &dyn Fn(&mut Carry)| {
        let files = fact_files();
        let db = compile(&files).expect("the g4 facts");
        let mut c = carry();
        f(&mut c);
        Case {
            name,
            code,
            got: user(bind_board(&Symbol::new("board"), &c, &db)),
            inputs: Vec::new(),
            located: false,
        }
    };
    v.extend(pwm_cases());
    v.extend(serial_cases());
    v.extend(i2c_cases());
    v.extend(spi_cases());
    v.extend(sat_cases());
    v.extend(reset_cases());

    v.push(unlocated("a carry for another part", "Q07009", &|c| {
        let text = String::from_utf8(read(CARRY)).expect("ASCII");
        let parts = text
            .lines()
            .find_map(|l| l.strip_prefix("parts: "))
            .expect("a parts line")
            .replace("stm32g474ceu6", "stm32g431cbu6");
        let val = regolith_carry::Value::parse(&parts).expect("a value");
        let mut values = c.values().expect("values").clone();
        values.insert("parts", val);
        c.set_section(regolith_carry::SectionName::Values, Some(values));
        c.seal();
    }));
    v.push(unlocated(
        "a carry status outside the table",
        "R00811",
        &|c| {
            c.header_mut().set("status", "bogus");
        },
    ));
    v.push(unlocated("a carry kind not registered", "R00803", &|c| {
        c.header_mut().set("kind", "NoSuchKind@1");
    }));
    v
}

/// The `<name>` placeholders of a registry template.
fn placeholders(template: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = template;
    while let Some(i) = rest.find('<') {
        rest = &rest[i + 1..];
        let Some(j) = rest.find('>') else { break };
        let inner = &rest[..j];
        let ok = inner.chars().next().is_some_and(|c| c.is_ascii_lowercase())
            && inner
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || " _-,".contains(c));
        if ok {
            let p = format!("<{inner}>");
            if !LITERAL_IN_TEMPLATE.contains(&p.as_str()) {
                out.push(p);
            }
        }
    }
    out
}

/// Every finding of D1 on one diagnostic of a case.
fn judge(c: &Case, d: &Diagnostic, reg: &Registry) -> Vec<String> {
    let mut bad = Vec::new();
    let Some(row) = reg.get(d.code()) else {
        return vec![format!("{} is not registered", d.code())];
    };
    match render_text(d, reg) {
        Ok(t) if t.starts_with(&format!("{} {}: ", d.code(), row.slug())) => {}
        Ok(t) => bad.push(format!("text does not start `<code> <slug>: `: {t}")),
        Err(e) => bad.push(format!("render_text: {e}")),
    }
    let json = match render_json(d, reg) {
        Ok(j) => j,
        Err(e) => return [bad, vec![format!("render_json: {e}")]].concat(),
    };
    let message = json["message"].as_str().unwrap_or_default().to_owned();
    for p in placeholders(row.template()) {
        if message.contains(&p) {
            bad.push(format!("placeholder {p} left in: {message}"));
        }
    }
    if !c.located {
        return bad;
    }
    let span = &json["span"];
    if span.is_null() {
        bad.push("no span".to_owned());
        return bad;
    }
    let file = span["file"].as_str().unwrap_or_default();
    let (line, col) = (
        span["line"].as_u64().unwrap_or(0),
        span["col"].as_u64().unwrap_or(0),
    );
    let Some((_, bytes)) = c.inputs.iter().find(|(p, _)| p == file) else {
        bad.push(format!("span file `{file}` is no input of the run"));
        return bad;
    };
    let lines: Vec<&[u8]> = bytes.split(|b| *b == b'\n').collect();
    let inside = usize::try_from(line)
        .ok()
        .filter(|l| (1..=lines.len()).contains(l))
        .is_some_and(|l| {
            usize::try_from(col).is_ok_and(|k| (1..=lines[l - 1].len() + 1).contains(&k))
        });
    if !inside {
        bad.push(format!("span {file}:{line}:{col} lies outside the file"));
    }
    bad
}

// Row 124 (D1, D2 of plan 3.3): one input per code the front raises; one diagnostic, rendered
// whole, at a place inside the input.
#[test]
fn every_user_diagnostic_of_the_front_renders_with_a_span_and_a_filled_template() {
    let reg = Registry::builtin();
    let cases = cases();
    let mut bad: Vec<String> = Vec::new();
    for c in &cases {
        let ds = match &c.got {
            Ok(ds) => ds,
            Err(e) => {
                bad.push(format!("{} (want {}): {e}", c.name, c.code));
                continue;
            }
        };
        let codes: Vec<String> = ds.iter().map(|d| d.code().to_string()).collect();
        if codes != [c.code] {
            bad.push(format!("{}: want [{}], got {codes:?}", c.name, c.code));
        }
        for d in ds {
            for b in judge(c, d, reg) {
                bad.push(format!("{} ({}): {b}", c.name, d.code()));
            }
        }
    }

    // Every code literal of the front's sources has a case here.
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut raised: Vec<String> = Vec::new();
    let mut stack = vec![src];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).expect("src dir") {
            let p = e.expect("entry").path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let t = std::fs::read_to_string(&p).expect("a source file");
                for w in t.split('"').skip(1).step_by(2) {
                    let b = w.as_bytes();
                    if b.len() == 6
                        && (b[0] == b'Q' || b[0] == b'R')
                        && b[1..].iter().all(u8::is_ascii_digit)
                        && !raised.iter().any(|r| r == w)
                    {
                        raised.push(w.to_owned());
                    }
                }
            }
        }
    }
    raised.sort();
    for r in &raised {
        if !cases.iter().any(|c| c.code == r) {
            bad.push(format!("{r}: raised by the front and no case here"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} findings:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Stages 0 to 2 on `src` as `blinky.qz` over the g4 set, the value dropped.
fn check(src: &str) -> Result<(), FrontFailure> {
    let (db, board) = world(&fact_files());
    let files = [File {
        path: BLINKY,
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &db).map(|_| ())
}

/// The 1-based line and column of the first `form` at a word boundary outside a `//` comment.
fn first_at(src: &str, form: &str) -> (u32, u32) {
    src.lines()
        .enumerate()
        .find_map(|(i, l)| {
            let code = l.split("//").next().unwrap_or(l);
            code.match_indices(form)
                .find(|(k, _)| {
                    let before = code[..*k].chars().last();
                    let after = code[k + form.len()..].chars().next();
                    !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                        && !after.is_some_and(|c| c.is_alphanumeric() || c == '_')
                })
                .map(|(k, _)| (i + 1, k + 1))
        })
        .map_or_else(
            || panic!("`{form}` is not in the source"),
            |(l, c)| {
                (
                    u32::try_from(l).expect("line"),
                    u32::try_from(c).expect("col"),
                )
            },
        )
}

// Row 125 (F5, N14-L417): every refusal of a form a user wrote names the form and its file, line
// and column: in the program (E15 and a second `use` line) and in a fact file (the refused-form files
// of row 79, alone and in the g4 set).
#[test]
fn an_unsupported_form_carries_its_position() {
    let mut bad: Vec<String> = Vec::new();
    let mut want =
        |what: &str, got: Result<(), FrontFailure>, form: &str, file: &str, at: (u32, u32)| {
            match got {
                Err(FrontFailure::Defect(FrontDefect::UnsupportedAt(r))) => {
                    let place = (r.span.file.as_str(), r.span.line, r.span.col);
                    if r.form != form || place != (file, at.0, at.1) {
                        bad.push(format!(
                            "{what}: want `{form}` at {file}:{}:{}, got `{}` at {}:{}:{}",
                            at.0, at.1, r.form, place.0, place.1, place.2
                        ));
                    }
                    if !r
                        .to_string()
                        .starts_with(&format!("{file}:{}:{}: ", at.0, at.1))
                    {
                        bad.push(format!("{what}: printed as `{r}`"));
                    }
                }
                other => bad.push(format!("{what}: not a located refusal: {other:?}")),
            }
        };

    // E15: `while` in the task body.
    let src = blinky_with("led.set(on);", "while on { led.set(on); }");
    let at = first_at(&src, "while");
    want("E15 `while` in blinky", check(&src), "while", BLINKY, at);

    // A second `use` line: refused at that line.
    let line = "use cuprite:sensor_board@b.board_netlist as board;";
    let src = blinky().replacen(line, &format!("{line}\n{line}"), 1);
    want("a second `use` line", check(&src), "use", BLINKY, (2, 1));

    // The refused fact forms: the form is the file's stem, and its place is the form's first token.
    let mut names: Vec<String> = std::fs::read_dir(repo_root().join(FACTS_UNSUPPORTED))
        .expect("the refused-form files")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(names.len() >= 4, "{names:?}");
    for name in names {
        let form = name.split('.').next().expect("a stem").to_owned();
        let path = format!("{FACTS_UNSUPPORTED}/{name}");
        let text = String::from_utf8(read(&path)).expect("ASCII");
        let at = first_at(&text, &form);
        let alone: Inputs = vec![(path.clone(), text.clone().into_bytes())];
        let mut with = fact_files();
        let is_qzf = |p: &str| {
            Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("qzf"))
        };
        if is_qzf(&name) {
            with.retain(|(p, _)| !is_qzf(p));
        }
        with.push((path.clone(), text.into_bytes()));
        for (how, set) in [("alone", alone), ("in the g4 set", with)] {
            want(
                &format!("{name} {how}"),
                compile(&set).map(|_| ()),
                &form,
                &path,
                at,
            );
        }
    }
    assert!(
        bad.is_empty(),
        "{} findings:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// The blinky program over a board with a strap identity and `startup.identity: check`, over
/// `files`; the diagnostics it raises.
fn under_check_run(files: &Inputs) -> (Got, Inputs) {
    let facts = compile(files).unwrap_or_else(|e| panic!("facts: {e:?}"));
    let mut c = carry();
    let v =
        regolith_carry::Value::parse("{ strap: { levels: [low, low], pins: [u2.pc13, u2.pc14] } }")
            .expect("a value");
    let mut values = c.values().expect("values").clone();
    values.insert("identity", v);
    c.set_section(regolith_carry::SectionName::Values, Some(values));
    c.seal();
    let board = bind_board(&Symbol::new("board"), &c, &facts).expect("bound");
    let policy_identity = r#"startup.identity: unchecked assumed(because: "the board states no identity to compare", expires: "2027-12-31"), waivers: 1"#;
    let src = blinky_with(policy_identity, "startup.identity: check, waivers: 0");
    let f = [File {
        path: BLINKY,
        bytes: src.as_bytes(),
    }];
    let got = user(check_program(&Symbol::new("blinky"), &f, &board, &facts));
    (got, vec![(BLINKY.to_owned(), src.into_bytes())])
}

fn under_check(files: &Inputs) -> Vec<Diagnostic> {
    under_check_run(files).0.unwrap_or_default()
}

/// `files` with the first line holding `needle` of the part facet removed.
fn without_line(needle: &'static str) -> Inputs {
    facts_with("stm32g474.qzf", |b| {
        let s = String::from_utf8(b).expect("UTF-8");
        let at = s.find(needle).expect("the line");
        let end = at + s[at..].find('\n').expect("a line end");
        format!("{}{}", &s[..at], &s[end + 1..]).into_bytes()
    })
}

fn count_q07119(files: &Inputs) -> usize {
    let ds = under_check(files);
    ds.iter()
        .filter(|d| d.code().to_string() == "Q07119")
        .count()
}

#[test]
fn check_over_a_facet_without_the_identity_facts_is_q07119() {
    // The facet states `revision_id` and `input_settle`: no finding.
    assert_eq!(count_q07119(&fact_files()), 0);
    // No `revision_id`: one finding naming the register; no `input_settle`: one naming it.
    assert_eq!(count_q07119(&without_line("revision_id {")), 1);
    assert_eq!(count_q07119(&without_line("input_settle:")), 1);
}
