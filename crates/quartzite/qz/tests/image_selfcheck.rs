//! The image self-check of stage 9, AN8 to AN11 (quartzite 29.5.3; decisions N14-L522, N14-L523;
//! ticket ~NAMV4ZC). Static checks of the vector table, the reset path, the segments and the RAM
//! extents of the image a build wrote; fail closed: a failure is a tool defect (exit class 3), the
//! build writes no image and no flag continues.
//!
//! Every example that builds passes (`qz build` prints `image self-check: <n> checks`). Each
//! negative case changes one image byte or one row of the facts the build read (the region table,
//! the address map, the plan of the startup unit) and the check must name the rule.
#![allow(clippy::many_single_char_names)] // short test bindings: i, f, e, t, k
#![allow(clippy::doc_markdown)] // rule ids in prose

use std::path::{Path, PathBuf};
use std::process::Command;

use cuprite_board::compile_board;
use cuprite_front::Source;
use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_emit::{An8, An9, An10, An11, ImageFacts, VerifyDefect, verify_image_with};
use quartzite_front::File;
use quartzite_lir::{SectionKind, Symbol};
use quartzite_mc::thumb;
use quartzite_native::native_thumb;
use quartzite_obj::Sha256;
use qz::{Built, ProgramInput, build_program};

fn examples() -> PathBuf {
    corpus::repo_root().join("examples")
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.expect("a directory entry").path())
        .collect()
}

fn scratch_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    std::env::temp_dir().join(format!("qz_sc_{tag}_{}_{ns}_{n}", std::process::id()))
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for p in entries(from) {
        let dst = to.join(p.file_name().expect("a name"));
        if p.is_dir() {
            copy_dir(&p, &dst);
        } else {
            std::fs::copy(&p, &dst).expect("copy");
        }
    }
}

fn clear_dir(dir: &Path) {
    if dir.exists() {
        std::fs::remove_dir_all(dir)
            .unwrap_or_else(|e| panic!("clear_dir: {}: {e}", dir.display()));
    }
}

/// What `cup check` does for the one board of a stress example: every `.cupp` file of every
/// vendored package and the board file compile, and the netlist is written where `qz` reads it.
fn cup_check(ws: &Path) {
    fn cupp(dir: &Path, out: &mut Vec<PathBuf>) {
        for p in entries(dir) {
            if p.is_dir() {
                cupp(&p, out);
            } else if p.extension().is_some_and(|x| x == "cupp") {
                out.push(p);
            }
        }
    }
    let mut texts: Vec<(String, String, String)> = Vec::new();
    for pkg in entries(&ws.join("pkgs")) {
        let name = pkg
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .into_owned();
        let mut files = Vec::new();
        cupp(&pkg, &mut files);
        files.sort();
        for f in files {
            let rel = f.strip_prefix(ws).expect("under ws");
            let path = rel.display().to_string();
            let text = std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{path}: {e}"));
            texts.push((name.clone(), path, text));
        }
    }
    let packages: Vec<(&str, Source<'_>)> = texts
        .iter()
        .map(|(n, path, text)| (n.as_str(), Source { path, text }))
        .collect();
    let boards: Vec<PathBuf> = entries(&ws.join("board"))
        .into_iter()
        .filter(|p| p.extension().is_some_and(|x| x == "cup"))
        .collect();
    assert_eq!(boards.len(), 1, "one board file");
    let text = std::fs::read_to_string(&boards[0]).expect("the board");
    let source = Source {
        path: "board/example.cup",
        text: &text,
    };
    let c = compile_board(source, &packages).unwrap_or_else(|e| panic!("cup check refused: {e:?}"));
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    let file = format!("{}@{}.board_netlist.lart", c.board, c.rev);
    std::fs::write(run.join(file), regolith_carry::print(&c.carry)).expect("write");
}

fn stress_copy(name: &str) -> PathBuf {
    let ws = scratch_dir(name);
    clear_dir(&ws);
    copy_dir(&examples().join(name), &ws);
    clear_dir(&ws.join(".lithos"));
    cup_check(&ws);
    ws
}

fn qz(ws: &Path, verb: &str, inject: Option<&str>) -> (Option<i32>, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_qz"));
    cmd.arg(verb).current_dir(ws).env_remove("QZ_TEST_INJECT");
    if let Some(i) = inject {
        cmd.env("QZ_TEST_INJECT", i);
    }
    let out = cmd.output().expect("qz runs");
    let all = [out.stdout, out.stderr].concat();
    (
        out.status.code(),
        String::from_utf8_lossy(&all).into_owned(),
    )
}

/// Builds the example and reads the pass line of the self-check.
fn example_passes(name: &str) {
    let ws = stress_copy(name);
    let (code, out) = qz(&ws, "build", None);
    assert_eq!(code, Some(0), "{name}: {out}");
    let n: u32 = out
        .lines()
        .find_map(|l| l.strip_prefix("image self-check: "))
        .and_then(|l| l.strip_suffix(" checks"))
        .unwrap_or_else(|| panic!("{name}: no `image self-check: <n> checks` line in {out}"))
        .parse()
        .expect("a count");
    assert!(n > 0, "{name}: no check ran");
    // The pass changes no grade: the build is still not a release input.
    assert!(out.contains("not a release input:"), "{name}: {out}");
    clear_dir(&ws);
}

#[test]
#[ignore = "C6: the startup generator leaves NMI and HardFault unbound, AN8 refuses (L571)"]
fn the_apogee_fc_image_passes_the_self_check() {
    example_passes("apogee_fc");
}

#[test]
#[ignore = "C6: the startup generator leaves NMI and HardFault unbound, AN8 refuses (L571)"]
fn the_bldc_esc_image_passes_the_self_check() {
    example_passes("bldc_esc");
}

#[test]
#[ignore = "C6: the startup generator leaves NMI and HardFault unbound, AN8 refuses (L571)"]
fn the_blinky_image_passes_the_self_check() {
    example_passes("blinky");
}

#[test]
#[ignore = "C6: the startup generator leaves NMI and HardFault unbound, AN8 refuses (L571)"]
fn the_grow_node_image_passes_the_self_check() {
    example_passes("grow_node");
}

#[test]
#[ignore = "C6: the startup generator leaves NMI and HardFault unbound, AN8 refuses (L571)"]
fn the_quad_fc_image_passes_the_self_check() {
    example_passes("quad_fc");
}

/// Until plan item C6 binds NMI and HardFault, every example is refused by AN8 (L571). Delete
/// this test and un-ignore the five above when C6 lands.
#[test]
fn until_c6_an_example_is_refused_for_its_unbound_fault_slots() {
    let ws = stress_copy("blinky");
    let (code, out) = qz(&ws, "build", None);
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("tool defect: image self-check failed: AN8 FaultWordZero"),
        "{out}"
    );
    clear_dir(&ws);
}

/// N14-L522: a failed check is a tool defect, exit class 3, no image, the line names the rule.
#[test]
fn a_failed_self_check_is_a_tool_defect_and_writes_no_image() {
    let ws = stress_copy("blinky");
    let (code, out) = qz(&ws, "build", Some("corrupt_image"));
    assert_eq!(code, Some(3), "{out}");
    assert!(
        out.contains("tool defect: image self-check failed: AN8 "),
        "{out}"
    );
    assert!(!out.contains("image self-check: "), "{out}");
    assert!(
        !ws.join("derived/quartzite/firmware/@default.elf").exists(),
        "an image was written"
    );
    clear_dir(&ws);
}

// ---------------------------------------------------------------------------------------------
// Mutations of one build (the from-source case e2e/blinky).

struct Img {
    built: Built,
}

fn fr(v: &[(String, Vec<u8>)]) -> Vec<File<'_>> {
    v.iter().map(|(p, b)| File { path: p, bytes: b }).collect()
}

static BUILD: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn blinky() -> Img {
    let _g = BUILD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let c = corpus::find(CaseKind::E2eSource, "blinky").expect("corpus case e2e/blinky");
    let st = corpus::read_source(&c.path).expect("source.toml");
    let read = |p: &String| {
        let f = corpus::repo_root().join(p);
        (
            p.clone(),
            std::fs::read(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display())),
        )
    };
    let sources: Vec<_> = st.sources.iter().map(read).collect();
    let carries: Vec<_> = st.carries.iter().map(read).collect();
    let facts: Vec<_> = st.facts.iter().map(read).collect();
    let refs = |v: &[(String, Vec<u8>)]| -> Vec<(String, Vec<u8>)> { v.to_vec() };
    let (s, k, f) = (refs(&sources), refs(&carries), refs(&facts));
    let program = Symbol::new(st.program.as_str());
    qz::SKIP_LAYOUT.store(true, std::sync::atomic::Ordering::SeqCst);
    let built = build_program(
        &ProgramInput {
            program: &program,
            sources: &fr(&s),
            carries: &fr(&k),
            facts: &fr(&f),
        },
        &native_thumb(),
        thumb(),
    )
    .unwrap_or_else(|e| panic!("e2e/blinky: {e:?}"));
    qz::SKIP_LAYOUT.store(false, std::sync::atomic::Ordering::SeqCst);
    Img { built }
}

impl Img {
    fn facts(&self) -> ImageFacts {
        // Baseline: NMI and HardFault (words 2 and 3) are bound to the reset function. The
        // startup generator binds none yet (plan item C6), so the build itself would be refused.
        let mut f = self
            .built
            .image_facts
            .clone()
            .expect("facts of a Thumb build");
        f.vectors.resize(f.vectors.len().max(3), None);
        let head = f.vectors[0].clone();
        f.vectors[1].clone_from(&head);
        f.vectors[2].clone_from(&head);
        f
    }

    /// The self-check over `elf` (annotation resealed to its hash) and `facts`.
    fn run(&self, elf: &[u8], facts: &ImageFacts) -> Result<u32, Vec<VerifyDefect>> {
        let mut ann = self.built.linked.annotation.clone();
        ann.image = Sha256::from_hex(&lithos_conformance::image::sha256_hex(elf)).expect("a hash");
        verify_image_with(elf, &ann, thumb(), Some(facts)).map(|v| v.checks)
    }

    fn elf(&self) -> Vec<u8> {
        let mut e = self.built.linked.image.elf.clone();
        let t = table_off(&e);
        let reset = u32_at(&e, t + 4);
        put32(&mut e, t + 8, reset);
        put32(&mut e, t + 12, reset);
        e
    }

    fn refused(&self, elf: &[u8], facts: &ImageFacts) -> Vec<VerifyDefect> {
        self.run(elf, facts)
            .expect_err("the self-check must refuse")
    }
}

fn u32_at(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(b[off..off + 4].try_into().expect("4 bytes"))
}

fn put32(b: &mut [u8], off: usize, v: u32) {
    b[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// The file offset of program header `k` field `at` (ELF32: 32 bytes each, from `e_phoff`).
fn ph(b: &[u8], k: usize, at: usize) -> usize {
    u32_at(b, 28) as usize + 32 * k + at
}

/// The file offset of the vector table (the first segment's `p_offset`).
fn table_off(b: &[u8]) -> usize {
    u32_at(b, ph(b, 0, 4)) as usize
}

#[test]
fn the_unmutated_blinky_build_passes() {
    let i = blinky();
    let n = i
        .run(&i.elf(), &i.facts())
        .unwrap_or_else(|d| panic!("{d:?}"));
    assert!(n > 0);
}

fn has(ds: &[VerifyDefect], pred: impl Fn(&VerifyDefect) -> bool) -> bool {
    ds.iter().any(pred)
}

#[test]
fn an8_refuses_a_stack_word_that_is_not_the_stack_top() {
    let i = blinky();
    let mut e = i.elf();
    let t = table_off(&e);
    let w = u32_at(&e, t);
    put32(&mut e, t, w - 4);
    let ds = i.refused(&e, &i.facts());
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN8 {
                word: Some(0),
                why: An8::StackWord
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an8_refuses_a_stack_top_outside_ram() {
    let i = blinky();
    let mut f = i.facts();
    for r in &mut f.regions {
        r.ram = false;
    }
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN8 {
                word: Some(0),
                why: An8::StackWord
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an8_refuses_a_reset_word_without_the_thumb_bit() {
    let i = blinky();
    let mut e = i.elf();
    let t = table_off(&e);
    let w = u32_at(&e, t + 4);
    put32(&mut e, t + 4, w & !1);
    let ds = i.refused(&e, &i.facts());
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN8 {
                word: Some(1),
                why: An8::ResetWord
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an8_refuses_a_reset_word_that_is_not_a_block_address() {
    let i = blinky();
    let mut e = i.elf();
    let t = table_off(&e);
    let w = u32_at(&e, t + 4);
    put32(&mut e, t + 4, w + 2);
    let ds = i.refused(&e, &i.facts());
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN8 { word: Some(1), .. }
        )),
        "{ds:?}"
    );
}

#[test]
fn an8_refuses_a_handler_word_of_another_function() {
    let i = blinky();
    let f = i.facts();
    let mut e = i.elf();
    let t = table_off(&e);
    // Find a handler slot (not the reset word) and point it at the reset function.
    let k = f
        .vectors
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, v)| v.is_some())
        .map(|(k, _)| k + 1)
        .expect("blinky binds a handler");
    let reset = u32_at(&e, t + 4);
    put32(&mut e, t + 4 * k, reset + 4);
    let ds = i.refused(&e, &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN8 {
                why: An8::HandlerWord,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an8_refuses_a_zero_fault_word_even_with_unbound_vector_trap_unchecked() {
    let i = blinky();
    let f = i.facts();
    assert!(f.unchecked.iter().any(|u| u == "unbound_vector_trap"));
    let mut e = i.elf();
    let t = table_off(&e);
    put32(&mut e, t + 8, 0);
    let ds = i.refused(&e, &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN8 { word: Some(2), .. }
        )),
        "{ds:?}"
    );
}

#[test]
fn an8_refuses_a_non_zero_word_in_an_unnamed_slot() {
    let i = blinky();
    let mut f = i.facts();
    let slot = 1;
    assert!(
        f.vectors[slot].is_some(),
        "the baseline binds the fault slots"
    );
    f.vectors[slot] = None;
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN8 {
                why: An8::UnnamedWord,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an8_refuses_a_table_not_at_the_boot_fetch_address() {
    let i = blinky();
    let mut f = i.facts();
    f.boot_fetch = f.boot_fetch.map(|a| a + 0x100);
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN8 {
                word: None,
                why: An8::TableMisplaced
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an8_refuses_a_table_shorter_than_the_plan() {
    let i = blinky();
    let mut f = i.facts();
    f.vectors.extend(std::iter::repeat_n(None, 4096));
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN8 {
                word: None,
                why: An8::TableShort
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an9_refuses_a_plan_whose_entry_is_not_the_one_the_reset_path_calls() {
    let i = blinky();
    let mut f = i.facts();
    f.entry = f.vectors.iter().flatten().next().expect("a root").clone();
    f.entry = Symbol::new("not_the_entry");
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN9 {
                why: An9::EntryMissing,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an9_refuses_an_init_step_the_reset_path_does_not_run() {
    let i = blinky();
    let mut f = i.facts();
    let extra = f
        .init
        .first()
        .cloned()
        .unwrap_or(quartzite_emit::ImageInit {
            copy: false,
            region: f
                .regions
                .iter()
                .find(|r| r.ram)
                .expect("a RAM region")
                .name
                .clone(),
        });
    f.init.push(extra.clone());
    f.init.push(extra);
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(d, VerifyDefect::AN9 { .. })),
        "{ds:?}"
    );
}

#[test]
fn an9_refuses_an_early_call_the_plan_names_and_the_image_lacks() {
    let i = blinky();
    let mut f = i.facts();
    f.early = Some(Symbol::new("not_called_early"));
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN9 {
                why: An9::EarlyMissing,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an9_refuses_an_init_bound_that_is_not_the_words_of_the_extent() {
    let i = blinky();
    let mut f = i.facts();
    let key = f
        .map
        .extents
        .keys()
        .find(|(_, k)| *k == SectionKind::Bss)
        .cloned();
    let Some(key) = key else {
        return; // an image with no `bss` extent has no zero loop to disagree with
    };
    f.map.extents.get_mut(&key).expect("extent").hi += 4;
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN9 {
                why: An9::InitBound,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an10_refuses_a_segment_outside_every_region() {
    let i = blinky();
    let mut f = i.facts();
    f.regions.retain(|r| !r.code);
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN10 {
                why: An10::NoRegion,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an10_refuses_an_execute_flag_outside_a_code_region() {
    let i = blinky();
    let mut f = i.facts();
    for r in &mut f.regions {
        r.code = false;
    }
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN10 {
                why: An10::ExecOutsideCode,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an10_refuses_segments_that_overlap() {
    let i = blinky();
    let mut e = i.elf();
    // p_memsz of the first segment past the start of the second.
    let va1 = u32_at(&e, ph(&e, 1, 8));
    let va0 = u32_at(&e, ph(&e, 0, 8));
    let at = ph(&e, 0, 20);
    put32(&mut e, at, va1 - va0 + 4);
    let ds = i.refused(&e, &i.facts());
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN10 {
                why: An10::Overlap,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an10_refuses_a_data_load_image_outside_the_copy_region() {
    let i = blinky();
    let mut f = i.facts();
    let key = f
        .map
        .extents
        .iter()
        .find(|((_, k), x)| *k == SectionKind::Data && x.hi > x.lo)
        .map(|(k, _)| k.clone());
    let Some(key) = key else {
        return; // no non-empty `data` extent in this image
    };
    f.map.extents.get_mut(&key).expect("extent").load = Some(0xF000_0000);
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN10 {
                why: An10::DataLoadRegion,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an11_refuses_a_misaligned_extent() {
    let i = blinky();
    let mut f = i.facts();
    f.map.stack.lo += 1;
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN11 {
                why: An11::Misaligned,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an11_refuses_an_extent_outside_ram() {
    let i = blinky();
    let mut f = i.facts();
    f.map.stack.hi += 0x1000_0000;
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN11 {
                why: An11::NotInRam,
                ..
            }
        )),
        "{ds:?}"
    );
}

#[test]
fn an11_refuses_overlapping_extents() {
    let i = blinky();
    let mut f = i.facts();
    let live = f
        .map
        .extents
        .iter()
        .find(|((_, k), x)| {
            matches!(
                k,
                SectionKind::Data | SectionKind::Bss | SectionKind::Noinit
            ) && x.hi > x.lo
        })
        .map(|(_, x)| *x);
    let mut s = f.map.stack;
    if let Some(x) = live {
        s.lo = x.lo;
        s.hi = x.hi;
    } else {
        // no non-empty RAM extent besides the stack: overlap two copies of the stack
        f.map
            .extents
            .insert((Symbol::new("ram"), SectionKind::Bss), s);
    }
    f.map.stack = s;
    let ds = i.refused(&i.elf(), &f);
    assert!(
        has(&ds, |d| matches!(
            d,
            VerifyDefect::AN11 {
                why: An11::Overlap,
                ..
            }
        )),
        "{ds:?}"
    );
}
