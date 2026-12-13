# Public Core Wave

## Goal

Publish the product-neutral LATTICE semantic core without private deployment,
customer, funding, or approval material.

## Pulses

| Pulse | Status | Deliverable |
|---|---|---|
| 01 | complete | Extract buildable core crates and scrub organization-specific policy. |
| 02 | complete | Add public README, product plan, license, roles, and CI. |
| 03 | complete | Validate formatting, linting, tests, and publication scan. |

## Validation

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings -A clippy::too-many-arguments
cargo test --workspace --locked
git diff --check
```

## Catalog membership validation

On base bec041125a27e103c90618793dcb66c3b477972e, the Rust CHARTER CLI passed structural membership
for WITNESS and TICKET. WITNESS retains its project-local panel. TICKET's
pinned import has no local panel, so the catalog names LATTICE's panel
as its accountable reviewer. The locked TICKET example selected the two
documented unique references after three of four met the threshold.
The remaining runtime and replay checks are recorded in each member's
host-owned acceptance file.

## CHARTER workbench acceptance pilot

On LATTICE base `cda865c`, the [integration contract](../../../PROJECT_INTEGRATION.md#workbench-acceptance)
records project task, recovery, and native output expectations. The
[WITNESS record](../../../projects/acceptance/witness.md) captures the public
validation transition, exact native frames, and Stop/Retry recovery.
The [TICKET record](../../../projects/acceptance/ticket.md) captures the
locked source-only deduplication example. Both members passed the native
CHARTER check and launcher catalog parity.
