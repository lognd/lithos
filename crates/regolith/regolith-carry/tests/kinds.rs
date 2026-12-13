//! The kind registry `data/kinds.toml`.

use regolith_carry::{KindRegistry, KindRole};

#[test]
fn every_table_a_and_b_kind_has_a_row() {
    let r = KindRegistry::builtin();
    for s in [
        "Fit@1",
        "LoweringManifest@1",
        "Refines@2",
        "Transferred@1",
        "Proof@1",
        "TestResult@2",
        "Trace@1",
        "SenseChain@1",
        "Plant@1",
        "DriverConfig@1",
        "DutyMaxAllowed@1",
        "Register@1",
        "RegisterSet@1",
        "PowerModes@1",
        "SupplyEvent@1",
        "Obligation@1",
        "Dynamics@1",
        "Regmap@1",
        "Interface@1",
        "Body@1",
        "MassProps@1",
        "FeaResult@1",
        "TolResult@1",
        "Allocation@1",
        "Joint@1",
        "Conductances@1",
        "MechIntent@1",
        "BoardMech@1",
        "CableMech@1",
        "SystemMech@1",
        "InspectionPlan@1",
        "CapabilityProposal@1",
        "PropertyEnvelope@1",
        "NetworkOp@1",
        "CfdResult@1",
        "ThermalResult@1",
        "SurgeCases@1",
        "PressureEnvelope@1",
        "Instruments@1",
        "Ledger@1",
        "BuildReport@1",
        "SimObligations@1",
        "Coverage@1",
        "Counterexample@1",
        "BoardNetlist@1",
        "PinMap@1",
        "Refdes@1",
        "TestAccess@1",
        "BringupPlan@1",
        "PcbIntent@1",
        "PcbExtract@1",
        "LayoutCheck@1",
        "DcOp@1",
        "AcResult@1",
        "PartPick@1",
        "RtlNetlist@1",
        "Sv@1",
        "Constraints@1",
        "Memmap@1",
        "FsmTable@1",
        "IrqLines@1",
        "ClockDemands@1",
        "IoTiming@1",
        "StorageHistory@1",
        "BusProto@1",
        "DeviceModel@1",
        "SynthNetlist@1",
        "ImplResult@1",
        "SlackEstimatorFit@1",
        "Gains@1",
        "Roots@1",
        "FilterCoeffs@1",
        "Source@1",
        "ElectrothermalOp@1",
        "SimImage@1",
        "SimModel@1",
        "BenchProcedure@1",
    ] {
        assert!(r.lookup(s).is_ok(), "{s}");
    }
}

#[test]
fn roles_and_computed_from_rules() {
    let r = KindRegistry::builtin();
    let row = r.lookup("Register@1").expect("row");
    assert_eq!(row.role(), KindRole::Value);
    assert!(row.computed_from_required());
    assert!(row.names().iter().any(|n| n == "t_sample"));
    assert_eq!(
        r.lookup("Obligation@1").expect("row").role(),
        KindRole::Intent
    );
    assert_eq!(r.lookup("Proof@1").expect("row").role(), KindRole::Proof);
    assert_eq!(
        r.lookup("TestResult@2").expect("row").role(),
        KindRole::Ledger
    );
    assert!(
        !r.lookup("TestResult@2")
            .expect("row")
            .computed_from_required()
    );
    assert_eq!(r.lookup("Ledger@1").expect("row").role(), KindRole::Gate);
    assert_eq!(
        r.lookup("ClockDemands@1").expect("row").role(),
        KindRole::Intent
    );
}

#[test]
fn lookup_refusals() {
    let r = KindRegistry::builtin();
    assert_eq!(
        r.lookup("Nope@1").expect_err("x").code().to_string(),
        "R00803"
    );
    assert_eq!(
        r.lookup("Register").expect_err("x").code().to_string(),
        "R00803"
    );
    assert_eq!(
        r.lookup("Register@2").expect_err("x").code().to_string(),
        "R26002"
    );
}

#[test]
fn a_duplicate_row_fails_the_registry_build() {
    let text = "schema = 1\n[[kind]]\nschema = \"A@1\"\nnames = [\"a\"]\nrole = \"value\"\nowner = \"x\"\ncomputed_from = \"required\"\ncard = \"c\"\ntable = \"A\"\n";
    assert!(KindRegistry::from_toml(text).is_ok());
    assert!(KindRegistry::from_toml(&format!("{text}{}", &text[11..])).is_err());
    assert!(KindRegistry::from_toml(&text.replace("value", "sideways")).is_err());
}
