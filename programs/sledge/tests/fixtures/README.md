# C0 economic fixtures

`c0-fixtures.json` (schema `a-c0-economics-0.1`) was produced **before the hackathon** by an independent,
exact-arithmetic Python reference (`c0_reference.py`, Python `Fraction`) as part of our economic design
review. It is copied here unchanged (sha256 `fd61b6ba…03877`) and used as golden test vectors.

`tests/fixtures.rs` checks that the on-chain maths in `src/math.rs` reproduces every pool (P01–P10),
estimate (E01–E04) and winner-takes-all competition fixture (C01–C08, C10) exactly. C09 (prize bands) is
a documented alternative that the program deliberately does not implement. The joint-ticket and ledger
sections of the file belong to other products and are not used here.
