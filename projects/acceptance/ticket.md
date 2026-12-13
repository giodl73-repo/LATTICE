# TICKET membership and acceptance

This host-owned record points to the [project entry point](../ticket/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run cargo run --locked -p ticket-core --example support-ticket at the LATTICE root. | Three of four references meet the threshold and two unique IDs are selected. | The locked command passed and selected reset-guide, prior-reset after three references met the threshold. |
| One failure and recovery | In a clean checkout, temporarily change the [support-ticket example](../ticket/examples/support-ticket.rs) fold budget from 2 to 1. Run the same locked command, restore the example, and rerun. | The example asserts that both expected references must be selected. Restoring the budget satisfies the same assertion. | The reduced budget selected only reset-guide and the assertion exited 101. Restoring the original budget returned exit 0 and both expected IDs. |
| Duplicate input handling | Run the same example with its two `reset-guide` candidates. The example asserts the unique selected IDs. | The result retains `reset-guide` and `prior-reset` in that order. | Passed. Three candidates met the threshold. The pack retained two unique IDs. |

Tested revision: LATTICE `cda865ca353ef7d0b68b8443304836ffaf13298e`.
Reviewer and review date: Automated portfolio check, 2026-12-13.
Decision and open evidence: The locked example verifies thresholding and
deduplication for these four synthetic references.
