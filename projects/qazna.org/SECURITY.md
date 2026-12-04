# Security reporting

The current development branch is intended for local experiments. Public multi-user operation is not implemented. The operator token grants access to all operator routes; it does not replace authorization for individual residents or accounts.

Registrar-issued personal and representative keys have distinct scopes for membership and daily statements. A detailed statement requires a separate key even for a reader who can view membership. Replacement, expiry and revocation are checked in PostgreSQL on each request. Keep keys out of URLs and logs. [Resident access scope](docs/recovery-and-access.md#resident-and-representative-access)

Do not publish active credentials, personal data or exploit details in public issues. Use GitHub's **Report a vulnerability** feature if it is enabled for this repository; otherwise arrange a private channel with the maintainer through their public profile first. Private reporting and a round-the-clock response service are not assumed to exist.

Include the commit, environment, a minimal synthetic-data reproduction and the impact on accounting integrity, privacy or availability. There is no established remediation deadline yet. An external pilot requires access controls, protected transport, dependency review and verified backup restoration.

See the [AI threat model](docs/ai-safety.md) for implemented evidence checks, constrained model tests, worker fencing and explicit deployment gaps. AI commentary does not authorize economic actions.

Only the operator can reserve or settle confirmed work. The service derives the resident, amount and treasury account from the recorded assignment. A private statement key grants read access only. A correction below an amount already paid raises a review item on the statement and cannot initiate a debit. See [paying confirmed work](docs/development.md#paying-confirmed-work).
