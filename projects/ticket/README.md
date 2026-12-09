# TICKET

TICKET is a source-only example of selecting context for a synthetic support
ticket. It uses [STAIRCASE](../../crates/staircase/src/lib.rs) for thresholding,
deduplication, and packing. The [ticket contract](src/lib.rs) defines the
domain types for support-ticket consumers.

From the LATTICE workspace root:

    cargo run --locked -p ticket-core --example support-ticket

The example scores four references. Three meet the threshold, and the final
pack contains two unique IDs in order: `reset-guide` and `prior-reset`.
All records and scores are synthetic.

STAIRCASE source revision: d6d02891d2dc85caa9b14e0e5034bbb8bbc19a05
TICKET source revision: 9132d4b1382be90412dd575c35d3ee5500cc4f47

See the [TICKET license](LICENSE) and [STAIRCASE license](../../crates/staircase/LICENSE).
