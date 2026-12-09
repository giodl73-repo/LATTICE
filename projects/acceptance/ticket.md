# TICKET membership and acceptance

This host-owned record points to the [project entry point](../ticket/README.md) and
retains the project's own review and verification responsibilities.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Run cargo run --locked -p ticket-core --example support-ticket at the LATTICE root. | Three of four references meet the threshold and two unique IDs are selected. | The locked command passed and selected reset-guide, prior-reset after three references met the threshold. |
| One failure and recovery | Inspect the fixture's duplicated reference and verify the selected IDs are unique. | The result retains reset-guide and prior-reset in that order. | Pending replay. |

Tested revision: bec041125a27e103c90618793dcb66c3b477972e
Reviewer and review date: Integrating agent, 2026-12-09.
Decision and open evidence: Initial membership record. Complete the pending checks before recording runtime acceptance.
