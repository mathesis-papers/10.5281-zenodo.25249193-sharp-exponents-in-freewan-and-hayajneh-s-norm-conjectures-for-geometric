# Sharp exponents in Freewan and Hayajneh's norm conjectures for geometric means

Haobo Ma and Wenlin Zhang, 15 December 2026. Licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Build

Run `tectonic note.tex` with Tectonic 0.17.0, or run `pdflatex note.tex` twice. The bibliography is in the manuscript. For a reproducible Tectonic build, use `SOURCE_DATE_EPOCH=1797292800 tectonic --untrusted note.tex`.

## Mathematical scope

Theorem 1 classifies the boundary sr = 1 for all weights. Theorem 2 gives the trace bound on sr ≥ 1. Lemma 3 computes the second variation, and Corollary 4 extends the counterexamples to an interval above the boundary. Section 4 gives a rational example for s = 2.

The [Lean source](https://github.com/the-omega-institute/trureturing/blob/2d36357927d1d19934b649ad58ed6e28bddf58e2/D5/S3/Quantum/Matrix/FreewanHayajnehConjectureRefutation.lean) defines `conjecture` and proves `result` in the namespace `D5.S3.Quantum.Matrix.FreewanHayajnehConjectureRefutation`. It refutes the universal comparison at s = 2 by taking m = n = 2, p = 2, t = r = 1/2 and the operator norm. The boundary and trace theorems, the extension to all positive p and the continuity argument have written proofs in the note.

## Exact arithmetic

The optional check for Section 4 needs a Rust compiler with the 2021 edition and uses no external crates.

```sh
rustc --edition 2021 -C overflow-checks=yes check.rs -o check
./check
```

For the single displayed pair the program clears denominators, checks the determinants and the matrix W, then compares squares of positive numbers using integers. These inequalities give the lower bound on the first diagonal entry. The matrix identities that reduce the norm comparison to this entry are proved in the note.
