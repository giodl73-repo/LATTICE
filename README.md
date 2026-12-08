# LATTICE

**Project portfolio.** Context algebra and auditable harness replay. Projects include WITNESS. Start with the [project catalog](projects/README.md) for source and workbenches.

[Project integration](PROJECT_INTEGRATION.md) · [Review roles](.roles/ROLE.md) · [License and source rights](LICENSE)

**Auditable context algebra for AI systems.**

LATTICE models context as typed grains, bonds, closed cuts, frontiers, budgets,
packs, and receipts. It provides deterministic primitives for selecting,
combining, explaining, and replaying the context supplied to an AI system.

This public edition contains the product-neutral semantic core. It does not
include private deployment plans, customer material, approval records, or
organization-specific integrations.

See [`docs/MAINTENANCE.md`](docs/MAINTENANCE.md) for the public/private
promotion and compatibility boundary.

## Context & Harness family

LATTICE is the semantic-closure layer in a four-stage context-control family:

```text
Sources → FLETCH → MDCROP → LATTICE → WITNESS
           fetch     select     close       replay
```

| Repo | Responsibility |
|------|----------------|
| [FLETCH](https://github.com/giodl73-repo/FLETCH) | Acquire, verify, cache, partition, and bundle source material. |
| [MDCROP](https://github.com/giodl73-repo/MDVIEW/tree/main/projects/mdcrop) | Index and select bounded, provenance-aware candidate context. |
| **LATTICE** | Apply closure, meet/join, budgets, frontiers, packs, and receipts. |
| [WITNESS](projects/witness/) | Capture harness events, checkpoints, context deltas, and deterministic replay. |

LATTICE turns candidate context into an explainable closed context. It does not
fetch source bytes or own provider/session execution.

## Browser workbench

[Explore context algebra](https://giodl73-repo.github.io/LATTICE/): select
two public sample sets, meet or join retained context, adjust the grain budget,
and inspect deferred work and native receipt hashes. Real Rust runs as WASM.
[Architecture and fixture limits](docs/browser-algebra.md).

## Crates

| Crate | Role |
|---|---|
| `lattice-model` | Core grains, bonds, cuts, budgets, frontiers, and fixture types. |
| `lattice-core` | Public dependency policy and shared model exports. |
| `lattice-order` | Closure, meet, join, order, and diagnostic operations. |
| `lattice-registry` | Source-pointer and deterministic registry contracts. |
| `lattice-store` | Local persistence and transaction-safe materialization. |
| `lattice-crop` | Optional graph partitioning boundary through METIS-CORE. |

## Design principles

- Context decisions should be deterministic and receipt-backed.
- Required closure material must not be silently dropped to fit a budget.
- Source content remains with its owner; LATTICE stores pointers and derived
  semantic records.
- Product and provider integrations belong at the edges, not in the core model.
- The only external graph dependency is
  [METIS-CORE](https://github.com/giodl73-repo/METIS-CORE).

## Development

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings -A clippy::too-many-arguments
cargo test --workspace
```

### Retained closure proof

The focused public-API proof records one accepted tiny closure and one
structured failure when required grains exceed the declared budget:

```powershell
cargo test -p lattice-order --test closure_proof
```

The retained fixture expects the accepted cut to close within budget with 10
grains, 20 bonds, and one closure receipt. The rejected case returns
`budget_failure` with `required_closure_exceeds_budget`; required context is
never silently truncated.

## Status

This is an early public core extracted from a larger incubation codebase. The
semantic model and deterministic fixture suites are implemented; stable package
APIs and crates.io publication are not yet promised.

## License

MIT. See [`LICENSE`](LICENSE).

[Project catalog](projects/README.md)
