# LATTICE

Suppose an AI task needs context from two different collections. Which pieces
can you combine? Which evidence has to travel with them? If the budget is too
small, can you tell what was deferred and why? LATTICE gives you a way to
compute those decisions and inspect a receipt for the result.

<a href="https://giodl73-repo.github.io/LATTICE/?budget=4"><img src="docs/images/context-budget-four.png" alt="LATTICE budget-four result retaining four context items and one bond, with six deferred records across all stages" width="820"></a>

*At a budget of four items, the example retains the source pointer, policy,
receipt, and task intent. Select the image to explore the same budget.*

## Try selection, then replay

Open the [context workbench](https://giodl73-repo.github.io/LATTICE/?budget=4)
and change the grain budget. Try **Join** to combine the retained sets or
**Meet** to keep shared items. A budget below three triggers an explicit failure
because the sample requires its source pointer, policy, and receipt. Inspect
the deferred work and download the Rust result to keep the record.

Then try the [WITNESS replay](https://giodl73-repo.github.io/LATTICE/witness/)
to see how a source read, edit, validation, and checkpoint appear as the sample
advances. The [workflow walkthrough](https://giodl73-repo.github.io/NETWORK/journeys.html#lattice)
connects these two tasks. The [project catalog](projects/README.md) also
includes TICKET, a synthetic support-ticket selection example.

[Project integration](PROJECT_INTEGRATION.md) · [Review roles](.roles/ROLE.md) · [License and source rights](LICENSE)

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
| [MDCROP](https://github.com/giodl73-repo/MDKIT/tree/main/projects/mdcrop) | Index and select bounded, provenance-aware candidate context. |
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
