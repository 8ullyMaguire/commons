# Commons — the first deployment, and nothing else until then

**Decision 2026-11-23 (delegated best judgement).** The 2026-11-07 review measured 831,000 words of code with no
deployment: the largest unshipped project in the estate. More features are more bets on the same untested premise.
The estate's own ADR 0079 says a new shared service needs a real consumer; this is the corresponding test for a
library-mode product.

## What ships first

One **library-mode** instance on a named host, with one dataset. Index mode is explicitly out of scope — the spec
defines it but no deployment has named a database or a second consumer. The host and the dataset are **owner
inputs**; the manager does not guess a hostname, deploy a binary or choose someone else's catalogue.

## Preconditions (exact unblocks)

1. Owner names the host and a dataset with permission to use it.
2. Owner commits or hands over the dirty `crates/commons-feed/src/lib.rs`; no deployment is built from a tree whose
   owner edits are unaccounted for.
3. The host has a named port, unit, log path and `/healthz` route; no port guessing.
4. Manager does not deploy. An operator runs the release on the named host.

## Success gates

- `curl -fsS http://<host>:<port>/healthz` returns 200 with a version string.
- One real item from the named dataset is visible through the library-mode read API, with its source recorded.
- One restart is performed and the item is still there — the claim is a deployment, not a process that happened to
  start.
- The log path contains no error during the restart; the version string is pasted into `docs/HANDOFF.md`.

## Freeze

Until those four gates are pasted into the handoff, no new content type, plugin, UI surface or index-mode work starts.
This is a sequencing decision, not a claim that the deployment exists.

## Not claimed

No deployed hostname, no dataset chosen, no build run, no test result. This file is the plan the owner can execute;
it is not evidence of execution.
