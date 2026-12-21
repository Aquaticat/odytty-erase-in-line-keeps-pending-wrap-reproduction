# OdyTTY erase-in-line pending-wrap reproduction

This repository reproduces an OdyTTY `v0.17.5` bug against the report
`[Bug]: erase-in-line (CSI K) after a full-width row leaves the wrap pending`.

## What it reproduces

With DECAWM set,
printing into the last column sets OdyTTY's pending wrap.
A following `CSI K` (erase in line,
default parameter zero) blanks the last cell,
as DEC STD 070 and xterm specify,
but OdyTTY `v0.17.5` leaves the pending wrap set.
A printable character printed directly after the erase then wraps to the next row.

The test `erase_line_clears_pending_wrap` in `odytty_el_probe.rs` covers that case.
It prints a 24-column row into a 24-column terminal,
runs `CSI K`,
prints `X`,
and asserts that `X` replaces the erased last cell on row 0.
OdyTTY `v0.17.5` puts `X` on row 1 instead.

## Compared version

The workflow checks out OdyTTY at tag `v0.17.5`
and fails unless the checked-out commit is
`a12b66dfdc97e2789677c973ce19e1289af6c696`.
It installs the pinned Rust toolchain from OdyTTY's `rust-toolchain.toml`,
installs the Linux build packages OdyTTY needs,
builds the core test binary,
and runs the asserting test in the last step.

## How to read a run

Open the Actions run for a push or a manual `workflow_dispatch`.

- The steps before `Run asserting test` show the checkout,
  the commit check,
  package installation,
  toolchain installation,
  test installation,
  and build.
- A successful reproduction has those steps green and the last step,
  `Run asserting test`,
  red.
- The red step's log shows `erase_line_clears_pending_wrap` failing with:

  ```text
  assertion `left == right` failed
    left: "12345678901234567890123 "
   right: "12345678901234567890123X"
  ```

- The other tests in `odytty_el_probe.rs` pass.
  A green run means the bug no longer reproduces on the checked version.
