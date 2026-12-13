# LATTICE acceptance record

LATTICE provides bounded context selection and receipts. The [project
index](projects/README.md) links WITNESS for replay and TICKET for synthetic
support context selection. The browser check uses WITNESS's public sample.

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Open [WITNESS](https://giodl73-repo.github.io/LATTICE/witness/) at 390 CSS pixels. Advance to steps four and five by keyboard and download each raw frame. | Validation moves from owed to attached. The frames match the corresponding native sample records. | Both downloads matched the native records byte for byte. See [WITNESS acceptance](projects/acceptance/witness.md). |
| One failure and recovery | Select validation and checkpoints at step five. Use the keyboard to stop and retry the engine. | Stop disables the stale download. Retry retains the step and filter, then restores the same frame. | The recovered download matched native frame five. See [WITNESS acceptance](projects/acceptance/witness.md). |
| Source-only delivery | From the LATTICE root, run `cargo run --locked -p ticket-core --example support-ticket`. | Three candidates meet the threshold and two unique references are selected. | The example selected reset-guide and prior-reset. The [TICKET record](projects/acceptance/ticket.md) also records the example's reduced-budget assertion and recovery. |

Tested revision: LATTICE `84b194fc364bad691a7088115ccad8cce617a21e`. Its WITNESS tree matches the [deployed build manifest](https://giodl73-repo.github.io/LATTICE/witness/BUILD-MANIFEST.json).

Environment and tool versions: Chromium via Playwright 1.63.0 at 390 by 844 CSS pixels. The deployed WITNESS engine uses Rust 1.95.0 and wasm-bindgen 0.2.127.

Reviewer and review date: Automated portfolio verification, 2026-12-13.

Decision and open evidence: The browser and locked native example passed on their synthetic fixtures. See the [integration contract](PROJECT_INTEGRATION.md) for release qualification.
