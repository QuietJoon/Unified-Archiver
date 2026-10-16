---
type: Overview
title: "Architecture insights"
description: "Traces that start from a knowledge-graph signal (graphify-out/) and are checked against source before anything is concluded. Advisory analysis, not decisions."
tags: [architecture, insight, index]
timestamp: 2026-10-16T00:00:00Z
status: active
---

# Architecture insights

Each document here starts from a signal in the repository's knowledge graph (`graphify-out/`, built
by graphify) — a bridge node, a surprising connection, a suggested question — and follows it into the
code. The graph only says where to look. Every conclusion is taken from source, and each claim is
tagged with how it is known: read in source, executed, inferred, or read from the graph alone.

These are advisory analyses. They do not change records; where one finds a record or a code comment
that disagrees with the source, the correction is an owner decision, made through the record's own
amendment process.

Security weaknesses are not written up here. This directory is tracked and published with the
repository, so a trace that finds one files it as a TicGit ticket instead and leaves it out of the
document.

## Documents

* [Why UnRAR's `File` class bridges the knowledge graph](unrar-file-bridge.md) — the bridge is mostly
  a graph artifact; the live coupling is by-name archive and volume opens, UnRAR-written staging
  files, and a process-global error channel, with five correctness findings for the RAR wrapper.

## Reading graphify output on this repository

The vendored UnRAR C++ (`src/ffi/native/unrar/`) is about a quarter of the graph, and a handful of
mis-resolved edges join it to the Rust code. Until those are excluded or repaired, bridge and
god-node rankings are dominated by vendored-code artifacts; see the first document's Part 1.
