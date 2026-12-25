//! The backend interface: a backend names itself, lowers a verified unit or refuses with a defect,
//! and by default has no instruction-dependent variant.

use quartzite_lir::{LirUnit, Symbol, VerifiedBuild, verify_all};
use quartzite_mc::{McTable, thumb};
use quartzite_obj::{Backend, BackendDefect, InstructionRow, Obj};

struct Refuser;

impl Backend for Refuser {
    fn id(&self) -> Symbol {
        Symbol::new("native(test)")
    }

    fn lower(
        &self,
        _build: &VerifiedBuild<'_>,
        _unit: &LirUnit,
        _table: &McTable,
    ) -> Result<Obj, BackendDefect> {
        Err(BackendDefect::Unsupported("refuser"))
    }
}

struct Rowed;

impl Backend for Rowed {
    fn id(&self) -> Symbol {
        Symbol::new("native(rowed)")
    }

    fn lower(
        &self,
        _build: &VerifiedBuild<'_>,
        _unit: &LirUnit,
        _table: &McTable,
    ) -> Result<Obj, BackendDefect> {
        Err(BackendDefect::Internal("rowed".to_owned()))
    }

    fn with_instructions(&self, rows: &[InstructionRow]) -> Option<Box<dyn Backend>> {
        (!rows.is_empty()).then(|| Box::new(Refuser) as Box<dyn Backend>)
    }
}

fn row(name: &str) -> InstructionRow {
    InstructionRow {
        row: Symbol::new(name),
        cycles_lo: 1,
        cycles_hi: 12,
    }
}

#[test]
fn a_backend_reports_its_id() {
    assert_eq!(Refuser.id(), Symbol::new("native(test)"));
    assert_eq!(Rowed.id(), Symbol::new("native(rowed)"));
}

#[test]
fn lowering_refuses_with_the_backends_defect() {
    let units: Vec<LirUnit> = Vec::new();
    let vb = verify_all(&units, &[]).expect("an empty build verifies");
    let unit = quartzite_lir::parse_unit(b"lir 1\nunit u context c\n").expect("a bare unit parses");
    let got = Refuser.lower(&vb, &unit, thumb());
    assert_eq!(got.err(), Some(BackendDefect::Unsupported("refuser")));
    let got = Rowed.lower(&vb, &unit, thumb());
    assert_eq!(got.err(), Some(BackendDefect::Internal("rowed".to_owned())));
}

#[test]
fn the_default_has_no_instruction_variant_and_an_override_is_honoured() {
    let rows = [row("sdiv")];
    assert!(Refuser.with_instructions(&rows).is_none());
    assert!(Rowed.with_instructions(&[]).is_none());
    let variant = Rowed.with_instructions(&rows).expect("a variant for rows");
    assert_eq!(variant.id(), Symbol::new("native(test)"));
}
