# WITNESS membership and acceptance

This host-owned record points to the [project entry point](../witness/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| Native task | From `projects/witness`, run `cargo run --locked -p witness-cli -- status` and `cargo run --locked -p witness-cli -- replay`. | The CLI is ready and replays the bundled native fixture. | Passed. `claude-session` reported seven events, its checkpoint, and two frontier entries. |
| One useful task | Open [WITNESS](https://giodl73-repo.github.io/LATTICE/witness/) at 390 CSS pixels. Use the keyboard to move to steps four and five and download each raw Rust frame. | Validation changes from owed to attached; each raw frame matches its corresponding record in `native-frames.ndjson`. | Passed. Both downloads matched the native sample records byte for byte. |
| One failure and recovery | At step five, select the validation and checkpoints filter, then choose Stop engine and Retry engine by keyboard. | Stop disables the stale download. Retry retains the step and filter and recreates the exact frame. | Passed. The recovered download matched native frame five. |

Tested revision: LATTICE `cda865ca353ef7d0b68b8443304836ffaf13298e`.
The [live build manifest](https://giodl73-repo.github.io/LATTICE/witness/BUILD-MANIFEST.json)
records staged commit `09ee4498942951391d360a2e068125ca19648d6a` and source tree
`bd35cfb4db91d349f11d8102503e7d8d7aa21fb4`, matching `projects/witness` at
the tested revision.

Reviewer and review date: Automated portfolio check, 2026-12-13.

Environment and tool versions: Deployed Rust 1.95.0 and wasm-bindgen 0.2.127.
Live Chromium through Playwright 1.63.0 at 390 by 844 CSS pixels. Reproduce
from TRACKER with `node scripts/check-workbench-ux.cjs <path-to-playwright>`.

Decision and open evidence: `cargo fmt --all -- --check` and
`cargo test --locked --workspace` passed, including 64 tests. The native
CLI and standalone browser use their separately named synthetic fixtures.

## Complete published event replay

At LATTICE `d98396c13d60fd4ad32adf0be14a9b2cf5c53e3d`, build
the native control from `projects/witness` and send frame indices 0
through 7, one per line:

    cargo +1.95.0 build --locked --release -p witness-web --example frame-control

Each control line contains the raw frame in its `Ok` field. All eight
strings matched the [published native frames](https://giodl73-repo.github.io/LATTICE/witness/native-frames.ndjson)
and the live downloads byte for byte. At 390 CSS pixels, keyboard replay
showed validation owed at step four and attached at step five. Stopping
disabled the export. Retrying retained step five and the evidence filter,
and restored its exact download.

The live manifest named staged revision `cf930b41fd27c94deeec0f91a52e9bcd92e79b7c`
and tree `7ad8bf53cb5ae4c29486cab29ba044a444c3f493`, matching the tested
LATTICE project tree. Verified on Windows with Chromium.

The hosted workbench and build guide link to the pinned LATTICE project
tree named in the [build manifest](https://giodl73-repo.github.io/LATTICE/witness/BUILD-MANIFEST.json).
The host verifies the staged tree before building. Source replay passes the
manifest's owner revision back to the extracted builder so that the hosted
pages and complete manifest can be reproduced byte for byte outside Git.
