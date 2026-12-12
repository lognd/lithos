T50602 fit_workspace_dirty
`check --release` reads a fit carry whose request records `vcs_revision: <hash> dirty`; message: `fit app.plant.k was run from a dirty workspace; commit and re-run lithos identify`
fix: run the step, sync or disposition the message names (`lithos bench ..`, `lithos sync`)
