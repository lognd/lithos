//! The generators of `rt.boot`, `rt.expiry`, `rt.tick`, `rt.dispatch.<k>`, `rt.panic` and the boot
//! plan (29.5.5). See the module head of `rt` for what each holds.

use quartzite_front::{FieldRef, PinRole, TimeCap, UnusedMode, WatchdogStart};
use quartzite_lir::{
    ArithOp, BoundKind, DataKind, IcmpPred, Init as LirInit, IntMode, LirData, LirSpace, LirTy,
    LirUnit, MemClass, Op, Place, ShiftBitOp, Symbol, Terminator, Value,
};

use super::lir::{Built, Func};
use super::mmio::{self, Arg, Mmio};
use super::{
    DISPATCH_CAP, IdentityIn, RESET_FN, Ratio, RtFacts, RtInput, RtOut, RunIn, StrapIn,
    VECTORS_ITEM, internal, unsupported,
};
use crate::types::{BootPlan, Context, ContextKind, MidFailure};

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

/// The name of a program context without `ctx.`: `blink`, `blink.2`.
fn short(ctx: &Symbol) -> &str {
    ctx.as_str().strip_prefix("ctx.").unwrap_or(ctx.as_str())
}

fn to_u64(n: u128, what: &str) -> Result<u64, MidFailure> {
    u64::try_from(n).map_err(|_| unsupported(format!("{what} above 64 bits")))
}

/// A whole number of tick periods in `s` seconds at `hz`.
fn ticks(s: Ratio, hz: Ratio, what: &str) -> Result<u64, MidFailure> {
    let n = s
        .times(hz)
        .ok_or_else(|| unsupported(format!("{what}: overflow")))?;
    let n = n.as_int().ok_or_else(|| {
        unsupported(format!(
            "{what} is not a whole number of tick periods (time.tick_tolerance is not read)"
        ))
    })?;
    to_u64(n, what)
}

/// State threaded through the generators: the next generated panic site.
struct Gen<'a> {
    input: &'a RtInput,
    facts: &'a dyn RtFacts,
    sites: u32,
}

/// Generate the runtime units and the boot plan.
///
/// # Errors
/// `MidDefect::Unsupported` naming what the slice cannot generate (an `atomic_width` below 32, a
/// period that is not a whole number of ticks, a sequence the facts do not state, a count that does
/// not fit its register); `MidDefect::Internal` when the input breaks an invariant of stage 3.
pub fn generate(input: &RtInput, facts: &dyn RtFacts) -> Result<RtOut, MidFailure> {
    if input.atomic_width < 32 {
        return Err(unsupported(format!(
            "atomic_width {} below a 32-bit runtime word (needs a masked region, N14-Q248)",
            input.atomic_width
        )));
    }
    let mut g = Gen {
        input,
        facts,
        sites: 1,
    };
    let (boot, has_early) = g.boot()?;
    let mut levels = Vec::new();
    for c in &input.contexts {
        match c.kind {
            ContextKind::Expiry => levels.push(g.expiry(c)),
            ContextKind::Tick => levels.push(g.tick(c)?),
            ContextKind::Dispatch => levels.push(g.dispatch(c)?),
            ContextKind::Event => levels.push(g.event(c)?),
            ContextKind::Boot | ContextKind::Task | ContextKind::Panic => {}
        }
    }
    let panic = g.panic()?;
    let plan = g.plan(has_early)?;
    Ok(RtOut {
        boot,
        levels,
        panic,
        plan,
    })
}

/// The accesses of one generated PWM startup function.
const PWM_STEPS: usize = 12;

impl Gen<'_> {
    fn ctx(&self, kind: ContextKind) -> Option<&Context> {
        self.input.contexts.iter().find(|c| c.kind == kind)
    }

    fn clock_hi(&self) -> Option<Ratio> {
        self.input.clock.as_ref().map(|c| c.sysclk_hz)
    }

    fn seq(&self, name: &str, args: &[Arg]) -> Result<Vec<Mmio>, MidFailure> {
        mmio::sequence(self.facts, name, args, self.clock_hi())
    }

    /// Set a peripheral's gate by the clock block's `enable(r, field)` (N14-Q253).
    ///
    /// The store is followed by one load of the gate register: RM0440 chapter 7 asks for two clocks
    /// between a gate and the first access of the block, and the read back is the usual way.
    fn gate(&self, gate: &FieldRef) -> Result<Vec<Mmio>, MidFailure> {
        let mut ops = self.seq(
            "enable",
            &[
                Arg::Periph(gate.peripheral.clone()),
                Arg::Field(gate.clone()),
            ],
        )?;
        ops.push(mmio::field_read(self.facts, gate)?);
        Ok(ops)
    }

    fn unit(&self, name: &str, context: &str, data: Vec<LirData>, fns: Vec<Built>) -> LirUnit {
        let (space, bits) = &self.input.ram;
        let mut u = LirUnit {
            name: sym(name),
            context: sym(context),
            spaces: vec![LirSpace {
                name: space.clone(),
                bits: *bits,
                stack: false,
            }],
            data,
            fns: Vec::new(),
            bounds: Vec::new(),
            ranges: Vec::new(),
            windows: Vec::new(),
            spans: Vec::new(),
        };
        for b in fns {
            u.fns.push(b.func);
            u.bounds.extend(b.bounds);
            u.spans.extend(b.spans);
        }
        u
    }

    fn word(&self, name: String) -> LirData {
        LirData {
            sym: Symbol::new(name),
            space: self.input.ram.0.clone(),
            kind: DataKind::Bss,
            place: Place::Default,
            vectors: false,
            align: 4,
            init: vec![LirInit::Zero(4)],
        }
    }

    /// Every MMIO operation must lie in the space of the runtime words (one space per unit).
    fn check_spaces(&self, ops: &[Mmio]) -> Result<(), MidFailure> {
        for op in ops {
            let s = match op {
                Mmio::Write { space, .. }
                | Mmio::WriteAddr { space, .. }
                | Mmio::Read { space, .. }
                | Mmio::Await { space, .. } => space,
                Mmio::Settle { .. } => continue,
            };
            if s != &self.input.ram.0 {
                return Err(unsupported(format!(
                    "a register in the space `{s}`, not the space of the stack"
                )));
            }
        }
        Ok(())
    }

    fn emit(&mut self, f: &mut Func, ops: &[Mmio]) -> Result<(), MidFailure> {
        self.check_spaces(ops)?;
        mmio::emit(f, ops, &mut self.sites);
        Ok(())
    }

    // ---- rt.boot ----

    fn s1(&self) -> Result<Vec<Mmio>, MidFailure> {
        let mut ops = Vec::new();
        if let Some(rc) = &self.input.reset_cause {
            ops.push(mmio::field_read(self.facts, &rc.read)?);
            if let Some(clear) = &rc.clear {
                ops.push(mmio::field_write(self.facts, clear, 1)?);
            }
        }
        if let Some(root) = &self.input.root {
            let w = self
                .facts
                .peripheral(&root.watchdog)
                .ok_or_else(|| internal(format!("no peripheral row `{}`", root.watchdog)))?;
            if w.start == Some(WatchdogStart::Option) {
                ops.extend(self.seq("kick", &[Arg::Periph(root.watchdog.clone())])?);
            }
        }
        Ok(ops)
    }

    fn check_load_space(&self, l: &mmio::Load) -> Result<(), MidFailure> {
        if l.space == self.input.ram.0 {
            Ok(())
        } else {
            Err(unsupported(format!(
                "a register in the space `{}`, not the space of the stack",
                l.space
            )))
        }
    }

    /// The first step of S1 (quartzite 16.2): the revision id against the `silicon_rev` codes, then
    /// each strap port: its gate, the pins to input, `input_settle`, one load, the pins back to
    /// analog (their reset mode), the comparison. Any mismatch goes to the park block.
    fn identity(&mut self, f: &mut Func, id: &IdentityIn) -> Result<(), MidFailure> {
        if let Some(rev) = &id.revision {
            let field = rev
                .read
                .field
                .as_ref()
                .ok_or_else(|| internal("revision_id names a register, not a field"))?;
            let load = mmio::load_of(
                self.facts,
                (&rev.read.peripheral, &rev.read.reg),
                mmio::LoadAt::Field(field),
            )?;
            self.check_load_space(&load)?;
            // Each code is one test, reading the register again; a hit joins at `ok`, the miss of
            // the last returns false. The tests, the failure and the join are allocated before the
            // code that follows, so each branch is short: the Thumb conditional branch reaches 256
            // bytes.
            let tests: Vec<u32> = (1..rev.accepted.len()).map(|_| f.block(&[]).0).collect();
            let (fail, _) = f.block(&[]);
            let (ok, _) = f.block(&[]);
            for (i, code) in rev.accepted.iter().enumerate() {
                let v = mmio::emit_load(f, &load);
                let c = f.konst(load.ty, *code);
                let hit = f.def(
                    LirTy::I1,
                    Op::Icmp {
                        pred: IcmpPred::Eq,
                        a: v,
                        b: c,
                    },
                );
                f.br(hit, ok, tests.get(i).copied().unwrap_or(fail));
                if let Some(next) = tests.get(i) {
                    f.switch(*next);
                }
            }
            Self::fails(f, fail);
            f.switch(ok);
        }
        if let Some(strap) = &id.strap {
            self.strap(f, strap)?;
        }
        Ok(())
    }

    /// Fill `fail` with the return of false: a mismatch returns to the startup unit, which calls the
    /// `noreturn` `rt.boot.park` (`unbounded` needs one, LV11).
    fn fails(f: &mut Func, fail: u32) {
        f.switch(fail);
        let no = f.konst(LirTy::I1, 0);
        f.term(Terminator::Ret(Some(no)));
    }

    /// The strap pins by port, in the order of first naming, each with its bit and level.
    fn strap_ports(s: &StrapIn) -> Vec<(Symbol, Vec<(u8, bool)>)> {
        let mut ports: Vec<(Symbol, Vec<(u8, bool)>)> = Vec::new();
        for ((port, bit), level) in s.pins.iter().zip(&s.levels) {
            match ports.iter_mut().find(|(p, _)| p == port) {
                Some((_, v)) => v.push((*bit, *level)),
                None => ports.push((port.clone(), vec![(*bit, *level)])),
            }
        }
        ports
    }

    /// One strap port: gate, `mode_input` per pin, the settle, one load of `IDR`, `mode_analog` per
    /// pin, and the compare of the loaded bits with the levels.
    fn strap(&mut self, f: &mut Func, s: &StrapIn) -> Result<(), MidFailure> {
        let hz = self
            .clock_hi()
            .ok_or_else(|| unsupported("input_settle without a solved clock to count it in"))?;
        let turns = to_u64(
            s.settle_s
                .times(hz)
                .ok_or_else(|| unsupported("input_settle: overflow"))?
                .ceil(),
            "input_settle",
        )?;
        for (port, pins) in Self::strap_ports(s) {
            let mut ops = Vec::new();
            if let Some(gate) = self.facts.peripheral(&port).and_then(|p| p.gate.clone()) {
                ops.extend(self.gate(&gate)?);
            }
            for (bit, _) in &pins {
                ops.extend(self.seq(
                    "mode_input",
                    &[Arg::Periph(port.clone()), Arg::Int(u64::from(*bit))],
                )?);
            }
            ops.push(Mmio::Settle { turns });
            self.emit(f, &ops)?;
            let (mask, want) = pins.iter().fold((0u64, 0u64), |(m, w), (bit, level)| {
                (m | 1 << bit, w | u64::from(*level) << bit)
            });
            let load = mmio::load_of(self.facts, (&port, &sym("IDR")), mmio::LoadAt::Bits(mask))?;
            self.check_load_space(&load)?;
            let v = mmio::emit_load(f, &load);
            // Back to the reset mode before the comparison.
            let mut back = Vec::new();
            for (bit, _) in &pins {
                back.extend(self.seq(
                    "mode_analog",
                    &[Arg::Periph(port.clone()), Arg::Int(u64::from(*bit))],
                )?);
            }
            self.emit(f, &back)?;
            let c = f.konst(load.ty, want);
            let same = f.def(
                LirTy::I1,
                Op::Icmp {
                    pred: IcmpPred::Eq,
                    a: v,
                    b: c,
                },
            );
            let (fail, _) = f.block(&[]);
            let (ok, _) = f.block(&[]);
            f.br(same, ok, fail);
            Self::fails(f, fail);
            f.switch(ok);
        }
        Ok(())
    }

    /// The park block: every pin is in its reset state (the strap pins went back before the
    /// compare); a watchdog that runs from reset is kicked from the loop, one that starts in
    /// software has not started.
    fn park(&mut self) -> Result<Func, MidFailure> {
        let mut f = Func::new(sym("rt.boot.park"), true);
        let (park, _) = f.block(&[]);
        f.jump(park, Vec::new());
        f.switch(park);
        if let Some(root) = &self.input.root {
            let w = self
                .facts
                .peripheral(&root.watchdog)
                .ok_or_else(|| internal(format!("no peripheral row `{}`", root.watchdog)))?;
            if w.start == Some(WatchdogStart::Option) {
                let ops = self.seq("kick", &[Arg::Periph(root.watchdog.clone())])?;
                if ops.iter().any(|o| !matches!(o, Mmio::Write { .. })) {
                    return Err(unsupported("a park loop kick that is not plain stores"));
                }
                self.emit(&mut f, &ops)?;
            }
        }
        f.jump(park, Vec::new());
        f.bound(park, BoundKind::Unbounded);
        Ok(f)
    }

    /// The gate of `periph`, where its row has one and no earlier step set it (N14-Q257).
    fn gate_once<'s>(
        &'s self,
        periph: &'s Symbol,
        gated: &mut Vec<&'s Symbol>,
        ops: &mut Vec<Mmio>,
    ) -> Result<(), MidFailure> {
        if !gated.contains(&periph)
            && let Some(p) = self.facts.peripheral(periph)
            && let Some(gate) = &p.gate
        {
            gated.push(periph);
            ops.extend(self.gate(gate)?);
        }
        Ok(())
    }

    /// The steps of `@rt.boot.entry` by phase: S2, S3, S4 (N14-Q250).
    #[allow(clippy::too_many_lines)]
    fn s2_to_s4(&self) -> Result<Vec<(Symbol, Vec<Mmio>)>, MidFailure> {
        let i = self.input;
        let mut ops = Vec::new();
        // Before the first startup sequence of a peripheral, in S2 or S3, its gate (N14-Q253,
        // N14-Q257); a gate is set once per build.
        // The strap ports of the identity read set theirs in S1.
        let mut gated: Vec<&Symbol> = i
            .identity
            .iter()
            .filter_map(|id| id.strap.as_ref())
            .flat_map(|s| s.pins.iter().map(|(port, _)| port))
            .filter(|port| {
                self.facts
                    .peripheral(port)
                    .is_some_and(|p| p.gate.is_some())
            })
            .collect();
        // S2: the vector base, the caches.
        if let Some(vb) = &i.vector_base {
            ops.push(mmio::field_write_addr(self.facts, vb, sym(VECTORS_ITEM))?);
        }
        for c in &i.caches {
            let cf = self
                .facts
                .cache(c)
                .ok_or_else(|| internal(format!("no cache `{c}`")))?;
            self.gate_once(&cf.on.peripheral, &mut gated, &mut ops)?;
            ops.extend(self.seq(
                cf.on.sequence.as_str(),
                &[Arg::Periph(cf.on.peripheral.clone())],
            )?);
        }
        let s2 = std::mem::take(&mut ops);
        // S3: the solved clock's `apply` list.
        if let Some(clock) = &i.clock {
            for a in &clock.apply {
                self.gate_once(&a.peripheral, &mut gated, &mut ops)?;
                ops.extend(self.seq(a.sequence.as_str(), &[Arg::Periph(a.peripheral.clone())])?);
            }
        }
        let s3 = std::mem::take(&mut ops);
        // S4: gates in ledger order, each once per build.
        for t in &i.taken {
            if gated.contains(&&t.resource) {
                continue;
            }
            if let Some(p) = self.facts.peripheral(&t.resource)
                && let Some(gate) = &p.gate
            {
                gated.push(&t.resource);
                ops.extend(self.gate(gate)?);
            }
        }
        // S4: unused pins whose mode differs from the reset mode. IC-QZ states no
        // `gpio_reset_mode` query; the G474 fixture's is `analog`.
        match i.unused {
            None | Some(UnusedMode::Analog) => {}
            Some(m) => {
                return Err(unsupported(format!(
                    "unused pins in mode {m:?} (no gpio_reset_mode query in IC-QZ)"
                )));
            }
        }
        // S4: each named pin, level first, mode second.
        for p in &i.pins {
            let args = [Arg::Periph(p.port.clone()), Arg::Int(u64::from(p.bit))];
            if let Some(high) = p.safe_high {
                ops.extend(self.seq(if high { "set" } else { "clear" }, &args)?);
            }
            match p.role {
                PinRole::GpioOut => ops.extend(self.seq("mode_output", &args)?),
            }
        }
        // S4: the PWM claims (5.1a; N14-Q289), in their own functions, a few accesses each, so a
        // frame stays inside the reach of one `sub sp` (508 bytes).
        // The converter claims follow them: a converter armed for a timer event waits for it.
        let mut s4 = Vec::new();
        if !i.pwm.is_empty()
            || !i.adc.is_empty()
            || !i.count.is_empty()
            || !i.usart.is_empty()
            || !i.i2c.is_empty()
            || !i.spi.is_empty()
        {
            s4.push((sym("rt.boot.s4"), std::mem::take(&mut ops)));
            s4.extend(self.take_phases()?);
        }
        // S4: levels of the bound vectors, ascending word.
        let bound = self.bound_vectors()?;
        for (_, c, v) in &bound {
            if let (Some(level), Some(field)) = (c.level, &v.level) {
                let value = self.facts.level_value(level).ok_or_else(|| {
                    unsupported(format!(
                        "derived level {level} has no level value on the part"
                    ))
                })?;
                ops.push(mmio::field_write(self.facts, field, value)?);
            }
        }
        // S4: the tick's start, the root's start.
        if let Some(tick) = &i.tick {
            ops.extend(self.tick_start(tick)?);
        }
        if let Some(root) = &i.root {
            ops.extend(self.root_start(root)?);
        }
        // S4: enables of the bound vectors, ascending word.
        for (_, _, v) in &bound {
            if let Some(e) = &v.enable {
                ops.push(mmio::field_write(self.facts, e, 1)?);
            }
        }
        let last = if s4.is_empty() {
            "rt.boot.s4"
        } else {
            "rt.boot.s4.end"
        };
        s4.push((sym(last), ops));
        let mut phases = vec![(sym("rt.boot.s2"), s2), (sym("rt.boot.s3"), s3)];
        phases.extend(s4);
        Ok(phases)
    }

    /// A timer claim: the timer is set up and started before its pins leave their reset mode, so a
    /// pin is never driven by a timer whose compare and dead time are not written (N14-Q289).
    fn pwm_start(&self, t: &super::PwmIn) -> Result<Vec<Mmio>, MidFailure> {
        let timer = Arg::Periph(t.timer.clone());
        let with = |v: u32| [timer.clone(), Arg::Int(u64::from(v))];
        let alone = std::slice::from_ref(&timer);
        let mut ops = Vec::new();
        if t.center {
            ops.extend(self.seq("center", alone)?);
        }
        ops.extend(self.seq("repeat", &with(t.rcr))?);
        if let Some((field, code)) = &t.dead {
            ops.push(mmio::field_write(self.facts, field, u64::from(*code))?);
        }
        for c in &t.channels {
            let pair = if c.out_n.is_some() { "_pair" } else { "" };
            ops.extend(self.seq(&format!("channel{}{pair}", c.channel), &with(c.compare))?);
        }
        ops.extend(self.seq(
            "start",
            &[
                timer.clone(),
                Arg::Int(u64::from(t.psc)),
                Arg::Int(u64::from(t.arr)),
            ],
        )?);
        ops.extend(self.seq("outputs_on", alone)?);
        for p in t
            .channels
            .iter()
            .flat_map(|c| std::iter::once(&c.out).chain(&c.out_n))
        {
            ops.extend(self.pin_af(p)?);
        }
        Ok(ops)
    }

    /// An encoder count: the timer is set to encoder mode and started before its input pins leave
    /// their reset mode, so no edge is lost to a pin the timer does not read.
    fn count_start(&self, t: &super::CountIn) -> Result<Vec<Mmio>, MidFailure> {
        let timer = Arg::Periph(t.timer.clone());
        let mut ops = self.seq("start_count", &[timer, Arg::Int(u64::from(t.reload))])?;
        for p in &t.pins {
            ops.extend(self.pin_af(p)?);
        }
        Ok(ops)
    }

    /// A serial port: the frame, the divisor and the enables with the port off, then each pin to
    /// its alternate function, so no line moves before the port drives it.
    fn usart_start(&self, t: &super::UsartIn) -> Result<Vec<Mmio>, MidFailure> {
        use quartzite_front::UartParity;
        // The word the port counts holds the parity bit: 7 bits are M1, 8 none, 9 are M0.
        let word = t.data_bits + u8::from(t.parity != UartParity::None);
        let (m1, m0) = match word {
            7 => (1, 0),
            8 => (0, 0),
            9 => (0, 1),
            w => return Err(unsupported(format!("a serial word of {w} bits"))),
        };
        let args = [
            Arg::Periph(t.peripheral.clone()),
            Arg::Int(u64::from(t.brr)),
            Arg::Int(m1),
            Arg::Int(m0),
            Arg::Int(u64::from(t.parity != UartParity::None)),
            Arg::Int(u64::from(t.parity == UartParity::Odd)),
            // STOP: 00 one stop bit, 10 two.
            Arg::Int(if t.stop_bits == 2 { 2 } else { 0 }),
        ];
        let mut ops = self.seq("start_uart", &args)?;
        for p in &t.pins {
            ops.extend(self.pin_af(p)?);
        }
        Ok(ops)
    }

    /// An I2C master: the bus is disabled, the timing word and the filters are written, then it is
    /// enabled (`start_i2c`). No pin is configured.
    fn i2c_start(&self, t: &super::I2cIn) -> Result<Vec<Mmio>, MidFailure> {
        let args = [
            Arg::Periph(t.peripheral.clone()),
            Arg::Int(u64::from(t.timingr)),
            Arg::Int(u64::from(t.anfoff)),
            Arg::Int(u64::from(t.dnf)),
        ];
        self.seq("start_i2c", &args)
    }

    /// A SPI master with a bus clocking: the bus is set to master mode with the peripheral disabled
    /// (`start_spi`), then the divisor of the one clocking is written and the bus enabled
    /// (`spi_cfg`). No pin or chip select is configured.
    fn spi_start(&self, t: &super::SpiIn) -> Result<Vec<Mmio>, MidFailure> {
        let periph = Arg::Periph(t.peripheral.clone());
        let mut ops = self.seq("start_spi", std::slice::from_ref(&periph))?;
        ops.extend(self.seq("spi_cfg", &[periph, Arg::Int(t.div)])?);
        Ok(ops)
    }

    /// `mode_af` of a pin: the low or high alternate function register by its bit.
    fn pin_af(&self, p: &quartzite_front::PwmPin) -> Result<Vec<Mmio>, MidFailure> {
        let name = if p.bit < 8 { "mode_af" } else { "mode_af_high" };
        self.seq(
            name,
            &[
                Arg::Periph(p.port.clone()),
                Arg::Int(u64::from(p.bit)),
                Arg::Int(u64::from(p.af)),
            ],
        )
    }

    // frob:accept DUP002 because="one phase loop per take kind, step by step; the blocks match in shape and differ in names and literals"
    /// The functions of the PWM claims, a few accesses each, then one per converter claim: bring-up
    /// settles for thousands of cycles and calibration waits, so each is kept apart.
    fn take_phases(&self) -> Result<Vec<(Symbol, Vec<Mmio>)>, MidFailure> {
        let mut pwm = Vec::new();
        for t in &self.input.pwm {
            pwm.extend(self.pwm_start(t)?);
        }
        let mut out = Vec::new();
        for (n, chunk) in pwm.chunks(PWM_STEPS).enumerate() {
            out.push((Symbol::new(format!("rt.boot.s4.pwm{n}")), chunk.to_vec()));
        }
        for (n, t) in self.input.count.iter().enumerate() {
            out.push((
                Symbol::new(format!("rt.boot.s4.count{n}")),
                self.count_start(t)?,
            ));
        }
        for (n, t) in self.input.usart.iter().enumerate() {
            out.push((
                Symbol::new(format!("rt.boot.s4.usart{n}")),
                self.usart_start(t)?,
            ));
        }
        for (n, t) in self.input.i2c.iter().enumerate() {
            out.push((
                Symbol::new(format!("rt.boot.s4.i2c{n}")),
                self.i2c_start(t)?,
            ));
        }
        for (n, t) in self.input.spi.iter().enumerate() {
            out.push((
                Symbol::new(format!("rt.boot.s4.spi{n}")),
                self.spi_start(t)?,
            ));
        }
        for (n, t) in self.input.adc.iter().enumerate() {
            // Three functions a converter, so each frame stays inside one `sub sp`.
            let [up, channels, go] = self.adc_start(t)?;
            for (part, ops) in [("up", up), ("channels", channels), ("start", go)] {
                if !ops.is_empty() {
                    out.push((Symbol::new(format!("rt.boot.s4.adc{n}.{part}")), ops));
                }
            }
        }
        Ok(out)
    }

    /// A converter claim: regulator bring-up, calibration and enable, the sample time, then armed:
    /// for its trigger with the route's selectors, or free-running (5.1a rule 8). Its vector is
    /// held, not enabled: no context is bound to it.
    ///
    /// The accesses come in three parts: bring-up and calibration, the sample times and the
    /// regular sequence, and the start.
    fn adc_start(&self, t: &super::AdcIn) -> Result<[Vec<Mmio>; 3], MidFailure> {
        let conv = Arg::Periph(t.converter.clone());
        let alone = std::slice::from_ref(&conv);
        let mut up = self.seq("bringup", alone)?;
        up.extend(self.seq("calibrate", alone)?);
        let mut channels = Vec::new();
        for (field, code) in &t.sample {
            channels.push(mmio::field_write(self.facts, field, u64::from(*code))?);
        }
        for (field, channel) in &t.sequence {
            channels.push(mmio::field_write(self.facts, field, *channel)?);
        }
        let mut ops = Vec::new();
        match &t.arm {
            super::AdcArm::Continuous => ops.extend(self.seq("start_continuous", alone)?),
            super::AdcArm::Triggered { start, at_timer } => {
                for (field, code) in at_timer {
                    ops.push(mmio::field_write(self.facts, field, *code)?);
                }
                let [ext, edge] = start[..] else {
                    return Err(internal(
                        "a converter route without an `ext` and an `edge` selector",
                    ));
                };
                ops.extend(self.seq(
                    "start_triggered",
                    &[conv.clone(), Arg::Int(ext), Arg::Int(edge)],
                )?);
            }
        }
        Ok([up, channels, ops])
    }

    /// `(word, context, vector row)` of every context a vector enters, ascending word.
    fn bound_vectors(
        &self,
    ) -> Result<Vec<(u32, &Context, &quartzite_front::VectorFact)>, MidFailure> {
        let mut out = Vec::new();
        for c in &self.input.contexts {
            if let Some(v) = &c.vector {
                let vf = self
                    .facts
                    .vector(v)
                    .ok_or_else(|| internal(format!("no vector row `{v}`")))?;
                out.push((vf.word, c, vf));
            }
        }
        out.sort_by_key(|(w, _, _)| *w);
        if out.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err(internal("two contexts bound to one vector word"));
        }
        Ok(out)
    }

    /// `start_periodic(t, psc, arr)`: the least prescaler whose reload fits the counter, exact.
    fn tick_start(&self, tick: &super::TickIn) -> Result<Vec<Mmio>, MidFailure> {
        let (lo, hi) = tick.kernel_hz;
        if lo != hi {
            return Err(unsupported(format!(
                "tick timer `{}` on a kernel clock band (clock_tolerance is not read)",
                tick.timer
            )));
        }
        let n = hi
            .over(tick.hz)
            .and_then(Ratio::as_int)
            .ok_or_else(|| unsupported("tick rate that does not divide its kernel clock"))?;
        let args = |psc: u64, arr: u64| {
            [
                Arg::Periph(tick.timer.clone()),
                Arg::Int(psc),
                Arg::Int(arr),
            ]
        };
        let psc_bits = mmio::param_bits(self.facts, "start_periodic", &args(0, 0), 1)?;
        let arr_max = self.counter_max(&tick.timer)?;
        let psc_max = (1u128 << psc_bits.min(64)) - 1;
        for d in 1..=psc_max.saturating_add(1).min(n) {
            if n % d == 0 && n / d - 1 <= u128::from(arr_max) {
                let psc = to_u64(d - 1, "prescaler")?;
                let arr = to_u64(n / d - 1, "reload")?;
                return self.seq("start_periodic", &args(psc, arr));
            }
        }
        Err(unsupported(format!(
            "no exact prescaler and reload of `{}` for the tick rate",
            tick.timer
        )))
    }

    fn counter_max(&self, timer: &Symbol) -> Result<u64, MidFailure> {
        let p = self
            .facts
            .peripheral(timer)
            .ok_or_else(|| internal(format!("no peripheral row `{timer}`")))?;
        p.time_source
            .iter()
            .find_map(|c| match c {
                TimeCap::Counter { width } => Some((1u64 << (*width).min(63)) - 1),
                _ => None,
            })
            .ok_or_else(|| unsupported(format!("timer `{timer}` states no counter width")))
    }

    /// `start(w, prescaler, reload)`: the least reload whose lowest `T_hw` is at least `2 * d`,
    /// least prescaler first (29.5.5 `kick_window`; no window proof).
    fn root_start(&self, root: &super::RootIn) -> Result<Vec<Mmio>, MidFailure> {
        let args = |p: u64, r: u64| [Arg::Periph(root.watchdog.clone()), Arg::Int(p), Arg::Int(r)];
        let p_bits = mmio::param_bits(self.facts, "start", &args(0, 0), 1)?;
        let r_bits = mmio::param_bits(self.facts, "start", &args(0, 0), 2)?;
        let r_max = (1u128 << r_bits.min(64)) - 1;
        let need = root
            .every_s
            .times(Ratio::int(2))
            .and_then(|t| t.times(root.kernel_hi_hz))
            .ok_or_else(|| unsupported("watchdog window: overflow"))?;
        for (p, &div) in root.dividers.iter().enumerate() {
            if p as u128 > (1u128 << p_bits.min(64)) - 1 {
                break;
            }
            let reload = need
                .over(Ratio::int(u128::from(div)))
                .ok_or_else(|| internal("watchdog divider 0"))?
                .ceil();
            if reload <= r_max {
                return self.seq("start", &args(p as u64, to_u64(reload, "reload")?));
            }
        }
        Err(unsupported(format!(
            "no prescaler and reload of `{}` reach twice the kick period",
            root.watchdog
        )))
    }

    fn boot(&mut self) -> Result<(LirUnit, bool), MidFailure> {
        let mut fns = Vec::new();
        let early = self.s1()?;
        let has_early = !early.is_empty() || self.input.identity.is_some();
        if has_early {
            let mut f = Func::new(sym("rt.boot.early"), false);
            if let Some(id) = &self.input.identity {
                f = f.returning(LirTy::I1);
                self.identity(&mut f, id)?;
            }
            self.emit(&mut f, &early)?;
            if self.input.identity.is_some() {
                let ok = f.konst(LirTy::I1, 1);
                f.term(Terminator::Ret(Some(ok)));
            } else {
                f.term(Terminator::Ret(None));
            }
            fns.push(f.finish("boot"));
            if self.input.identity.is_some() {
                let park = self.park()?;
                fns.push(park.finish("boot"));
            }
        }
        // One function per phase that has a step, called in phase order by `@rt.boot.entry`: the
        // order of the accesses is N14-Q250's either way.
        let mut entry = Func::new(sym("rt.boot.entry"), false);
        for (name, ops) in self.s2_to_s4()? {
            if ops.is_empty() {
                continue;
            }
            let mut f = Func::new(name.clone(), false);
            self.emit(&mut f, &ops)?;
            f.term(Terminator::Ret(None));
            fns.push(f.finish("boot"));
            entry.emit(Op::Call {
                callee: name,
                args: Vec::new(),
            });
        }
        entry.term(Terminator::Ret(None));
        fns.push(entry.finish("boot"));
        Ok((self.unit("rt.boot", "boot", Vec::new(), fns), has_early))
    }

    // ---- rt.expiry ----

    fn expiry(&mut self, c: &Context) -> LirUnit {
        let mut f = Func::new(Symbol::new(format!("{}.isr", c.name)), true);
        f.emit(Op::Call {
            callee: sym("rt.panic.enter"),
            args: Vec::new(),
        });
        let site = self.sites;
        self.sites += 1;
        f.term(Terminator::Trap(site));
        let name = c.name.as_str();
        self.unit(name, name, Vec::new(), vec![f.finish("monitor")])
    }

    // ---- rt.tick ----

    fn run_of(&self, ctx: &Symbol) -> Result<&RunIn, MidFailure> {
        self.input
            .runs
            .iter()
            .find(|r| &r.context == ctx)
            .ok_or_else(|| internal(format!("no run line for `{ctx}`")))
    }

    fn dispatcher(&self, ctx: &Symbol) -> Result<&Context, MidFailure> {
        let t = self
            .input
            .contexts
            .iter()
            .find(|c| &c.name == ctx)
            .ok_or_else(|| internal(format!("released context `{ctx}` not in the graph")))?;
        let d = t
            .dispatched_by
            .as_ref()
            .ok_or_else(|| internal(format!("`{ctx}` has no dispatch level")))?;
        self.input
            .contexts
            .iter()
            .find(|c| &c.name == d)
            .ok_or_else(|| internal(format!("dispatch context `{d}` not in the graph")))
    }

    /// The pend sequence of the vector of a dispatch context.
    fn pend(&self, d: &Context) -> Result<Vec<Mmio>, MidFailure> {
        let v = d
            .vector
            .as_ref()
            .ok_or_else(|| internal(format!("`{}` has no vector", d.name)))?;
        let vf = self
            .facts
            .vector(v)
            .ok_or_else(|| internal(format!("no vector row `{v}`")))?;
        let pend = vf
            .pend
            .as_ref()
            .ok_or_else(|| unsupported(format!("vector `{v}` is not pendable by software")))?;
        self.seq(
            pend.sequence.as_str(),
            &[Arg::Periph(pend.peripheral.clone())],
        )
    }

    /// Increment the phase word at `sym`, wrapping at `every`; returns the `i1` "period ends".
    fn phase(f: &mut Func, space: &Symbol, item: &str, every: u64) -> Value {
        let a = f.def(
            LirTy::I32,
            Op::Addr {
                sym: Symbol::new(item),
                offset: 0,
            },
        );
        let p = load(f, space, a);
        let one = f.konst(LirTy::I32, 1);
        let p2 = add(f, p, one);
        let lim = f.konst(LirTy::I32, every);
        let at = f.def(
            LirTy::I1,
            Op::Icmp {
                pred: IcmpPred::Eq,
                a: p2,
                b: lim,
            },
        );
        let zero = f.konst(LirTy::I32, 0);
        let np = f.def(
            LirTy::I32,
            Op::Select {
                cond: at,
                a: zero,
                b: p2,
            },
        );
        store(f, space, a, np);
        at
    }

    // frob:accept DUP002 because="one handler per context kind, step by step; the blocks match in shape and differ in names and literals"
    #[allow(clippy::too_many_lines, clippy::many_single_char_names)] // one handler, step by step
    fn tick(&mut self, c: &Context) -> Result<LirUnit, MidFailure> {
        let i = self.input;
        let tick = i
            .tick
            .as_ref()
            .ok_or_else(|| internal("a tick context without `runtime { tick: }`"))?;
        let space = i.ram.0.clone();
        let name = c.name.as_str();
        let mut data = vec![self.word(format!("{name}.count"))];
        let mut f = Func::new(Symbol::new(format!("{name}.isr")), false);
        let clear = self.seq("clear_update", &[Arg::Periph(tick.timer.clone())])?;
        self.emit(&mut f, &clear)?;
        let ca = f.def(
            LirTy::I32,
            Op::Addr {
                sym: Symbol::new(format!("{name}.count")),
                offset: 0,
            },
        );
        let cnt = load(&mut f, &space, ca);
        let one = f.konst(LirTy::I32, 1);
        let cnt = add(&mut f, cnt, one);
        store(&mut f, &space, ca, cnt);

        if let Some(root) = &i.root {
            let every = ticks(root.every_s, tick.hz, "the kick period")?;
            let item = format!("{name}.kick_phase");
            data.push(self.word(item.clone()));
            let at = Self::phase(&mut f, &space, &item, every);
            let (chk, _) = f.block(&[]);
            let (kick, _) = f.block(&[]);
            let (join, _) = f.block(&[]);
            f.br(at, chk, join);
            f.switch(chk);
            let mut all: Option<Value> = None;
            for leaf in &root.leaves {
                for ctx in self.leaf_contexts(leaf) {
                    let run = self.run_of(&ctx.name)?;
                    let d = self.dispatcher(&ctx.name)?;
                    let span = run
                        .every_s
                        .plus(run.deadline_s)
                        .ok_or_else(|| unsupported("alive bound: overflow"))?;
                    let bound = span.max(root.every_s);
                    let bound = bound
                        .times(tick.hz)
                        .map(Ratio::ceil)
                        .ok_or_else(|| unsupported("alive bound: overflow"))?;
                    let bound = to_u64(bound, "alive bound")?;
                    let aa = f.def(
                        LirTy::I32,
                        Op::Addr {
                            sym: Symbol::new(format!("{}.alive.{}", d.name, short(&ctx.name))),
                            offset: 0,
                        },
                    );
                    let stamp = load(&mut f, &space, aa);
                    let age = f.def(
                        LirTy::I32,
                        Op::Arith {
                            op: ArithOp::Sub,
                            mode: IntMode::Wrap,
                            a: cnt,
                            b: stamp,
                            site: None,
                        },
                    );
                    let lim = f.konst(LirTy::I32, bound);
                    let ok = f.def(
                        LirTy::I1,
                        Op::Icmp {
                            pred: IcmpPred::Ule,
                            a: age,
                            b: lim,
                        },
                    );
                    all = Some(match all {
                        None => ok,
                        Some(p) => f.def(
                            LirTy::I1,
                            Op::Bits {
                                op: ShiftBitOp::And,
                                a: p,
                                b: ok,
                            },
                        ),
                    });
                }
            }
            match all {
                Some(ok) => f.br(ok, kick, join),
                None => f.jump(kick, Vec::new()),
            }
            f.switch(kick);
            let k = self.seq("kick", &[Arg::Periph(root.watchdog.clone())])?;
            self.emit(&mut f, &k)?;
            f.jump(join, Vec::new());
            f.switch(join);
        }

        for r in &c.releases {
            let d = self.dispatcher(&r.context)?;
            let short = short(&r.context);
            let phase = format!("{name}.phase.{short}");
            let rel = format!("{name}.released.{short}");
            data.push(self.word(phase.clone()));
            data.push(self.word(rel.clone()));
            let at = Self::phase(&mut f, &space, &phase, r.every_ticks);
            let (go, _) = f.block(&[]);
            let (join, _) = f.block(&[]);
            f.br(at, go, join);
            f.switch(go);
            bump_word(&mut f, &space, rel);
            let p = self.pend(d)?;
            self.emit(&mut f, &p)?;
            f.jump(join, Vec::new());
            f.switch(join);
        }
        f.term(Terminator::Ret(None));
        Ok(self.unit(name, name, data, vec![f.finish("tick")]))
    }

    /// The program contexts of a watched task: `ctx.<task>` and its instances `ctx.<task>.<n>`.
    fn leaf_contexts(&self, leaf: &Symbol) -> Vec<&Context> {
        let base = format!("ctx.{leaf}");
        let inst = format!("{base}.");
        self.input
            .contexts
            .iter()
            .filter(|c| {
                c.kind == ContextKind::Task
                    && (c.name.as_str() == base || c.name.as_str().starts_with(&inst))
            })
            .collect()
    }

    /// The context that releases `task`: the tick for a periodic run, a converter event context
    /// for an event run (22.2).
    fn releaser(&self, task: &Symbol) -> Result<&Symbol, MidFailure> {
        self.input
            .contexts
            .iter()
            .find(|c| c.releases.iter().any(|r| &r.context == task))
            .map(|c| &c.name)
            .ok_or_else(|| internal(format!("`{task}` is released by no context")))
    }

    // ---- rt.<converter>.<event> ----

    /// A converter event handler: clear the flag (`clear_<event>`), then release each event run
    /// (count the release, pend its dispatch level).
    #[allow(clippy::many_single_char_names)] // as `tick`: the value names of one handler
    fn event(&mut self, c: &Context) -> Result<LirUnit, MidFailure> {
        let space = self.input.ram.0.clone();
        let name = c.name.as_str();
        let (conv, event) = name
            .strip_prefix("rt.")
            .and_then(|r| r.split_once('.'))
            .ok_or_else(|| {
                internal(format!(
                    "event context `{name}` is not rt.<converter>.<event>"
                ))
            })?;
        let mut data = Vec::new();
        let mut f = Func::new(Symbol::new(format!("{name}.isr")), false);
        let clear = self.seq(&format!("clear_{event}"), &[Arg::Periph(Symbol::new(conv))])?;
        self.emit(&mut f, &clear)?;
        for r in &c.releases {
            let d = self.dispatcher(&r.context)?;
            let rel = format!("{name}.released.{}", short(&r.context));
            data.push(self.word(rel.clone()));
            bump_word(&mut f, &space, rel);
            let p = self.pend(d)?;
            self.emit(&mut f, &p)?;
        }
        f.term(Terminator::Ret(None));
        Ok(self.unit(name, name, data, vec![f.finish("event")]))
    }

    // ---- rt.dispatch.<k> ----

    // frob:accept DUP002 because="one handler per context kind, step by step; the blocks match in shape and differ in names and literals"
    #[allow(clippy::too_many_lines, clippy::many_single_char_names)] // one handler, step by step
    fn dispatch(&mut self, c: &Context) -> Result<LirUnit, MidFailure> {
        let i = self.input;
        let space = i.ram.0.clone();
        let name = c.name.as_str();
        let tick = self
            .ctx(ContextKind::Tick)
            .ok_or_else(|| internal("a dispatch level without a tick context"))?
            .name
            .clone();
        let mut data = Vec::new();
        let mut f = Func::new(Symbol::new(format!("{name}.isr")), false);
        let served: Vec<&Context> = i
            .contexts
            .iter()
            .filter(|t| t.kind == ContextKind::Task && t.dispatched_by.as_ref() == Some(&c.name))
            .collect();
        for t in served {
            let short = short(&t.name);
            let releaser = self.releaser(&t.name)?.clone();
            let srv = format!("{name}.served.{short}");
            let alive = format!("{name}.alive.{short}");
            data.push(self.word(srv.clone()));
            data.push(self.word(alive.clone()));
            let (arm, disarm) = match &i.budget {
                Some(b) => {
                    let run = self.run_of(&t.name)?;
                    let counts = run
                        .budget_s
                        .times(b.kernel_hi_hz)
                        .map(Ratio::ceil)
                        .ok_or_else(|| unsupported("budget count: overflow"))?;
                    let max = self.counter_max(&b.timer)?;
                    if counts > u128::from(max) {
                        return Err(unsupported(format!(
                            "budget of `{}` beyond the counter of `{}`",
                            t.name, b.timer
                        )));
                    }
                    let arm = self.seq(
                        "arm",
                        &[
                            Arg::Periph(b.timer.clone()),
                            Arg::Int(to_u64(counts, "budget")?),
                        ],
                    )?;
                    let disarm = self.seq("disarm", &[Arg::Periph(b.timer.clone())])?;
                    (arm, disarm)
                }
                None => (Vec::new(), Vec::new()),
            };
            let zero = f.konst(LirTy::I32, 0);
            let (h, hp) = f.block(&[LirTy::I32]);
            let (cap, _) = f.block(&[]);
            let (body, _) = f.block(&[]);
            let (exit, _) = f.block(&[]);
            f.jump(h, vec![zero]);
            f.bound(h, BoundKind::Count(DISPATCH_CAP));

            f.switch(h);
            let ra = f.def(
                LirTy::I32,
                Op::Addr {
                    sym: Symbol::new(format!("{releaser}.released.{short}")),
                    offset: 0,
                },
            );
            let rel = load(&mut f, &space, ra);
            let sa = f.def(
                LirTy::I32,
                Op::Addr {
                    sym: Symbol::new(srv),
                    offset: 0,
                },
            );
            let s = load(&mut f, &space, sa);
            // Each test branches to the next block when the loop goes on and leaves by the other
            // arm: the conditional branch stays short, the exit is an unconditional one (Thumb
            // `b_cond` reaches 256 bytes, `b` 2 KiB; ticket ~MSXBHS6).
            let pending = f.def(
                LirTy::I1,
                Op::Icmp {
                    pred: IcmpPred::Ne,
                    a: rel,
                    b: s,
                },
            );
            f.br(pending, cap, exit);

            f.switch(cap);
            let lim = f.konst(LirTy::I32, DISPATCH_CAP);
            let room = f.def(
                LirTy::I1,
                Op::Icmp {
                    pred: IcmpPred::Ne,
                    a: hp[0],
                    b: lim,
                },
            );
            f.br(room, body, exit);

            f.switch(body);
            self.emit(&mut f, &arm)?;
            f.emit(Op::Call {
                callee: Symbol::new(format!("{}.entry", t.name)),
                args: Vec::new(),
            });
            self.emit(&mut f, &disarm)?;
            let ca = f.def(
                LirTy::I32,
                Op::Addr {
                    sym: Symbol::new(format!("{tick}.count")),
                    offset: 0,
                },
            );
            let now = load(&mut f, &space, ca);
            let aa = f.def(
                LirTy::I32,
                Op::Addr {
                    sym: Symbol::new(alive),
                    offset: 0,
                },
            );
            store(&mut f, &space, aa, now);
            let one = f.konst(LirTy::I32, 1);
            let s2 = add(&mut f, s, one);
            store(&mut f, &space, sa, s2);
            let i2 = add(&mut f, hp[0], one);
            f.jump(h, vec![i2]);

            f.switch(exit);
        }
        f.term(Terminator::Ret(None));
        Ok(self.unit(name, name, data, vec![f.finish("dispatch")]))
    }

    // ---- rt.panic ----

    fn panic(&mut self) -> Result<LirUnit, MidFailure> {
        let mut f = Func::new(sym("rt.panic.enter"), true);
        let mut ops = Vec::new();
        // First the break of every timer claimed with `break:` (5.1a rule 5).
        for t in self.input.pwm.iter().filter(|t| t.brk) {
            ops.extend(self.seq("break_off", &[Arg::Periph(t.timer.clone())])?);
        }
        for p in &self.input.pins {
            if let Some(high) = p.safe_high {
                let args = [Arg::Periph(p.port.clone()), Arg::Int(u64::from(p.bit))];
                ops.extend(self.seq(if high { "set" } else { "clear" }, &args)?);
            }
        }
        self.emit(&mut f, &ops)?;
        let (spin, _) = f.block(&[]);
        f.jump(spin, Vec::new());
        f.switch(spin);
        f.jump(spin, Vec::new());
        f.bound(spin, BoundKind::Unbounded);
        Ok(self.unit("rt.panic", "rt.panic", Vec::new(), vec![f.finish("panic")]))
    }

    // ---- the boot plan ----

    fn plan(&self, has_early: bool) -> Result<BootPlan, MidFailure> {
        let words = self.facts.vector_words();
        if words < 2 {
            return Err(internal("a vector table without a reset slot"));
        }
        let mut vectors: Vec<Option<Symbol>> = vec![None; (words - 1) as usize];
        vectors[0] = Some(sym(RESET_FN));
        // Thumb: words 2 (NMI) and 3 (HardFault) are never zero in a passing image (ticket C6,
        // L571). Unbound, they name the fail-closed panic entry (outputs safed, then a spin).
        // AVR words 2 and 3 are ordinary interrupt slots and stay as the plan binds them.
        if !self.input.isa.as_str().starts_with("avr") && words >= 4 {
            vectors[1] = Some(sym("rt.panic.enter"));
            vectors[2] = Some(sym("rt.panic.enter"));
        }
        for (w, c, _) in self.bound_vectors()? {
            if w < 2 || w >= words {
                return Err(internal(format!("vector word {w} outside the table")));
            }
            vectors[(w - 1) as usize] = Some(Symbol::new(format!("{}.isr", c.name)));
        }
        Ok(BootPlan {
            arch: self.input.isa.clone(),
            space: self.input.ram.0.clone(),
            vectors,
            early: has_early.then(|| sym("rt.boot.early")),
            park: self.input.identity.is_some().then(|| sym("rt.boot.park")),
            init: self.input.init.clone(),
            entry: sym("rt.boot.entry"),
            idle: self.input.idle,
        })
    }
}

/// `word += 1` for the data word `sym` (a release count).
fn bump_word(f: &mut Func, space: &Symbol, sym: String) {
    let a = f.def(
        LirTy::I32,
        Op::Addr {
            sym: Symbol::new(sym),
            offset: 0,
        },
    );
    let v = load(f, space, a);
    let one = f.konst(LirTy::I32, 1);
    let v2 = add(f, v, one);
    store(f, space, a, v2);
}

fn load(f: &mut Func, space: &Symbol, addr: Value) -> Value {
    f.def(
        LirTy::I32,
        Op::Load {
            space: space.clone(),
            class: MemClass::Plain,
            addr,
        },
    )
}

fn store(f: &mut Func, space: &Symbol, addr: Value, value: Value) {
    f.emit(Op::Store {
        space: space.clone(),
        class: MemClass::Plain,
        addr,
        value,
    });
}

fn add(f: &mut Func, a: Value, b: Value) -> Value {
    f.def(
        LirTy::I32,
        Op::Arith {
            op: ArithOp::Add,
            mode: IntMode::Wrap,
            a,
            b,
            site: None,
        },
    )
}
