---
type: ADR
title: "AD 0078: Header-only ZIP listing collapse diagnostic"
description: "Add ReadArchive::collapsed_names so metadata-only consumers can refuse incomplete ZIP listing coverage without reading payloads."
tags: [decision, ADR-0078, api, zip]
status: active
---

# AD 0078: Header-only ZIP listing collapse diagnostic

## Context and authority

Ticket `2a88cd7f-07dd-4a0b-a09f-6a7560a753ce` explicitly requests a cheap public
signal on `ReadArchive`. A consumer computing member coverage from header CRC32
and size never reaches the extraction guards. ZIP's name-deduplicated listing
can therefore hide a shadowed payload from that consumer.

[DCR-009](DCR-009-collapse-dual-zip-to-single-zip-crate-backend.md) and the raw-directory guards already
separate attributable ambiguity from an unattributable loss of records. The
existing listing behavior is retained: attributable names remain visible so
unambiguous members can still be read; unattributable collapse refuses listing.

## Decision

Add `ReadArchive::collapsed_names(&self) -> Result<Vec<String>>` on the v2 read
handle. It returns the cached raw ZIP directory's ambiguous normalized names,
sorted and unique. A nonempty result means the caller cannot rely on the listing
for complete member coverage. If any missing records cannot be attributed, it
returns `OperationBlocked` with operation `collapsed_names`, never a partial
name list. Metadata parse/I/O errors propagate.

The ZIP implementation reads directory and local-header metadata, never entry
payloads, and requires no password. It uses the same cached file descriptor and
directory index as the existing listing/extraction guards. Its first scan is
O(directory records); later calls copy and sort the affected names. Like ordinary
unbudgeted listing, it accepts no extraction limits and can allocate in proportion
to directory size. It is not an integrity or general archive-validity check.

Other backends preserve listing records and return an empty vector without an
extra parse. Distinct raw names that normalize to one path remain separate ZIP
listing records; that condition alone is not a collapse. Existing by-name,
whole-view and unattributable-listing refusals keep their behavior. The deprecated
legacy facade gains no counterpart.

## Alternatives

- Change the listing return type or add per-entry flags: expands the public
  metadata shape when the caller needs an archive-level coverage decision.
- Reject all attributable duplicates from listing: removes the existing ability
  to inspect and read unrelated unambiguous members.
- Inspect payloads or infer completeness from extraction success: defeats the
  requested cheap, password-free inspection and does not help header-only callers.

## Affected artifacts and verification

The v2 handle dispatches through `ArchiveState` and `ReadBackend` to the ZIP
wrapper's raw-directory cache. `Operation::CollapsedNames` supplies its error
label. The public contract is documented on the method and in `CHANGELOG.md`.

`tests/collapsed_names_test.rs` covers differing duplicate payloads, sorted names,
cached calls, real AES encryption without a password, distinct names with a bad
payload CRC, preserved normalization collisions, unattributable collapse, and
the empty result from the other enabled backends. Existing duplicate guards
remain covered by the ZIP unit and single-entry parity tests.
