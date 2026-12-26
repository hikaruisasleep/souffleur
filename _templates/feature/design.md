---
type: design
title: "{Feature or Subsystem Name} — Design"
---

# {Feature or Subsystem Name} — Design

## Goal
{State what this work unit delivers and which section of `_shared/MVP.md` it satisfies.}

## Interfaces and Data Model
{List key structs, traits, file formats or module boundaries while keeping Post-MVP extensibility intact.}

## Edge Cases and Invariants
{List which invariants from `_shared/invariants.md` apply and how the code enforces them.}

## Verification Plan
{List runtime invariant assertions (debug vs. release fallbacks), untrusted-input boundary checks, headless fuzz targets and real-runtime userspace harnesses.}
