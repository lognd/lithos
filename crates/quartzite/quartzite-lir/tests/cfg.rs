//! The operand readers `operands` and `terminator_operands` (text order of the values an
//! operation or a terminator reads).

use quartzite_lir::{
    ArithOp, IntMode, Op, Symbol, Target, Terminator, Value, operands, terminator_operands,
};

fn v(n: u32) -> Value {
    Value(n)
}

#[test]
fn an_operation_reads_its_operands_in_text_order() {
    let add = Op::Arith {
        op: ArithOp::Add,
        mode: IntMode::Wrap,
        a: v(3),
        b: v(1),
        site: None,
    };
    assert_eq!(operands(&add), vec![v(3), v(1)]);
}

#[test]
fn a_store_reads_its_address_then_its_value() {
    let store = Op::Store {
        space: Symbol::new("ram"),
        addr: v(7),
        value: v(2),
        class: quartzite_lir::MemClass::Plain,
    };
    assert_eq!(operands(&store), vec![v(7), v(2)]);
}

#[test]
fn a_constant_reads_nothing() {
    assert_eq!(operands(&Op::Iconst(5)), Vec::<Value>::new());
}

#[test]
fn a_terminator_reads_the_condition_then_each_arm_in_order() {
    let br = Terminator::Br {
        cond: v(9),
        then: Target {
            block: 1,
            args: vec![v(4), v(5)],
        },
        otherwise: Target {
            block: 2,
            args: vec![v(6)],
        },
    };
    assert_eq!(terminator_operands(&br), vec![v(9), v(4), v(5), v(6)]);
}

#[test]
fn a_jump_reads_its_target_arguments() {
    let jump = Terminator::Jump(Target {
        block: 3,
        args: vec![v(8)],
    });
    assert_eq!(terminator_operands(&jump), vec![v(8)]);
}

#[test]
fn a_return_reads_its_value_and_a_trap_nothing() {
    assert_eq!(
        terminator_operands(&Terminator::Ret(Some(v(2)))),
        vec![v(2)]
    );
    assert!(terminator_operands(&Terminator::Ret(None)).is_empty());
    assert!(terminator_operands(&Terminator::Trap(0)).is_empty());
}
