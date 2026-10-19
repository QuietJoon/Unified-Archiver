---
type: ADR
title: "AD 0079: One-pass member CRC32 and measured size"
description: "Expose bounded ID-keyed member fingerprints with explicit partial results and failure scope on the v2 read handle."
tags: [decision, ADR-0079, api, inspection]
status: active
---

# AD 0079: One-pass member CRC32 and measured size

## Context and authority

Ticket `7fd0626a-9cf0-402c-b7e2-e86796a226ca` explicitly requests a public
v2 API for scanners that need `(CRC32, measured uncompressed size)` without
extracting an archive to disk or restarting decompression for every CRC-less
member. TAR, raw streams and ISO usually have no per-member header checksum;
ZIP AE-2 and 7z without kCRC also need payload reads. A 7z table of contents does
not remove the cost of repeatedly decoding a shared solid block.

## Decision

Add `ReadArchive::resolve_member_fingerprints(MemberFingerprintOptions)` and
re-export its options, fingerprint and report types from the crate root. The
default selection is every regular file without a listing CRC32. Explicit IDs
select regular files with or without stored CRC32; repeated IDs coalesce. Unknown
IDs and non-files fail preflight. An explicit empty selection reads no payload.
IDs select records; normalized names only guard against listing drift. ZIP's
incomplete-listing refusal applies even if the default selection appears empty:
an omitted record might be the member lacking a CRC32. An explicit empty ID set
still performs no payload work and makes no coverage claim.

Each backend uses one handle and one payload traversal. ZIP seeks independently
compressed records within that handle. 7z decodes each shared block once; skipped
members needed to align its decoder are consumed. UnRAR pushes `RAR_TEST` chunks
through its data callback. Libarchive walks headers and borrowed readers forward.
There is no per-entry reopening fallback and this operation stages no payload to
disk. Existing SFX opening may already have staged a source. Decoder dictionaries
and backend metadata remain outside the fixed payload buffer.

Preflight failures return `Err`. Once traversal begins, the report retains
completed ID-keyed fingerprints. A selected member's open/read/declared-size
failure is its entry result. Container open/header/skip failures, runtime policy
limits and cancellation are pass errors. The first failure stops traversal:
there is no attempt to recover a solid decoder or claim results for later IDs.
Every requested ID without a member result appears in `unvisited_ids`, including
a partially decoded member interrupted by a policy limit or cancellation. The
report's `is_success` requires all selected members to succeed. It makes no
integrity claim for unselected members or the rest of the container.

`ExtractionLimits` applies to the whole listing population and the selected
members' declared and measured sizes. Ratio checks use known member compressed
sizes and the archive payload size; a missing member denominator is not invented.
Declared sizes must equal measured sizes. Unknown sizes are measured normally.
Limits bound selected output bytes, not decoder dictionary allocations or CPU
spent traversing skipped data. The opening-only SFX staging cap is not applied
retroactively to this already-open handle. The v2 read handle does not yet expose
the legacy facade's limits-aware SFX constructors; this existing parity gap is
unchanged by the payload resolver.

The existing `ProgressCallback` reports cumulative selected bytes and an optional
sum of declared sizes. Returning `Break` cancels. Polling occurs before listing,
between members and at decoded chunk boundaries, including 7z alignment drains.
Native header/skip calls and decoder initialization may not be interruptible.
The existing callback re-entrancy restriction still applies. The 7z implementation
must use an error to leave the entire upstream traversal: its callback's `false`
value only stops the current block.

## Alternatives

- Expose the private digest map: loses measured sizes, caller limits, cancellation
  and partial error scope. Its per-entry fallback also fails the one-pass contract.
- Publish a general reader visitor: exposes callback ordering and lifetimes and
  does not fit UnRAR's push interface without extra buffering or concurrency.
- Continue after member errors: useful for some independent ZIP entries, but
  requires backend-specific recovery and potentially unsafe solid-state guesses.
  A uniform stop-on-first-failure report preserves evidence without that promise.

## Affected artifacts and verification

The new operation has a typed `Operation` label, a dedicated internal collector
and a required v2 `ReadBackend` traversal. Shared counting enforces checked byte
totals, limits and exact declared sizes before returning a fingerprint. The
legacy digest's DCR-011 semantics and fallback remain unchanged.

Verification covers known independent CRC32/size values, duplicate normalized
names, unknown sizes, solid-block selection, partial reports, container failure,
limits and cancellation. Removing the source pathname after decoding begins
checks that later selected members do not require reopening it. The final gate
must include the new integration target and existing digest tests.
