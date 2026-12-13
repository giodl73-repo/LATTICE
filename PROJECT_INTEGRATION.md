# Project integration

LATTICE owns the context algebra and shared crates, including [STAIRCASE](crates/staircase/). [TICKET](projects/ticket/) demonstrates bounded context selection with synthetic support data. WITNESS owns its capture and replay evidence. Preserve the workspace compatibility boundary in [maintenance](docs/MAINTENANCE.md).

## Shared operating rules

Follow the [portfolio project-hosting standard](https://github.com/giodl73-repo/giodl73-repo/blob/main/docs/project-hosting-standard.md). Keep the [project index](projects/README.md), [catalog data](projects/catalog.json), and [review roles](.roles/ROLE.md) in sync. Record the validation command, source revision, result, and outstanding evidence for changed public contracts.

## Workbench acceptance

Apply [CHARTER's workbench contract](https://github.com/giodl73-repo/CHARTER/blob/main/contracts/workbenches.md)
to LATTICE releases. Record the public route, synthetic fixture, expected
result, tested source tree, release receipt, commands, and observed evidence.

- At mobile width, open the launcher and standalone route. Use the keyboard
  to produce and inspect a result with the published engine.
- Exercise a supported interruption or failure. Verify current inputs
  survive recovery and stale downloads are unavailable.
- Compare an exported receipt or replay frame with its native fixture.
  Document any manual handoff and distinguish context selection, validation
  evidence, and replay in the acceptance record.

Use [WITNESS's acceptance record](projects/acceptance/witness.md) as the
browser example. For source-only projects such as TICKET, record the same
task and recovery evidence through the documented entry point.
