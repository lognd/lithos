//! The serial port claim (quartzite 19.1, ticket ~WFBPH7Q): the solved divisor and frame, the
//! pins, and each refusal. The facts are the g4 fixtures with the serial fixtures of
//! `conformance/quartzite/_fixtures/serial/` laid over them; no file under `conformance/` is written.

mod common;

use quartzite_front::{
    Board, FactDb, File, FrontFailure, Items, LetValue, UartParity, UsartTake, bind_board,
    check_program, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;

const G4: &str = "conformance/quartzite/_fixtures/g4";
const SERIAL: &str = "conformance/quartzite/_fixtures/serial";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

fn repo(rel: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(rel)
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(repo(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The g4 facet with the USART rows, the pin alternate functions and the `uart` kernel clock.
fn facet() -> String {
    let text = read(&format!("{G4}/stm32g474.qzf"));
    let text = text
        .replace(
            "pa9: { port: gpioa, bit: 9, af: { tim1.ch2: 6 } }",
            "pa9: { port: gpioa, bit: 9, af: { tim1.ch2: 6, usart1.tx: 7 } }",
        )
        .replace(
            "pa10: { port: gpioa, bit: 10, af: { tim1.ch3: 6 } }",
            "pa10: { port: gpioa, bit: 10, af: { tim1.ch3: 6, usart1.rx: 7 } }",
        )
        .replace("timer: 170MHz,", "timer: 170MHz, uart: 170MHz,");
    text.lines()
        .map(|l| {
            if l.starts_with("peripheral usart1:") {
                "peripheral usart1: USART_V2 @ 0x4001_3800 { gate: rcc.APB2ENR.USART1EN; kernel: uart; }".to_owned()
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn facts() -> FactDb {
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(repo(G4))
        .expect("the g4 fixtures")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .map(|n| {
            let over = ["usart_v2.qzp", "rcc_g4.qzp"].contains(&n.as_str());
            let dir = if over { SERIAL } else { G4 };
            let text = if n == "stm32g474.qzf" {
                facet()
            } else {
                read(&format!("{dir}/{n}"))
            };
            (format!("{G4}/{n}"), text.into_bytes())
        })
        .collect();
    files.sort();
    let refs: Vec<File<'_>> = files
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    compile_facts(&refs).expect("the serial facts compile")
}

fn board(facts: &FactDb) -> Board {
    let text = read(CARRY);
    let carry = parse(text.as_bytes(), KindRegistry::builtin(), &[PROFILE_V1]).expect("accepted");
    let carry = common::with_pwm(carry, &text);
    bind_board(&Symbol::new("board"), &carry, facts).expect("bound")
}

fn program(lets: &str) -> Result<Items, FrontFailure> {
    let src = format!("{}\n{lets}", read(BLINKY));
    let facts = facts();
    let files = [File {
        path: BLINKY,
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board(&facts), &facts).map(|c| c.items)
}

fn usart(items: &Items) -> UsartTake {
    match items
        .lets
        .iter()
        .map(|l| &l.value)
        .find(|v| matches!(v, LetValue::Usart(_)))
    {
        Some(LetValue::Usart(u)) => u.clone(),
        v => panic!("{v:?}"),
    }
}

fn refused(lets: &str) -> String {
    match program(lets) {
        Err(FrontFailure::User(ds)) => ds
            .iter()
            .map(|d| format!("{} {:?}", d.code(), d))
            .collect::<Vec<_>>()
            .join("\n"),
        Err(FrontFailure::Defect(d)) => format!("{d:?}"),
        Ok(_) => panic!("accepted"),
    }
}

const TAKE: &str = "let console = board.usart1.claim(baud: 115_200, frame: .8n1, tx_queue: 64, tx: board.pa9, rx: board.pa10);\n";

#[test]
fn a_usart_take_is_solved_from_the_kernel_clock() {
    let u = usart(&program(TAKE).unwrap_or_else(|e| panic!("{e:?}")));
    // 170 MHz / 115200 = 1475.69: the divisor 1476 gives 115176 baud, -0.02%.
    assert_eq!((u.brr, u.actual_baud), (1476, 115_176));
    assert_eq!(
        (u.data_bits, u.parity, u.stop_bits, u.tx_queue),
        (8, UartParity::None, 1, 64)
    );
    let (tx, rx) = (u.tx.expect("tx"), u.rx.expect("rx"));
    assert_eq!((tx.port.as_str(), tx.bit, tx.af), ("gpioa", 9, 7));
    assert_eq!((rx.port.as_str(), rx.bit, rx.af), ("gpioa", 10, 7));
}

#[test]
fn an_sbus_frame_is_eight_even_two() {
    let u = usart(
        &program(
            "let u = board.usart1.claim(baud: 100_000, frame: .8e2, tx_queue: 8, tx: board.pa9, rx: board.pa10);\n",
        )
        .unwrap_or_else(|e| panic!("{e:?}")),
    );
    assert_eq!((u.brr, u.actual_baud), (1700, 100_000));
    assert_eq!(
        (u.data_bits, u.parity, u.stop_bits),
        (8, UartParity::Even, 2)
    );
}

#[test]
fn a_receive_only_take_names_no_tx() {
    let u = usart(
        &program(
            "let u = board.usart1.claim(baud: 9600, frame: .7o1, tx_queue: 1, rx: board.pa10);\n",
        )
        .unwrap_or_else(|e| panic!("{e:?}")),
    );
    assert!(u.tx.is_none() && u.rx.is_some());
    assert_eq!((u.data_bits, u.parity), (7, UartParity::Odd));
}

#[test]
fn a_missing_frame_is_q07206_and_a_missing_queue_is_q07211() {
    let both = refused("let u = board.usart1.claim(baud: 9600, tx: board.pa9);\n");
    assert!(both.contains("Q07206") && both.contains("Q07211"), "{both}");
    let frame = refused("let u = board.usart1.claim(baud: 9600, tx_queue: 8, tx: board.pa9);\n");
    assert!(
        frame.contains("Q07206") && !frame.contains("Q07211"),
        "{frame}"
    );
    let queue = refused("let u = board.usart1.claim(baud: 9600, frame: .8n1, tx: board.pa9);\n");
    assert!(
        queue.contains("Q07211") && !queue.contains("Q07206"),
        "{queue}"
    );
}

#[test]
fn an_unreachable_baud_is_q06101_and_names_the_achievable_rates() {
    // 170 MHz / 10.9 MHz is 15.6: the divisor 15 is below the 16 the block needs, 16 gives 10.625 MHz.
    let text = refused(
        "let u = board.usart1.claim(baud: 10_900_000, frame: .8n1, tx_queue: 8, tx: board.pa9);\n",
    );
    assert!(text.contains("Q06101"), "{text}");
    assert!(
        text.contains("10625000 (brr=16)") && text.contains("limit 2% (profile)"),
        "{text}"
    );
    let none = refused(
        "let u = board.usart1.claim(baud: 20_000_000, frame: .8n1, tx_queue: 8, tx: board.pa9);\n",
    );
    assert!(none.contains("Q06101") && none.contains("none"), "{none}");
}

#[test]
fn a_pin_without_the_function_is_q07009() {
    let text = refused(
        "let u = board.usart1.claim(baud: 9600, frame: .8n1, tx_queue: 8, tx: board.pa0);\n",
    );
    assert!(
        text.contains("Q07009") && text.contains("usart1.tx"),
        "{text}"
    );
}

#[test]
fn frames_outside_the_hardware_are_refused_with_the_frame() {
    for frame in [".9e1", ".6n1", ".8n3", ".8x1", ".8n"] {
        let text = refused(&format!(
            "let u = board.usart1.claim(baud: 9600, frame: {frame}, tx_queue: 8, tx: board.pa9);\n"
        ));
        assert!(
            text.contains(frame.trim_start_matches('.')) || text.contains("frame"),
            "{text}"
        );
    }
}

#[test]
fn a_port_taken_twice_is_q43001() {
    let text = refused(&format!(
        "{TAKE}{}",
        TAKE.replace("let console", "let other")
    ));
    assert!(text.contains("Q43001"), "{text}");
}

#[test]
fn a_port_handed_to_a_task_is_refused_naming_the_port() {
    // The transmit path (`tx.print`, the queue and its interrupt) is not built (R4): a task that
    // takes the handle is refused with a message that says so, and the claim alone is accepted.
    let text = refused(&format!(
        "{TAKE}task talk(c: Usart) {{ c.tx.print(\"hello\"); }}\nrun talk(console) every 1s budget 20us;\n"
    ));
    assert!(
        text.contains("UnsupportedAt") && text.contains("Usart"),
        "{text}"
    );
}
