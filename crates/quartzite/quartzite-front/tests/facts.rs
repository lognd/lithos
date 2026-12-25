//! Rows 79 and 80 of the slice 2 plan (section 7 F): the fact compiler of quartzite 16.1b over the
//! G474 fixture set (`conformance/quartzite/_fixtures/g4/`, N14-Q246) and the refused-form files
//! (`conformance/quartzite/_toolchain/src/facts_unsupported/`). Every expected value below is the
//! one the fixture file states.

// Fixture names are lower case by repository rule.
#![allow(clippy::case_sensitive_file_extension_comparisons)]

use std::path::{Path, PathBuf};

use quartzite_front::{
    Access, DeadSegment, FactDb, FieldRef, File, FrontDefect, FrontFailure, IdleMode, Init,
    Masking, Panic, PwmCap, RevisionId, SeqRef, SeqStep, SeqTarget, SeqValue, TaskLevel, TimeCap,
    WatchdogStart, compile_facts,
};
use regolith_diag::Symbol;
use regolith_num::Exact;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn s(x: &str) -> Symbol {
    Symbol::new(x)
}

fn fref(p: &str, r: &str, f: Option<&str>) -> FieldRef {
    FieldRef {
        peripheral: s(p),
        reg: s(r),
        field: f.map(s),
    }
}

fn sref(p: &str, q: &str) -> SeqRef {
    SeqRef {
        peripheral: s(p),
        sequence: s(q),
    }
}

/// The fact list of the `e2e/blinky` case, in the order its `source.toml` states.
fn blinky_fact_paths() -> Vec<String> {
    let toml = std::fs::read_to_string(
        root().join("conformance/quartzite/_toolchain/e2e/blinky/source.toml"),
    )
    .expect("source.toml of e2e/blinky");
    let start = toml.find("\nfacts = [").expect("a facts key");
    toml[start..]
        .split('"')
        .skip(1)
        .step_by(2)
        .take_while(|p| p.ends_with(".qzp") || p.ends_with(".qzf"))
        .map(str::to_owned)
        .collect()
}

fn read(paths: &[String]) -> Vec<(String, Vec<u8>)> {
    paths
        .iter()
        .map(|p| {
            (
                p.clone(),
                std::fs::read(root().join(p)).unwrap_or_else(|e| panic!("{p}: {e}")),
            )
        })
        .collect()
}

fn compile(files: &[(String, Vec<u8>)]) -> Result<FactDb, FrontFailure> {
    let fs: Vec<File<'_>> = files
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    compile_facts(&fs)
}

fn g4() -> FactDb {
    match compile(&read(&blinky_fact_paths())) {
        Ok(db) => db,
        Err(e) => panic!("the g4 set does not compile: {e:?}"),
    }
}

fn hz(n: i64) -> Exact {
    Exact::from_int(n)
}

#[test]
fn a_fact_form_outside_the_subset_is_unsupported_naming_it() {
    let dir = "conformance/quartzite/_toolchain/src/facts_unsupported";
    let mut names: Vec<String> = std::fs::read_dir(root().join(dir))
        .expect("the refused-form files")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(names.len() >= 4, "{names:?}");
    let g4 = blinky_fact_paths();
    for file in names {
        let form = file.split('.').next().expect("a stem").to_owned();
        let path = format!("{dir}/{file}");
        // Alone, then in the g4 set: in place of the part facet for a `.qzf`, beside it for a `.qzp`.
        let alone = vec![path.clone()];
        let mut with: Vec<String> = g4.clone();
        if file.ends_with(".qzf") {
            with.retain(|p| !p.ends_with(".qzf"));
        }
        with.push(path.clone());
        for set in [alone, with] {
            match compile(&read(&set)) {
                // Located since F5 (N14-L417); row 125 of slice 3 checks the place.
                Err(FrontFailure::Defect(FrontDefect::UnsupportedAt(r))) => {
                    assert!(
                        r.form == form && r.span.file == path,
                        "{path}: refusal `{r}` does not name `{form}` in its file"
                    );
                }
                Err(e) => panic!("{path}: {e:?}, not Unsupported"),
                Ok(_) => panic!("{path}: accepted"),
            }
        }
    }
}

#[test]
#[allow(clippy::too_many_lines)] // one block per query of plan 3.2
fn the_g4_fact_files_answer_the_blinky_queries() {
    let db = g4();

    // Architecture, cortex_m4.qzp.
    let a = db.arch();
    assert_eq!(a.name, s("cortex_m4"));
    assert_eq!(a.isa, s("thumbv7em"));
    assert_eq!(a.masking, Masking::Threshold);
    assert_eq!(a.task_level, TaskLevel::Pended);
    assert_eq!(a.atomic_width, 32);
    assert_eq!(a.extent_align, 4);
    assert_eq!(a.entry_return, 0xFFFF_FFF9);
    assert_eq!(a.vector_base, Some(fref("scb", "VTOR", None)));
    assert_eq!(a.level_bits, 8);
    assert_eq!(
        a.idle,
        vec![(s("wfi"), IdleMode::Wait), (s("loop"), IdleMode::Spin)]
    );
    // The `instructions` rows a backend may use (N14-Q287); a divide states a band of cycles; the long multiplies `smull` and `smlal` (the 32x32 to 64 widening product the fixed-point lowering emits) are one cycle.
    let rows: Vec<_> = a
        .instructions
        .iter()
        .map(|i| (i.row.as_str(), i.cycles_lo, i.cycles_hi))
        .collect();
    assert_eq!(
        rows,
        [
            ("muls", 1, 1),
            ("sdiv", 2, 12),
            ("udiv", 2, 12),
            ("smull", 1, 1),
            ("smlal", 1, 1),
            // the cycle rows of the lock region estimate (N14-L468), not verified against the TRM text
            ("ldr", 2, 2),
            ("str", 2, 2),
            ("alu", 1, 1),
            ("b", 2, 4),
            ("mrs", 2, 2),
            ("msr", 2, 2)
        ]
    );

    // Regions and the image slot.
    let flash = db.region(&s("flash")).expect("region flash");
    assert_eq!(
        (flash.space.as_str(), flash.space_bits, flash.lo, flash.hi),
        ("flash", 32, 0x0800_0000, 0x0808_0000)
    );
    assert_eq!(flash.caps, vec![s("rx")]);
    let sram = db.region(&s("sram1")).expect("region sram1");
    assert_eq!(
        (sram.space.as_str(), sram.lo, sram.hi),
        ("data", 0x2000_0000, 0x2001_4000)
    );
    assert_eq!(
        sram.caps,
        vec![s("rw"), s("cacheable"), s("dma(dma1, dma2)")]
    );
    let app = db.image(&s("app")).expect("image.app");
    assert_eq!(
        (app.region.as_str(), app.lo, app.hi),
        ("flash", 0x0800_0000, 0x0808_0000)
    );
    assert!(db.region(&s("sram2")).is_none());

    // The interrupt table: core rows from the architecture, part rows from the facet.
    let pendsv = db.vector(&s("pendsv")).expect("pendsv");
    assert_eq!(pendsv.word, 14);
    assert_eq!(pendsv.level, Some(fref("scb", "SHPR3", Some("PRI_14"))));
    assert_eq!(pendsv.pend, Some(sref("scb", "pend_pendsv")));
    assert_eq!(pendsv.enable, None);
    let tim6 = db.vector(&s("tim6")).expect("tim6");
    assert_eq!(tim6.word, 70);
    assert_eq!(tim6.level, Some(fref("nvic", "IPR13", Some("PRI_54"))));
    assert_eq!(tim6.enable, Some(fref("nvic", "ISER1", Some("SETENA_54"))));
    assert_eq!(tim6.pend, None);
    assert_eq!(db.vector(&s("tim7")).expect("tim7").word, 71);
    for (n, word, irq) in [(0, 101, 85), (1, 102, 86), (2, 103, 87), (3, 104, 88)] {
        let v = db.vector(&s(&format!("spare({n})"))).expect("spare");
        assert_eq!(v.word, word);
        assert_eq!(v.pend, Some(sref("nvic", &format!("pend_{irq}"))));
    }
    assert_eq!(db.vector(&s("reset")).expect("reset").word, 1);
    assert_eq!(db.vector_words(), 105);
    // level.bits 8, priority_bits 4: level k is k << 4, sixteen levels.
    assert_eq!(db.level_value(0), Some(0));
    assert_eq!(db.level_value(1), Some(0x10));
    assert_eq!(db.level_value(15), Some(0xF0));
    assert_eq!(db.level_value(16), None);

    // Peripherals.
    let t6 = db.peripheral(&s("tim6")).expect("tim6");
    assert_eq!(
        (t6.block.as_str(), t6.space.as_str(), t6.base),
        ("TIM_BASIC", "data", 0x4000_1000)
    );
    assert_eq!(t6.extent, (0x4000_1000, 0x4000_1030));
    assert_eq!(
        t6.time_source,
        vec![TimeCap::Counter { width: 16 }, TimeCap::PeriodIrq]
    );
    assert_eq!(t6.vector, Some(s("tim6")));
    assert_eq!(t6.gate, Some(fref("rcc", "APB1ENR1", Some("TIM6EN"))));
    assert_eq!(t6.kernel, Some(s("timer")));
    let t7 = db.peripheral(&s("tim7")).expect("tim7");
    assert_eq!(
        (t7.base, t7.gate.clone()),
        (0x4000_1400, Some(fref("rcc", "APB1ENR1", Some("TIM7EN"))))
    );
    let w = db.peripheral(&s("iwdg")).expect("iwdg");
    assert_eq!(
        (w.block.as_str(), w.base, w.extent.1),
        ("IWDG_V1", 0x4000_3000, 0x4000_3014)
    );
    assert_eq!(
        (w.start, w.kernel.clone()),
        (Some(WatchdogStart::Software), Some(s("lsi")))
    );
    let pa = db.peripheral(&s("gpioa")).expect("gpioa");
    assert_eq!(
        (pa.block.as_str(), pa.base, pa.extent.1),
        ("GPIO_V2", 0x4800_0000, 0x4800_0028)
    );
    assert_eq!(pa.gate, Some(fref("rcc", "AHB2ENR", Some("GPIOAEN"))));
    let rcc = db.peripheral(&s("rcc")).expect("rcc");
    assert_eq!(
        (rcc.block.as_str(), rcc.base, rcc.extent.1),
        ("RCC_G4", 0x4002_1000, 0x4002_1098)
    );
    let fi = db.peripheral(&s("flash_if")).expect("flash_if");
    assert_eq!((fi.block.as_str(), fi.base), ("FLASH_G4", 0x4002_2000));
    let scb = db.peripheral(&s("scb")).expect("scb");
    assert_eq!(
        (scb.block.as_str(), scb.base, scb.extent.1),
        ("SCB", 0xE000_ED00, 0xE000_ED24)
    );
    let nvic = db.peripheral(&s("nvic")).expect("nvic");
    assert_eq!((nvic.base, nvic.extent.1), (0xE000_E100, 0xE000_EF04));

    // Register layouts: offsets, widths, field positions from bit 0, access words.
    let sr = db
        .register(&s("TIM_BASIC"), &s("SR"))
        .expect("TIM_BASIC.SR");
    assert_eq!((sr.offset, sr.bits, sr.access), (0x10, 32, None));
    assert_eq!(sr.fields.len(), 1);
    assert_eq!(
        (
            sr.fields[0].name.as_str(),
            sr.fields[0].lo,
            sr.fields[0].bits,
            sr.fields[0].access
        ),
        ("UIF", 0, 1, Access::W0c)
    );
    // ~1GCJYXK: RM0440 Rev 9 32.4.6 to 32.4.8, PSC[15:0], ARR[19:0] (ARR[19:16] reserved while
    // DITHEN = 0), CNT[15:0] with UIFCPY at bit 31; the fixture had each as one 32-bit word.
    let field = |reg: &str| {
        let r = db
            .register(&s("TIM_BASIC"), &s(reg))
            .expect("TIM_BASIC register");
        let f: Vec<(&str, u8, u8, Access)> = r
            .fields
            .iter()
            .map(|f| (f.name.as_str(), f.lo, f.bits, f.access))
            .collect();
        (r.offset, f)
    };
    assert_eq!(field("PSC"), (0x28, vec![("PSC", 0, 16, Access::Rw)]));
    assert_eq!(field("ARR"), (0x2C, vec![("ARR", 0, 20, Access::Rw)]));
    assert_eq!(
        field("CNT"),
        (
            0x24,
            vec![("CNT", 0, 16, Access::Rw), ("UIFCPY", 31, 1, Access::Ro)]
        )
    );
    let cr1 = db
        .register(&s("TIM_BASIC"), &s("CR1"))
        .expect("TIM_BASIC.CR1");
    let lows: Vec<(&str, u8)> = cr1.fields.iter().map(|f| (f.name.as_str(), f.lo)).collect();
    assert_eq!(
        lows,
        vec![("CEN", 0), ("UDIS", 1), ("URS", 2), ("OPM", 3), ("ARPE", 7)]
    );
    let kr = db.register(&s("IWDG_V1"), &s("KR")).expect("IWDG_V1.KR");
    assert_eq!((kr.fields[0].bits, kr.fields[0].access), (16, Access::Wo));
    let bsrr = db
        .register(&s("GPIO_V2"), &s("BSRR"))
        .expect("GPIO_V2.BSRR");
    assert_eq!((bsrr.offset, bsrr.access), (0x18, Some(Access::Wo)));
    let iser1 = db.register(&s("NVIC"), &s("ISER1")).expect("NVIC.ISER1");
    let f54 = iser1
        .fields
        .iter()
        .find(|f| f.name == s("SETENA_54"))
        .expect("SETENA_54");
    assert_eq!((f54.lo, f54.access), (22, Access::W1s));
    let icsr = db.register(&s("SCB"), &s("ICSR")).expect("SCB.ICSR");
    let icsr_f = |n: &str| {
        let f = icsr
            .fields
            .iter()
            .find(|f| f.name == s(n))
            .expect("ICSR field");
        (f.lo, f.access)
    };
    // ~1GCJYXK: DDI0403E.e B3.2.4, PENDSVCLR bit 27 "is write only" (writing 1 removes the
    // pending state of PendSV, it sets nothing).
    assert_eq!(icsr_f("PENDSVSET"), (28, Access::W1s));
    assert_eq!(icsr_f("PENDSVCLR"), (27, Access::Wo));
    let csr = db.register(&s("RCC_G4"), &s("CSR")).expect("RCC_G4.CSR");
    let at = |n: &str| {
        csr.fields
            .iter()
            .find(|f| f.name == s(n))
            .expect("CSR field")
            .lo
    };
    assert_eq!((at("RMVF"), at("BORRSTF"), at("IWDGRSTF")), (23, 27, 29));
    assert!(db.register(&s("TIM_BASIC"), &s("CCR1")).is_none());

    // Sequences of the step subset.
    let t = |reg: &str, field: Option<&str>| SeqTarget {
        param: 0,
        reg: s(reg),
        field: field.map(s),
    };
    let sp = db
        .sequence(&s("TIM_BASIC"), &s("start_periodic"))
        .expect("start_periodic");
    assert_eq!(sp.params, vec![s("t"), s("psc"), s("arr")]);
    assert_eq!(
        sp.steps,
        vec![
            SeqStep::Write {
                target: t("PSC", None),
                value: SeqValue::Param(1)
            },
            SeqStep::Write {
                target: t("ARR", None),
                value: SeqValue::Param(2)
            },
            // ~NE3CGSC: an update event loads PSC into the active prescaler (RM0440 32.4.7); URS
            // first, so it sets no UIF (32.3.5), and UIF cleared before UIE.
            SeqStep::Write {
                target: t("CR1", Some("URS")),
                value: SeqValue::Bool(true)
            },
            SeqStep::Write {
                target: t("EGR", Some("UG")),
                value: SeqValue::Bool(true)
            },
            SeqStep::Write {
                target: t("SR", Some("UIF")),
                value: SeqValue::Bool(false)
            },
            SeqStep::Write {
                target: t("DIER", Some("UIE")),
                value: SeqValue::Bool(true)
            },
            SeqStep::Write {
                target: t("CR1", Some("CEN")),
                value: SeqValue::Bool(true)
            },
        ]
    );
    let cu = db
        .sequence(&s("TIM_BASIC"), &s("clear_update"))
        .expect("clear_update");
    assert_eq!(
        cu.steps,
        vec![SeqStep::Write {
            target: t("SR", Some("UIF")),
            value: SeqValue::Bool(false)
        }]
    );
    let kick = db.sequence(&s("IWDG_V1"), &s("kick")).expect("kick");
    assert_eq!(
        kick.steps,
        vec![SeqStep::Write {
            target: t("KR", Some("KEY")),
            value: SeqValue::Int(0xAAAA)
        }]
    );
    // ~NE3CGSC: the refresh waits for PVU then RVU (RM0440 35.3.2 step 5).
    let st = &db
        .sequence(&s("IWDG_V1"), &s("start"))
        .expect("start")
        .steps;
    assert_eq!(st.len(), 7);
    for (k, f) in [(4, "PVU"), (5, "RVU")] {
        assert!(
            matches!(&st[k], SeqStep::Await { target, equals: SeqValue::Bool(false), .. }
                if *target == t("SR", Some(f))),
            "start step {k}: await SR.{f} == false"
        );
    }
    let pp = db
        .sequence(&s("SCB"), &s("pend_pendsv"))
        .expect("pend_pendsv");
    assert_eq!(
        pp.steps,
        vec![SeqStep::Write {
            target: t("ICSR", Some("PENDSVSET")),
            value: SeqValue::Bool(true)
        }]
    );
    let p85 = db.sequence(&s("NVIC"), &s("pend_85")).expect("pend_85");
    assert_eq!(
        p85.steps,
        vec![SeqStep::Write {
            target: t("STIR", Some("INTID")),
            value: SeqValue::Int(85)
        }]
    );
    let set = db.sequence(&s("GPIO_V2"), &s("set")).expect("set");
    assert_eq!(
        set.steps,
        vec![SeqStep::Write {
            target: t("BSRR", None),
            value: SeqValue::Shl(Box::new(SeqValue::Int(1)), Box::new(SeqValue::Param(1)))
        }]
    );
    let clear = db.sequence(&s("GPIO_V2"), &s("clear")).expect("clear");
    let shifted = SeqValue::Add(Box::new(SeqValue::Param(1)), Box::new(SeqValue::Int(16)));
    assert_eq!(
        clear.steps,
        vec![SeqStep::Write {
            target: t("BSRR", None),
            value: SeqValue::Shl(Box::new(SeqValue::Int(1)), Box::new(shifted))
        }]
    );
    let art = db
        .sequence(&s("FLASH_G4"), &s("art_i_on"))
        .expect("art_i_on");
    assert_eq!(
        art.steps,
        vec![SeqStep::Write {
            target: t("ACR", Some("ICEN")),
            value: SeqValue::Bool(true)
        }]
    );
    let pll = db
        .sequence(&s("RCC_G4"), &s("sysclk_pll_170"))
        .expect("sysclk_pll_170");
    let waits: Vec<&SeqStep> = pll
        .steps
        .iter()
        .filter(|x| matches!(x, SeqStep::Await { .. }))
        .collect();
    assert_eq!(
        waits[0],
        &SeqStep::Await {
            target: t("CR", Some("PLLRDY")),
            equals: SeqValue::Bool(true),
            within_s: Exact::ratio(1, 500).expect("2ms")
        }
    );
    // A register read and `&`, `|`, `~`, `*`, and a field passed as a parameter, are in the step
    // subset since the IC-QZ bump ~QN4FGE8 (gap reported by ~DPN59TS); see the test below.
    assert!(db.sequence(&s("GPIO_V2"), &s("mode_output")).is_some());
    assert!(db.sequence(&s("RCC_G4"), &s("enable")).is_some());

    // Caches, reset cause, the solved clock, the runtime default.
    assert_eq!(
        db.cache(&s("art_i")).expect("art_i").on,
        sref("flash_if", "art_i_on")
    );
    assert_eq!(
        db.cache(&s("art_d")).expect("art_d").on,
        sref("flash_if", "art_d_on")
    );
    let names: Vec<&str> = db.caches().iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        ["art_i", "art_d"],
        "the part's caches in the order written"
    );
    let rc = db.reset_cause().expect("reset_cause");
    assert_eq!(rc.read, fref("rcc", "CSR", None));
    assert_eq!(rc.clear, Some(fref("rcc", "CSR", Some("RMVF"))));
    assert_eq!(
        rc.map,
        vec![
            (s("BORRSTF"), s("PowerOn")),
            (s("IWDGRSTF"), s("Watchdog")),
            (s("SFTRSTF"), s("Software")),
            (s("PINRSTF"), s("External")),
        ]
    );
    let plan = db.clock_plan(&hz(170_000_000)).expect("run_170mhz");
    assert_eq!(plan.name, s("run_170mhz"));
    assert_eq!(plan.apply[0].peripheral, s("rcc"));
    let timer = plan
        .clocks
        .iter()
        .find(|c| c.name == s("timer"))
        .expect("timer");
    assert_eq!(
        (timer.lo_hz.clone(), timer.hi_hz.clone()),
        (hz(170_000_000), hz(170_000_000))
    );
    let lsi = plan
        .clocks
        .iter()
        .find(|c| c.name == s("lsi"))
        .expect("lsi");
    assert_eq!(
        (lsi.lo_hz.clone(), lsi.hi_hz.clone()),
        (hz(29_500), hz(34_000)),
        "~1GCJYXK: DS12288 Rev 6 5.3.8 Table 45, fLSI over VDD 1.62 to 3.6 V and -40 to 125 C"
    );
    let missing = db.clock_plan(&hz(16_000_000)).expect_err("no 16 MHz entry");
    assert_eq!(missing[0].code().to_string(), "Q07121");

    let rt = db.runtime_default().expect("runtime_default");
    let tick = rt.tick.as_ref().expect("tick");
    assert_eq!(
        (tick.timer.clone(), tick.hz.clone()),
        (s("tim6"), hz(1_000))
    );
    assert_eq!(rt.dispatch, vec![s("pendsv"), s("spare(0)")]);
    assert_eq!(rt.budget_timer, Some(s("tim7")));
    assert_eq!(rt.stack, Some((s("sram1"), 0x7000, 0x8000)));
    assert_eq!(rt.frames, Some(s("sram1")));
    assert_eq!(
        rt.init,
        vec![
            Init::Zero { kind: s("bss") },
            Init::Copy {
                kind: s("data"),
                from: s("flash")
            }
        ]
    );
    assert_eq!(rt.vectors, Some(s("app")));
    assert_eq!(rt.cache, Some(vec![s("art_i"), s("art_d")]));
    assert_eq!(rt.idle, Some(IdleMode::Wait));
    assert_eq!(rt.fpu.map(|f| f.save_in_isr), Some(false));
    assert_eq!(rt.panic, Some(Panic::ResetAfterBlackbox));
    assert!(rt.timing.is_some());
    assert!(rt.span.file.ends_with("stm32g474.qzf"));
}

#[test]
fn equal_fact_files_compile_to_equal_answers() {
    let a = format!("{:?}", g4());
    let b = format!("{:?}", g4());
    assert_eq!(a, b);
}

#[test]
fn a_reference_no_file_states_is_hardware_absent() {
    let mut files = read(&blinky_fact_paths());
    // Drop the GPIO block: the part's `gpioa` row names a block no file states.
    files.retain(|(p, _)| !p.ends_with("gpio_v2.qzp"));
    match compile(&files) {
        Err(FrontFailure::User(d)) => {
            assert!(d.iter().all(|d| d.code().to_string() == "Q07009"), "{d:?}");
        }
        other => panic!("{other:?}"),
    }
}

/// Ticket ~QN4FGE8 (IC-QZ bump for N14-Q253, N14-Q254, N14-Q256): the whole `apply` list, the
/// settle count, the divider table and the read-modify-write and field-parameter sequences are
/// answered by the public queries.
#[test]
#[allow(clippy::too_many_lines)] // one block per gap the bump closes
fn the_ic_qz_bump_answers_apply_settle_divide_and_every_g4_sequence() {
    let db = g4();
    let plan = db.clock_plan(&hz(170_000_000)).expect("run_170mhz");
    assert_eq!(
        plan.apply,
        vec![
            sref("rcc", "ahb_div2"),
            sref("pwr", "boost_on"),
            sref("flash_if", "latency_4ws"),
            sref("rcc", "sysclk_pll_170"),
            sref("rcc", "ahb_div1"),
        ]
    );
    let pll = db
        .sequence(&s("RCC_G4"), &s("sysclk_pll_170"))
        .expect("sysclk_pll_170");
    assert_eq!(pll.settle, Some(170));
    assert_eq!(pll.steps.len(), 9);
    assert_eq!(
        db.sequence(&s("RCC_G4"), &s("ahb_div2"))
            .expect("ahb_div2")
            .settle,
        None
    );

    let d = db
        .divide(&s("IWDG_V1"), &s("prescaler"))
        .expect("the prescaler divide");
    assert_eq!((d.reg.clone(), d.field.clone()), (s("PR"), s("PR")));
    assert_eq!(d.by, vec![4, 8, 16, 32, 64, 128, 256, 256]);
    assert!(db.divide(&s("IWDG_V1"), &s("reload")).is_none());

    // rcc_g4.qzp `enable(r, field) { steps { field = true; } }`.
    let en = db.sequence(&s("RCC_G4"), &s("enable")).expect("enable");
    assert_eq!(en.params, vec![s("r"), s("field")]);
    assert_eq!(
        en.steps,
        vec![SeqStep::WriteParam {
            param: 1,
            value: SeqValue::Bool(true)
        }]
    );

    // gpio_v2.qzp: the read-modify-writes of MODER.
    let b = Box::new;
    let moder = || SeqTarget {
        param: 0,
        reg: s("MODER"),
        field: None,
    };
    let at = |k: u64| {
        SeqValue::Shl(
            b(SeqValue::Int(k)),
            b(SeqValue::Mul(b(SeqValue::Int(2)), b(SeqValue::Param(1)))),
        )
    };
    let mo = db
        .sequence(&s("GPIO_V2"), &s("mode_output"))
        .expect("mode_output");
    assert_eq!(
        mo.steps,
        vec![SeqStep::Write {
            target: moder(),
            value: SeqValue::Or(
                b(SeqValue::And(
                    b(SeqValue::Read(moder())),
                    b(SeqValue::Not(b(at(0b11))))
                )),
                b(at(0b01))
            )
        }]
    );
    let ma = db
        .sequence(&s("GPIO_V2"), &s("mode_analog"))
        .expect("mode_analog");
    assert_eq!(
        ma.steps,
        vec![SeqStep::Write {
            target: moder(),
            value: SeqValue::Or(b(SeqValue::Read(moder())), b(at(0b11)))
        }]
    );

    // Every sequence of every g4 block file is answered: none is refused any more.
    for (block, names) in [
        (
            "RCC_G4",
            &["enable", "ahb_div2", "sysclk_pll_170", "ahb_div1"][..],
        ),
        (
            "GPIO_V2",
            &["mode_output", "mode_analog", "set", "clear"][..],
        ),
        ("PWR_G4", &["boost_on"][..]),
        ("FLASH_G4", &["art_i_on", "art_d_on", "latency_4ws"][..]),
    ] {
        for n in names {
            assert!(db.sequence(&s(block), &s(n)).is_some(), "{block}.{n}");
        }
    }
}

/// N14-Q256: the facet states the part identities it is for; `part` is the first.
#[test]
fn the_facet_states_its_part_identity() {
    let db = g4();
    assert_eq!(db.part(), &s("lib.st.stm32g474ceu6"));
    assert!(db.is_for(&s("lib.st.stm32g474ceu6")));
    assert!(!db.is_for(&s("lib.st.stm32g474ret6")));
    assert!(!db.is_for(&s("stm32g474")));

    // Without the entry the facet names no part: `Q07009 hardware_absent`.
    let mut files = read(&blinky_fact_paths());
    for (p, bytes) in &mut files {
        if p.ends_with(".qzf") {
            let text = String::from_utf8(bytes.clone()).expect("ASCII");
            let kept: Vec<&str> = text.lines().filter(|l| !l.starts_with("part:")).collect();
            assert_ne!(
                kept.len(),
                text.lines().count(),
                "the facet has a part line"
            );
            *bytes = kept.join("\n").into_bytes();
        }
    }
    match compile(&files) {
        Err(FrontFailure::User(d)) => {
            assert_eq!(d.len(), 1, "{d:?}");
            assert_eq!(d[0].code().to_string(), "Q07009");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_pwm_timer_its_grid_and_its_pins_are_facts() {
    let db = g4();
    let tim1 = db.peripheral(&s("tim1")).expect("tim1");
    assert_eq!(
        tim1.pwm,
        [
            PwmCap::Channels(4),
            PwmCap::Complementary(4),
            PwmCap::Center,
            PwmCap::Break,
            PwmCap::Repeat { width: 16 },
        ]
    );
    assert_eq!(
        tim1.vectors,
        [(s("update"), s("tim1_up")), (s("break"), s("tim1_brk"))]
    );
    assert_eq!(db.vector(&s("tim1_up")).map(|v| v.word), Some(41));
    let grid = db.dead_time(&s("TIM_ADV")).expect("dead_time");
    assert_eq!((grid.reg.as_str(), grid.field.as_str()), ("BDTR", "DTG"));
    let seg = |code_lo, code_hi, first, step| DeadSegment {
        code_lo,
        code_hi,
        first,
        step,
    };
    assert_eq!(grid.segments[1], seg(128, 191, 128, 2));
    assert_eq!(grid.segments.len(), 4);
    assert_eq!(db.pin_af(&s("pb15"), &s("tim1.ch3n")), Some(4));
    assert_eq!(db.pin_af(&s("pa5"), &s("tim1.ch1")), None);
    for name in [
        "start",
        "center",
        "repeat",
        "channel1",
        "channel4_pair",
        "outputs_on",
        "duty1",
        "duty4",
        "break_off",
    ] {
        assert!(db.sequence(&s("TIM_ADV"), &s(name)).is_some(), "{name}");
    }
    for name in ["mode_af", "mode_af_high"] {
        assert!(db.sequence(&s("GPIO_V2"), &s(name)).is_some(), "{name}");
    }
}

/// Decision N14-Q290 (16.1b): the `results` record names where a conversion's counts are read.
#[test]
fn the_adc_block_states_where_its_results_are_read() {
    let db = g4();
    let r = db.results(&s("ADC_V2")).expect("the results record");
    let names: Vec<&str> = r.triggered.iter().map(Symbol::as_str).collect();
    assert_eq!(names, ["JDR1", "JDR2", "JDR3", "JDR4"]);
    assert_eq!(
        (r.continuous.0.as_str(), r.continuous.1.as_str()),
        ("DR", "RDATA")
    );
    // the injected group is the claim's group: the end-of-group event is JEOS.
    let eos = db.generator(&s("ADC_V2"), &s("eos")).expect("eos");
    assert_eq!(eos.flag.1.as_str(), "JEOS");
    assert_eq!(eos.enable.1.as_str(), "JEOSIE");
    for name in ["JSQR", "JDR1", "JDR4"] {
        assert!(db.register(&s("ADC_V2"), &s(name)).is_some(), "{name}");
    }
    assert!(db.results(&s("TIM_ADV")).is_none());
}

#[test]
fn the_g4_facet_states_its_identity_facts() {
    // quartzite 16.2: the revision id the first S1 step reads, the silicon set it is compared to,
    // and the settle time of a strap read (ticket ~RE99WPK).
    let db = g4();
    assert_eq!(
        db.revision_id(),
        Some(&RevisionId::Readable {
            read: fref("dbgmcu", "IDCODE", Some("REV_ID")),
            map: vec![
                (0x1000, s("a")),
                (0x1001, s("z")),
                (0x2000, s("b")),
                (0x2001, s("y")),
            ],
        })
    );
    assert_eq!(db.silicon_rev(), [s("a"), s("z"), s("b"), s("y")]);
    assert_eq!(db.gpio_reset_mode(), Some(&s("analog")));
    assert_eq!(db.mpu_regions(), Some(8));
    assert_eq!(
        db.input_settle(),
        Some(&Exact::ratio(1, 1_000_000).expect("1 us"))
    );
}

// ---- V1a: the register reset value, `= <value>` of the shared register row (N14-L524, 16.1) ----

const RESET_OK: &str = "conformance/quartzite/_toolchain/src/facts_reset/reset_ok.qzp";
const RESET_REFUSED: &str = "conformance/quartzite/_toolchain/src/facts_reset_refused";

#[test]
fn a_register_row_carries_its_reset_value_as_data() {
    let mut set = blinky_fact_paths();
    set.push(RESET_OK.to_owned());
    let db = compile(&read(&set)).expect("the reset file compiles");
    let b = s("RESET_OK");
    let reset = |r: &str| {
        db.register(&b, &s(r))
            .unwrap_or_else(|| panic!("{r}"))
            .reset
    };
    assert_eq!(reset("CR"), Some(0x0000_0500));
    assert_eq!(reset("ARR"), Some(0xFFFF_FFFF));
    assert_eq!(reset("PSC"), Some(1500));
    assert_eq!(reset("MODE"), Some(0b1010_0101));
    assert_eq!(reset("WIDE"), Some(u64::MAX));
    // An explicit zero is a value; no `=` is unknown, never zero.
    assert_eq!(reset("ZERO"), Some(0));
    assert_eq!(reset("NOVAL"), None);
    assert_eq!(reset("NOVAL_L"), None);
}

#[test]
fn an_ill_formed_or_out_of_range_reset_value_is_refused_not_dropped() {
    let mut names: Vec<String> = std::fs::read_dir(root().join(RESET_REFUSED))
        .expect("the refused reset files")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(names.len() >= 10, "{names:?}");
    for file in names {
        let path = format!("{RESET_REFUSED}/{file}");
        // The value forms are `Q07010 reset_value_invalid` (decision N14-L570); the field-level
        // `=` and the `reset` word are not reset values and stay the syntax refusal.
        let syntax = file.starts_with("field_level") || file.starts_with("reset_word");
        let want = if syntax { "R10201" } else { "Q07010" };
        // Beside the g4 set, so that only the reset value can be what is refused.
        let mut set = blinky_fact_paths();
        set.push(path.clone());
        match compile(&read(&set)) {
            Err(FrontFailure::User(ds)) => {
                let c = ds.first().expect("a diagnostic").code().to_string();
                assert!(c.starts_with(want), "{path}: {c}, wanted {want}");
                assert!(
                    format!("{:?}", ds[0]).contains(&path),
                    "{path}: not located in its file"
                );
            }
            Err(e) => panic!("{path}: unexpected refusal {e:?}"),
            Ok(_) => panic!("{path}: accepted, the reset value was dropped or invented"),
        }
    }
}

/// The g4 set, the I2C `timingr` rows laid over its `i2c_v2.qzp`, with `edit` applied to the text
/// of the file `file` (R2-11).
fn g4_with(file: &str, edit: impl Fn(&str) -> String) -> Result<FactDb, FrontFailure> {
    let dir = root().join("conformance/quartzite/_fixtures");
    let mut files: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir.join("g4"))
        .expect("the g4 fixtures")
        .map(|e| {
            let n = e.expect("entry").file_name().to_string_lossy().into_owned();
            let from = if n == "i2c_v2.qzp" { "i2c" } else { "g4" };
            let mut text = std::fs::read_to_string(dir.join(from).join(&n)).expect("a fixture");
            if n == file {
                text = edit(&text);
            }
            (
                format!("conformance/quartzite/_fixtures/g4/{n}"),
                text.into_bytes(),
            )
        })
        .collect();
    files.sort();
    compile(&files)
}

#[test]
fn a_boolean_fact_is_true_or_false_and_both_compile() {
    for file in ["stm32g474.qzf", "i2c_v2.qzp"] {
        if let Err(e) = g4_with(file, str::to_owned) {
            panic!("{file}: the true/false fixtures do not compile: {e:?}");
        }
    }
}

#[test]
fn yes_and_no_on_a_boolean_fact_are_refused_with_the_spelling_code() {
    // Each row: file, text as the fixture spells it, the old spelling in its place.
    let rows = [
        ("stm32g474.qzf", "exec: true", "exec: yes"),
        ("stm32g474.qzf", "exec: false", "exec: no"),
        (
            "stm32g474.qzf",
            "speculative_fill: false",
            "speculative_fill: no",
        ),
        ("stm32g474.qzf", "can_disable: true", "can_disable: yes"),
        ("stm32g474.qzf", "save_in_isr(false)", "save_in_isr(no)"),
        ("i2c_v2.qzp", "anfoff: false", "anfoff: no"),
    ];
    for (file, new, old) in rows {
        let r = g4_with(file, |t| {
            assert!(t.contains(new), "{file}: fixture lacks `{new}`");
            t.replacen(new, old, 1)
        });
        match r {
            Err(FrontFailure::User(ds)) => {
                let d = ds.first().expect("a diagnostic");
                assert_eq!(d.code().to_string(), "Q07011", "{old}: {ds:?}");
                let text = format!("{d:?}");
                assert!(
                    text.contains(file),
                    "{old}: not located in its file: {text}"
                );
                let word = if old.contains("yes") { "`yes`" } else { "`no`" };
                assert!(text.contains(word), "{text}");
                assert!(!text.contains("N14-") && !text.contains("R2-"), "{text}");
            }
            Err(e) => panic!("{old}: unexpected refusal {e:?}"),
            Ok(_) => panic!("{old}: accepted, `yes` and `no` are not boolean facts"),
        }
    }
}

/// A sequence whose step falls outside `SeqStep` is not answered, and says why.
#[test]
fn a_sequence_outside_the_step_forms_is_refused_with_its_reason() {
    let src = "block: ODD;\nregister KR @ 0x00: Kr { KEY: u16 wo, _: u16 };\n\
               sequence kick(w) { steps { w.KR.KEY = 0xAAAA; } }\n\
               sequence odd(w) { steps { w.KR.KEY = w.KR.KEY - 2; } }\n";
    let mut files = read(&blinky_fact_paths());
    files.push(("odd.qzp".to_owned(), src.as_bytes().to_vec()));
    let db = compile(&files).expect("it compiles");
    let (b, ok, odd) = (s("ODD"), s("kick"), s("odd"));
    assert!(db.sequence(&b, &ok).is_some());
    assert_eq!(db.sequence_refusal(&b, &ok), None);
    assert!(db.sequence(&b, &odd).is_none());
    let why = db.sequence_refusal(&b, &odd).expect("a reason");
    assert_eq!(why, "step operator `-`");
}
