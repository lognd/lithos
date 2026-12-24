//! `quartzite-emit` (layer L6): stage 9 binary verifier, sim image, `LoweringManifest@1`, `Register@1`,
//! `RegisterSet@1`, and the test-only `cc` backend behind the feature `cc_oracle` (lithos 14.1.2, 14.4
//! IC-OBJ; quartzite 29.5.3 AN1 to AN11).
//!
//! Specified by lithos 14.1 (tasks T21, T22, T23); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//! Stage 9 depends on `quartzite-obj` and `quartzite-mc` and imports no backend (AN1).
//!
//! Ticket ~ST200V7: [`stage9::verify_image`] is written; the sim image, the manifests and the `cc`
//! backend are not yet.

pub mod stage9;

pub use stage9::{
    An3, An6, An7, An8, An9, An10, An11, ImageFacts, ImageInit, ImageRegion, VerifiedImage,
    VerifyDefect, verify_image, verify_image_with,
};
