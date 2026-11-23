# P2P locator exchange — legal analysis and gate

Status: **gated, 2026-11-23** (delegated best judgement). Engineering position, not legal advice. Added because
the 2026-11-07 estate review found no section on jurisdiction, takedown propagation through peers, or peer
obligations for the locator exchange described in the spec.

## What is materially different from hosting

A locator says *where an item can be found*; it does not host the bytes. That distinction changes the analysis but
does not end it: in this content domain, systematically pointing peers at infringing or non-consensual material is
itself the part that attracts attention. The product must not argue "we only pass pointers" as a complete answer.

## Decision

Peer-to-peer locator exchange stays **off** until the four questions below have written answers approved by the
owner and a qualified reviewer. Shipping the exchange without them is refused, even behind a feature flag: a flag
is not a legal position.

| # | Question | Required written answer | Acceptance |
|---|---|---|---|
| 1 | Jurisdiction | Which jurisdictions the exchange is offered in, and which are excluded | A signed scope list linked from this file; excluded regions are blocked at the API, not only in prose |
| 2 | Takedown propagation | How a takedown reaches every peer that holds the locator, and how fast | A design doc plus a drill showing a locator removed from all peer caches within the stated bound |
| 3 | Peer obligations | What a peer must do on receiving a challenge, and what happens on refusal | A written acceptable-use rule enforced by code (suspension/removal), not a community norm |
| 4 | Evidence and logs | What locator traffic is retained, for how long, and who can read it | `data/RETENTION.md` entry and a test proving deletion; logs never become a shadow record of browsing |

## Standing constraints while gated

- No locator is sent, received, cached or indexed by any shipping code path.
- A README or landing page must not advertise peer exchange as available.
- Local, single-instance metadata remains allowed; it is not a peer exchange.

## What this does not decide

This file does not pick jurisdictions, a retention period or a reviewer. Inventing those numbers would produce a
document that looks authoritative and is not. Reopening the exchange requires the four accepted answers linked here
and a commit that removes the gate in the same change.
