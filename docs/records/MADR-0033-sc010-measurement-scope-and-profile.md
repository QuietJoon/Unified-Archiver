---
type: ADR
title: "AD: SC-010 is scoped to a defined measurement; the 1.2x ceiling stands"
description: "Disposes of ticket 2cc90a77. The reported 5.14x shortfall against 7-Zip was a build-profile artifact — the comparison ran under `cargo test` at opt-level 0 against a release 7zz. SC-010's ceiling is unchanged at 1.2x; what changes is that the criterion now names its baseline, profile, destination, fixture set and per-shape scope. On the corrected measurement SC-010 is not met, by 1.27x-1.38x rather than 5.14x."
tags: [decision, ADR-0033, R0002-0056, R0002-0081, R0002-0083, OI-0056-010]
generated:
  by: claude-code/claude-opus-5
  at: 2026-09-10T00:00:00Z
status: active
---

# AD: SC-010 is scoped to a defined measurement; the 1.2x ceiling stands

## Context and Problem Statement

Ticket `2cc90a77` reported that SC-010 was not met: extraction of the performance fixture measured
5.14x a native 7-Zip against a documented 1.2x ceiling. The ticket was filed after R0002-0056 fixed
a malformed `7zz` invocation — `-o` and the destination had been passed as separate argv entries,
which 7-Zip rejects, so the measurement had silently fallen back to `unzip` and the lane had never
compared against 7-Zip at all. The ticket asked whether 1.2x against 7-Zip was still the target,
whether the ceiling should be stated per baseline, or whether SC-010 intended something narrower
than whole-archive extraction wall-clock.

The premise did not survive its own control. The lane ran under `cargo test`, and `Cargo.toml`
declares no `[profile]` section, so it compiled this crate *and* `zip`, `flate2`, `miniz_oxide` and
`crc32fast` at opt-level 0 with debug-assertions, then compared them against a release-optimized,
hand-written-assembly `7zz`. Unoptimized DEFLATE inflate of that fixture costs about 47 ms on its
own, measured with this crate absent from the process entirely — the whole of the ~48 ms the ticket
attributed to unified-archive. The identical assertion, with the ceiling untouched, passes under
`--release`.

Two further defects sat underneath. The fixture was degenerate: `(0..=255).cycle()` offset by
`idx % 17` has period lcm(256, 17) = 4352 bytes, so each 1 MiB member was 241 copies of one block
and all ten members were byte-identical, giving a 78 KiB archive that expanded to 10 MiB at about
137:1. Its own comment described it as "varied enough not to be trivially compressible". At the
native 9.4 ms that implies 7.8 MiB/s of DEFLATE *input* against 1068 MiB/s of *output* — the lane
was measuring LZ77 match-copy and filesystem syscalls, not decode. And a single ten-entry shape
could not observe the cost that actually dominates: the ratio is a function of average entry size,
and at ten entries the per-entry charge is under 5% of the measurement, inside `7zz`'s own startup
noise.

Nothing in SC-010's wording forbade any of this. The criterion read:

> **SC-010**: [TARGET] Extraction performance is within 20% of native 7zip command-line tool for
> identical operations across all supported formats (measured by extraction throughput in MB/s).
> **Current status**: No benchmark artifacts exist; this is a performance target, not a validated
> criterion.

It named a baseline tool but not a version, no build profile, no destination, no fixture, and no
statement of whether the baseline's process startup counts against it. Every one of those moves the
result by more than the 20% the criterion is about. The initial commit had included "when
extracting the same archive on identical hardware with identical output destination" — the only
measurement scoping it ever carried — and that clause was deleted in commit `0f24216`.

The 1.2 constant has no decision-record authority: a search of all 315 files under `docs/records/`
plus `index.yaml` for `sc-010`, `sc010` and `native 7zip` returns zero hits. It is an arithmetic
restatement of "within 20%" that propagated from `spec.md` through the contracts, plan, research
and tasks documents into `SC010_MAX_RATIO`, then into OI-0056-010, `docs/backlog.md`, and the
CHANGELOG's phrase "documented 1.2x ceiling" — a citation loop whose root is a spec line that
labels itself unvalidated.

## Decision Drivers

* A ceiling must not be relaxed to accommodate a measurement that was wrong. R0002-0083 exists so
  that a change to this constant cannot pass silently, and moving it in response to a build flag is
  exactly the failure that finding guards against.
* Equally, the project must not fund optimization work against a number that does not measure what
  it claims. Per-byte, in user CPU, this crate's inflate is already competitive.
* A criterion that does not state its measurement cannot be met or missed — it can only be argued
  about. Whatever the ceiling's value, the scope has to be written down.
* A lane that always fails is a lane nobody reads. The previous one compared against nothing for
  months without anyone noticing, which is the concrete cost of an ignored signal.
* The residual gap is real and should be visible, not absorbed into a relaxed threshold.

## Considered Options

1. **Keep 1.2x as a hard target and treat the shortfall as performance work.** Commits the project
   to optimization driven, in its headline figure, by a build-flag artifact.
2. **State the ceiling per baseline.** `7zz` and `unzip` differ by roughly 3x, so one number cannot
   mean the same against both — the ticket is right about that. But once profiles match the
   direction inverts: release unified-archive measures well under `unzip`. Worth doing as scoping;
   it does not resolve the ticket, because the baseline was never the problem.
3. **Read SC-010 as something narrower than whole-archive wall-clock.** Its literal wording
   (throughput in MB/s) does diverge from a duration ratio once one side carries process startup.
   Real, but partial: it addresses neither profile, fixture, nor shape-dependence.
4. **Relax or retire the ceiling** on the grounds that 1.2 is an unsourced planning-phase
   aspiration. Available — no policy forbids it — but it would concede a promise to a measurement
   error.
5. **Fix the measurement, keep the ceiling, define the scope, and track the residual separately.**

## Decision Outcome

Option 5, with options 2 and 3 folded in as scope definitions rather than as changes to the
ceiling's value.

`SC010_MAX_RATIO` stays at 1.2. The R0002-0083 sentinel that pins it stays in the default test
lane, and is untouched by this decision.

The comparison moves from an `#[ignore]`d test to `benches/extraction_ratio.rs`. `benches/` was
already its documented destination (R0074-0070) and OI-0056-010 called the move defensible; what
forces it is that `cargo bench` uses the `bench` profile, which inherits `release`, so the two
sides are built alike. `test = false` on the `[[bench]]` entry is part of the fix: cargo runs a
`harness = false` bench target under `cargo test` unless told otherwise, which would reintroduce
the artifact.

SC-010's measurement is defined as follows.

* **Baseline** — the 7-Zip command-line tool (`7zz`, else `7z`), version recorded in the run's
  output. `unzip` is not a substitute; an absent baseline is a setup error, not a pass.
* **Profile** — optimized on both sides. A debug-profile run is not a valid SC-010 measurement and
  the bench says so in its own header when `debug_assertions` is on.
* **Destination** — one caller-chosen root, honoured from `TMPDIR`, written by both sides. This
  restores the intent of the deleted "identical hardware with identical output destination" clause.
* **Scope of the timer** — library time in-process, including `Archive::open` (R0002-0057);
  baseline time as a whole process. That asymmetry favours this crate, because the baseline's
  `exec` and dynamic-link cost — measured at roughly 3.2 ms, a large share of a ten-millisecond
  result — sits in the denominator. It is reported beside every ratio rather than subtracted,
  because subtracting it would produce a number no stopwatch could reproduce.
* **Sampling** — one discarded warm-up and five interleaved samples per side, medians compared
  (R0002-0081), with both sides' min/median/max printed. The previous lane kept its numbers only
  inside the assertion's failure message, so a pass discarded its own measurement.
* **Fixture set** — payloads from a xorshift64* generator, which do not compress, across four
  shapes spanning four orders of magnitude of entry size: `single_large` (1 x 32 MiB), `ten_mib`
  (10 x 1 MiB), `many_small` (500 x 64 KiB) and `tiny_swarm` (2000 x 1 KiB).
* **Per-shape scope** — `single_large` and `ten_mib` are in scope for the promise. `many_small` and
  `tiny_swarm` are measured and ratcheted but make no claim against the ceiling: their cost is a
  per-entry charge this crate chose and 7-Zip did not, not the whole-archive extraction speed
  SC-010 is about.
* **Promise versus ratchet** — the bench exits non-zero only when a shape is worse than its
  recorded value. An unmet promise is printed in full on every run and cannot be mistaken for a
  pass. Tying the exit status to the promise would make the bench fail every run.

## Consequences

On the corrected measurement **SC-010 is not met**, on the in-scope shapes, by 1.27x at one large
entry and 1.38x at ten — against 1.2x. That is a real gap and it is not relaxed away. It is also
not 5.14x, and the difference matters: at one entry there is almost no per-entry cost to blame, so
what remains is the decode and write path itself — `miniz_oxide`'s inflate against 7-Zip's
hand-optimized one, plus two `fcntl(F_FULLFSYNC)` calls the baseline never performs.

The out-of-scope shapes are worse and now visible: 4.4x at 500 x 64 KiB and 5.5x at 2000 x 1 KiB.
The dominant cost there is per-entry durability — `AtomicOutputFile::commit` fsyncs the payload
file and `sync_parent_dir` fsyncs its directory, so two full-barrier syncs per entry, on top of
tempfile-plus-rename atomic staging. `7zz` imports no `fsync` at all. On Apple targets Rust maps
both `sync_all` and `sync_data` to `F_FULLFSYNC`, so the `sync_all`-over-`sync_data` reasoning
recorded in R0080-0071 is a no-op on this platform. Reversing that policy is a durability decision
with its own record, not a tuning change, and is tracked separately.

Ratchet values are host-specific and are recorded with the machine that set them. Re-record them
deliberately and with a reason; nudging one until the bench goes green defeats its purpose.

Two documents described the gate incorrectly and are corrected alongside this record: OI-0056-010
and `docs/backlog.md` both state that the default lane *asserts* the ratio. It did not — the lane
was `#[ignore]`d and `scripts/release-gate.sh` does not pass `--ignored`, so no gate was ever red
on this. The only default-lane assertion is, and remains, the R0002-0083 sentinel on the constant.

As literally worded — throughput in MB/s, across all supported formats — SC-010 still has not been
measured. This decision defines the measurement for ZIP extraction as a duration ratio; extending
it to the other backends, and to a full-scale fixture of the kind `research.md` prescribes, remains
open work.

## Amendment (2026-09-10, ticgit `19bf87` — the measurement covers 7z and TAR, and the tar lane
moves the diagnosis)

This record defined SC-010's measurement for ZIP extraction and said that extending it to the other
backends "remains open work". Three of the four families are now measured. The fixture set gains a
family axis: `single_large` and `ten_mib` are repeated for **7z** (LZMA2, built by the baseline
archiver) and **stored TAR** (also built by the baseline), so a family's number is comparable with
ZIP's rather than being read on its own. The per-entry shapes stay ZIP-only, because their cost is
this crate's own durability policy and is format-independent by construction.

**Measured, same host and destination as the original run:**

| lane | ratio | verdict |
|------|-------|---------|
| `zip/single_large` | 1.27x | not met |
| `zip/ten_mib` | 1.35x | not met |
| `7z/single_large` | 1.41x | **not met** |
| `7z/ten_mib` | 1.11x | met |
| `tar/single_large` | 0.73x | met |
| `tar/ten_mib` | 1.09x | met |

**The `tar` lane is the one that changes what is known, and it changes it in the opposite direction
from the guess.** Stored TAR has no decode at all, so it isolates the per-entry and write path from
the decoder. With the decoder taken out, this crate is *faster than the baseline* at one large entry
(0.73x) and level with it at ten (1.09x). So at these entry counts the write path — the atomic
tempfile staging and the two `fcntl(F_FULLFSYNC)` per entry — is **not** what costs the in-scope
gap. The consequence stands sharply: `zip/single_large`'s 1.27x and `7z/single_large`'s 1.41x are
decode cost, not I/O policy. The out-of-scope many-entry shapes remain a durability-policy story;
the in-scope ones are not, and this record previously named both causes together.

`7z/single_large` at 1.41x is now the worst in-scope lane and **its cause is not known**. Two
candidate explanations are already ruled out: the `tar` lane rules out the write path, and the
earlier `-mmt1/2/4/12` sweep across ZIP and LZMA2 found the baseline flat, so `set_thread_count(1)`
(the R0002-0009 memory-DoS mitigation) is not a threading gap being paid. What remains is LZMA2
decode itself. Saying "not known" is the accurate statement; the shape's `known_gap` says so too,
rather than repeating a hypothesis that has been refuted.

**RAR stays unmeasured, and this is a decision rather than an omission.** This crate cannot create a
RAR archive — the reader is the vendored UnRAR library and creation needs a third-party install on
one platform — so a RAR lane would need a committed fixture, and the project's RAR fixtures come
from `scripts/generate-rar-fixtures.sh`, a standalone script deliberately outside any build, test or
bench. A single committed fixture also could not span the entry-size axis the shapes exist to cover.
SC-010 is therefore measured for three of four families and unmeasured for the fourth, stated rather
than glossed.

**The MB/s wording.** SC-010 says "extraction throughput in MB/s" and this record defined a duration
ratio. For a fixed fixture the two are one statement — throughput is `bytes / time`, so the ratio of
throughputs is the reciprocal of the ratio of times and the byte count cancels. Rather than reword
the criterion, the bench now prints the absolute MiB/s for both sides beside every ratio, so the
criterion's own unit is answerable without arithmetic. The ratio remains what the ratchet is taken
on, because it is the quantity that is stable across fixtures.

**Scale.** `research.md` prescribes a 1 GB fixture and the shipped shapes top out at 32 MiB, sized
so a run does not exhaust `/Volumes/Temp`. The 1 GiB lanes now exist, one per family, behind the
`SC010_FULL_SCALE` environment variable. They are reported and never ratcheted: no value has been
recorded at that scale, and recording one means running it on a machine with the room and committing
the number with the host it came from.

