//! What the qz tests share: the netlist of the ESC board, written where `qz` reads it.

use std::path::Path;

use cuprite_board::compile_board;
use cuprite_front::Source;

/// Compiles `board/esc_a.cup` of the scratch workspace `ws` with its packages, writes the carry
/// under `.lithos/` and returns its text.
pub fn write_netlist(ws: &Path) -> String {
    let read =
        |p: &Path| std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let texts: Vec<(String, String)> = std::fs::read_dir(ws.join("pkgs"))
        .expect("pkgs")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| ws.join("pkgs").join(n).join("facets.cupp").is_file())
        .map(|n| {
            let text = read(&ws.join("pkgs").join(&n).join("facets.cupp"));
            (n, text)
        })
        .collect();
    let packages: Vec<(&str, Source<'_>)> = texts
        .iter()
        .map(|(n, text)| (n.as_str(), Source { path: n, text }))
        .collect();
    let board = read(&ws.join("board/esc_a.cup"));
    let source = Source {
        path: "board/esc_a.cup",
        text: &board,
    };
    let c = compile_board(source, &packages).expect("the board compiles");
    let netlist = regolith_carry::print(&c.carry);
    let run = ws.join(".lithos/run/board/cuprite");
    std::fs::create_dir_all(&run).expect("mkdir");
    std::fs::write(run.join("esc_a@r1.board_netlist.lart"), &netlist).expect("write");
    String::from_utf8_lossy(netlist.as_ref()).into_owned()
}
