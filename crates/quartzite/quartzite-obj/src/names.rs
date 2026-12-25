//! The canonical spelling of each closed enum of the records (29.5.7 Record encoding): one table per
//! enum gives its `Display` and the list of its values, read by the writers and the readers alike.

use quartzite_lir::named_enum;

use crate::annotation::AnnRowKind;
use crate::obj::{Binding, BlockEnd, RowKind, SymKind};

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(BlockEnd {
    Fall => "fall",
    Branch => "branch",
    Ret => "ret",
    Trap => "trap",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(SymKind {
    Fn => "fn",
    Object => "object",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(Binding {
    Local => "local",
    Global => "global",
    Weak => "weak",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(RowKind {
    Block => "block",
    Pool => "pool",
    Pad => "pad",
});

// frob:accept DUP002 because="spelling table of one closed enum; rows are the data, the shape is the macro input"
named_enum!(AnnRowKind {
    Block => "block",
    Pool => "pool",
    Pad => "pad",
    Veneer => "veneer",
});
