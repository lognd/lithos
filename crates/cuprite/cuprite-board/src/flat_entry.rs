//! What an entry of a scope names (cuprite 7.3, "The flat board"): its own name, if it gives
//! one, and each name of the scope that it speaks of, so that the flat board can write the name
//! the flat net has. Each reader returns `None` for a form that is cut short.

use crate::flat_read::{Decl, Names, at, delta, is_word, path_at};

/// Words of a claim that name nothing.
const NO_NAME: [&str; 22] = [
    "within",
    "on",
    "when",
    "and",
    "or",
    "not",
    "in",
    "is",
    "high",
    "low",
    "true",
    "false",
    "margin",
    "hold_off",
    "interval",
    "power_mode",
    "mating",
    "silicon_rev",
    "supply_event",
    "switch",
    "require",
    "progress",
];
const AFTER_CLAIM: [&str; 7] = ["source", "at", "proved_by", "ref", "over", "within", "when"];
const OF_THE_BOARD: [&str; 3] = ["hard_fault", "heartbeat", "dead_time"];
const ROW_KINDS: [&str; 8] = [
    "duty_max",
    "progress",
    "phase_limit",
    "drive_limit",
    "part_temp",
    "dead_time",
    "one_shot",
    "stored",
];

/// The tokens of an entry and the names found so far.
struct Reader<'a> {
    t: &'a [&'a str],
    names: Names,
}

impl Reader<'_> {
    fn w(&self, i: usize) -> &str {
        at(self.t, i)
    }

    /// Records the path that starts at `i`; the token after it.
    fn own(&mut self, i: usize) -> usize {
        let (j, q) = path_at(self.t, i);
        self.names.push((i, j, q));
        j
    }

    /// The names of a value source: `strap(net, ..)`, `register(part.field, ..)`, `host(part, over: bus)`.
    fn values(&mut self, mut i: usize, z: usize) {
        while i < z && i < self.t.len() {
            if ["strap", "register", "host"].contains(&self.w(i)) && self.w(i + 1) == "(" {
                i = self.source(i);
            } else if self.w(i) == "case" {
                i = path_at(self.t, i + 1).0;
            } else {
                i += 1;
            }
        }
    }

    /// One `strap(..)`, `register(..)` or `host(..)` that starts at `i`; the token after it.
    fn source(&mut self, i: usize) -> usize {
        let how = self.w(i).to_owned();
        let (mut depth, mut i) = (1, i + 2);
        while depth != 0 && i < self.t.len() {
            depth += delta(self.w(i));
            if ["levels", "reset"].contains(&self.w(i)) {
                while (![",", ")"].contains(&self.w(i)) || depth > 1) && i < self.t.len() {
                    i += 1;
                    depth += delta(self.w(i));
                    if depth == 0 {
                        break;
                    }
                }
                continue;
            }
            if is_word(self.w(i))
                && self.w(i) != "over"
                && (how != "register" || self.w(i + 1) == ".")
            {
                i = self.own(i);
            } else {
                i += 1;
            }
        }
        i
    }

    /// The tokens from `i` to the `;` that ends the field, groups passed.
    fn field_end(&self, mut z: usize) -> Option<usize> {
        while self.w(z) != ";" {
            if z >= self.t.len() {
                return None;
            }
            z = match self.w(z) {
                "{" => self.close(z, "}")?,
                "(" => self.close(z, ")")?,
                "[" => self.close(z, "]")?,
                _ => z + 1,
            };
        }
        Some(z)
    }

    /// The first `x` at or after `z`; the oracle does not balance here.
    fn close(&self, z: usize, x: &str) -> Option<usize> {
        (z..self.t.len()).find(|&k| self.t[k] == x)
    }

    fn bond(&mut self) {
        let a = self.own(1) + 1;
        let b = self.own(a) + 1;
        self.own(b);
    }

    fn parasitic(&mut self, name: &str) {
        let i = self.own(1);
        if name == "sequence" {
            self.own(i + 1);
        }
    }

    fn correlated(&mut self) {
        let mut i = 2;
        while i + 1 < self.t.len() {
            i = if is_word(self.w(i)) {
                self.own(i)
            } else {
                i + 1
            };
        }
    }

    fn testpoint(&mut self) {
        for i in 3..self.t.len() {
            if self.w(i - 2) == "net" && self.w(i - 1) == ":" {
                self.own(i);
            }
        }
    }

    fn boot(&mut self) -> Option<()> {
        let mut i = self.own(1) + 1;
        let (mut keys, mut depth) = (Vec::new(), 1);
        while i < self.t.len() {
            depth += delta(self.w(i));
            if depth == 1 && is_word(self.w(i)) && self.w(i + 1) == ":" {
                keys.push(i);
            }
            i += 1;
        }
        let ends: Vec<usize> = keys
            .iter()
            .skip(1)
            .copied()
            .chain([self.t.len().saturating_sub(1)])
            .collect();
        for (&i, &z) in keys.iter().zip(&ends) {
            let k = self.w(i).to_owned();
            if ["reset", "done"].contains(&k.as_str()) && self.w(i + 2) != "none" {
                self.own(i + 2);
            } else if ["mode", "loaded_by"].contains(&k.as_str()) {
                self.values(i + 2, z);
            } else if k == "debug" && (i..z.min(self.t.len())).any(|k| self.w(k) == "on") {
                let mut k = (i..self.t.len()).find(|&k| self.w(k) == "{")? + 1;
                while self.w(k) != "}" {
                    if k >= self.t.len() {
                        return None;
                    }
                    k = if is_word(self.w(k)) {
                        self.own(k)
                    } else {
                        k + 1
                    };
                }
            }
        }
        Some(())
    }

    fn stage(&mut self, i: usize, z: usize) {
        if self.w(i + 3) == "none" {
            return;
        }
        let (j, q) = path_at(self.t, i + 3);
        if q.len() > 1 || self.w(j) != "(" {
            self.own(i + 3);
        } else {
            for k in j..z {
                if self.w(k - 1) == ":" && is_word(self.w(k)) && self.w(k + 1) != "(" {
                    self.own(k);
                }
            }
        }
        self.values(j, z);
    }

    fn sense_chain(&mut self) -> Option<()> {
        let mut i = (0..self.t.len()).find(|&k| self.w(k) == "{")? + 1;
        while self.w(i) != "}" {
            let z = self.field_end(i)?;
            match self.w(i) {
                "plant" => {
                    self.own(i + 1);
                }
                "ref" => {
                    self.own(i + 3);
                }
                "stage" => self.stage(i, z),
                _ => {}
            }
            i = z + 1;
        }
        Some(())
    }

    /// The row kind and where it names a thing of its own: the token to go on from, and the name it gives.
    fn require_head(&mut self) -> (usize, String) {
        let (a, b) = (self.w(1).to_owned(), self.w(2).to_owned());
        if a == "progress" {
            (3, b)
        } else if ROW_KINDS.contains(&a.as_str()) && b != ":" {
            (self.own(2), String::new())
        } else if b == ":"
            && !ROW_KINDS.contains(&a.as_str())
            && !OF_THE_BOARD.contains(&a.as_str())
        {
            (2, a)
        } else {
            (1, String::new())
        }
    }

    /// The token to go on from after the word `i` of a claim.
    fn claim_word(&mut self, i: usize) -> usize {
        let x = self.w(i).to_owned();
        if ["source", "at", "proved_by", "ref"].contains(&x.as_str()) {
            let mut i = i + 1;
            while i < self.t.len() && !AFTER_CLAIM.contains(&self.w(i)) && self.w(i) != ";" {
                i += 1;
            }
            i
        } else if x == "over" {
            path_at(self.t, i + 1).0
        } else if !is_word(&x)
            || NO_NAME.contains(&x.as_str())
            || self.w(i + 1) == ":"
            || self.w(i - 1) == "."
        {
            i + 1
        } else {
            let j = path_at(self.t, i).0;
            if j < self.t.len() && self.w(j) == "(" {
                j
            } else {
                self.own(i)
            }
        }
    }

    fn require(&mut self) -> String {
        let (mut i, new) = self.require_head();
        while i < self.t.len() {
            i = self.claim_word(i);
        }
        new
    }

    /// Every word that a scope could know.
    fn any_entry(&mut self, name: &str) {
        let new_at = usize::from(["axis", "bus", "carry", "plant", "power_mode"].contains(&name));
        let (mut i, mut depth) = (1, 0);
        while i < self.t.len() {
            depth += delta(self.w(i));
            if i == new_at || !is_word(self.w(i)) || [".", "@"].contains(&self.w(i - 1)) {
                i += 1;
                continue;
            }
            let (j, q) = path_at(self.t, i);
            let key =
                self.w(j) == ":" && depth > 0 && !["power_mode", "axis", "refdes"].contains(&name);
            if !key {
                self.names.push((i, j, q));
            }
            i = j;
        }
    }
}

/// Sets `new` and `names` of an entry; `None` for an entry cut short.
pub(crate) fn analyse(d: &mut Decl) -> Option<()> {
    let strs: Vec<String> = d.toks.iter().map(|k| k.t.clone()).collect();
    let t: Vec<&str> = strs.iter().map(String::as_str).collect();
    let mut r = Reader {
        t: &t,
        names: Vec::new(),
    };
    let mut new = String::new();
    match d.name.as_str() {
        "bond" => r.bond(),
        "parasitic" | "sequence" => r.parasitic(&d.name),
        "correlated" => r.correlated(),
        "testpoint" => {
            r.w(1).clone_into(&mut new);
            r.testpoint();
        }
        "boot" => r.boot()?,
        "sense_chain" => {
            r.w(1).clone_into(&mut new);
            r.sense_chain()?;
        }
        "require" => new = r.require(),
        name => {
            let name = name.to_owned();
            if ["axis", "bus", "carry", "plant", "power_mode"].contains(&name.as_str()) {
                r.w(1).clone_into(&mut new);
            }
            r.any_entry(&name);
        }
    }
    d.names = r.names;
    d.new = new;
    Some(())
}
