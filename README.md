# Sledge Protocol

**Talk is cheap. Sledge with stakes.**

Sledge is a Solana program for prediction pools and team competitions run by cricket and football friend groups. Somebody in the group chat asks "Will Kohli score 50 today?", friends back Yes or No, and the program holds the pot and pays the winners. There is no house, no market maker and nobody holding the cash.

- **Program (devnet):** [`6r2eQFQed2DD9PzfgQ3cf5SUkQC5JS4tsfgLw1xkaQR3`](https://explorer.solana.com/address/6r2eQFQed2DD9PzfgQ3cf5SUkQC5JS4tsfgLw1xkaQR3?cluster=devnet), deployed 2 Dec 2026 (upgradeable).
- **Test USDC mint (devnet):** [`CLtCRJ2tAqnGaVZ1hoFbVVrHKZ77nNkp4RvMypvnwm2F`](https://explorer.solana.com/address/CLtCRJ2tAqnGaVZ1hoFbVVrHKZ77nNkp4RvMypvnwm2F?cluster=devnet), 6 decimals. The relayer is the mint authority so the faucet can top up new wallets.
- **API, relayer, Blinks and keeper:** [SledgeUp/sledge-backend](https://github.com/SledgeUp/sledge-backend). **Web app:** [SledgeUp/sledge-frontend](https://github.com/SledgeUp/sledge-frontend).

## What it does

| | |
|---|---|
| **Pools** | Pari-mutuel Yes/No pools. Winners get their stake back plus a pro-rata share of the losing side: `gross = stake + floor((L − fee) × stake / W)`. The pot can never be insolvent. |
| **Fee rule** | The fee comes from the losing side only (Betfair-style commission), so a correct prediction can never return less than its stake. An optional creator share of the fee is supported. |
| **Live micro-pools** | The same pool type with minute-long windows ("10+ runs this over?"). A keeper creates them during a match and proposes outcomes from live data. |
| **Resolution** | The resolver proposes; any participant can object within the window; disputes go to the arbiter. If the resolver goes silent, anyone can void the pool after `resolve_by` and everyone is refunded. |
| **Refunds** | Void, one-sided, or minimum-not-met pools refund every stake in full, with no fee. |
| **Parlays and team competitions** | One contest account with 2–32 Yes/No legs. Tickets (entries) carry a pick for every leg as a 32-bit mask. A ticket can be shared by up to five people who each fund their own share; funding counts as consent to the picks, and a ticket locks only when every owner has paid before close. Each ticket's prize splits by the shares frozen at lock. Sponsors can prefund prizes; sponsor money is never charged a fee and comes back on any refund. |
| **Two payout modes** | **Parlay (`perfect_only`)**: only tickets correct on every non-void leg win and split the pot. If none is, every stake and the sponsor money are refunded with no fee. **Closest wins**: the best score wins, ties split equally. |
| **Legs off-chain, committed on-chain** | Leg text lives in the app. The contest stores `legs_hash`, a SHA-256 of the canonical leg list, so legs can't change after anyone stakes; the app recomputes it. A 32-leg `create_contest` is 609 bytes, well under the 1,232-byte transaction limit. |
| **Gasless** | Every instruction separates the `payer` (our relayer) from the user signer, so users never need SOL. Position rent goes back to whoever paid it when the position is claimed. |
| **Permissionless cranks** | `finalize`, `claim`, `score_entry`, `claim_member`, `collect_fees` and `sweep` can be called by anyone, and payouts always go to the owner's token account. The keeper pays winners automatically. |
| **Rounding** | Every payout rounds down. The remainder (always smaller than the number of recipients, in micro-units) is swept to a disclosed treasury account. |

## Why Solana

- **Live micro-pools** open and close within a single over. That needs sub-second confirmation and sub-cent fees.
- **Blinks** let friends stake straight from the link dropped in the group chat or on X.
- **Fee sponsorship** is native to Solana's transaction model, so a new user only needs a wallet and never touches SOL.
- **Rent reclaim** on claim makes $1 stakes economic.

## Instructions

```
Config            initialize_config · update_config
Pools             create_pool · stake · propose_outcome · object · arbitrate · finalize · claim · collect_fees · sweep
Competitions      create_contest · sponsor_contest · create_entry · fund_entry · propose_results · object_results
                  arbitrate_contest · finalize_contest · score_entry · claim_member · collect_contest_fees · sweep_contest
```

**State machine** (pools and contests): `Open → (close_at) → Proposed → [objection window] → Final`. An objection moves `Proposed` to `Disputed`, and the arbiter makes it `Final`. If nobody proposes by `resolve_by`, an `Open` pool becomes `Final(Void)`.

**Accounts:**
- `Config [config]`
- `Pool [pool, creator, nonce]`
- `Position [position, pool, owner, side]`: one per owner and side, aggregating that owner's entries.
- `Contest [contest, creator, nonce]`
- `Entry [entry, contest, leader]`
- Each vault is `[vault, pool|contest]`: a token account owned by its pool or contest PDA.

## Tests

```sh
anchor build
cargo test -p sledge        # 27 tests
```

| Suite | What it proves |
|---|---|
| `tests/fixtures.rs` | `src/math.rs` reproduces **every** pool (P01–P10), estimate (E01–E04) and winner-takes-all competition (C01–C08, C10) golden vector from our independent exact-arithmetic reference. It also runs a 3,000-case sweep showing rounding stays below the recipient count and no winner gets back less than stake. |
| `tests/pools.rs` | The full lifecycle in LiteSVM against the compiled program: the Pavilion example pays exactly 50 / 30 / 20 and the vault ends at zero. Also covers the fee split, rounding swept to the treasury, refunds, dispute to arbiter, silent-resolver void, aggregated positions, live micro-pools and the guards (late stake, wrong resolver, early finalize, late objection, double claim). |
| `tests/contests.rs` | Closest-wins mode. Weekend XI (teams split 120 / 80 inside the winning team), a sponsored free contest with a tie, cancellation refunding entries and the sponsor, a three-way tie with one micro-unit of rounding, unfunded entries excluded and refunded, and entry guards. |
| `tests/parlays.rs` | Parlay mode. Two perfect tickets split the pot after a 10% fee, with a shared ticket splitting 60 / 40. A void leg doesn't count, and the arbiter corrects a disputed result. Nobody perfect means a full refund with the sponsor returned, no fee, and fees blocked until every ticket is scored. Closest-wins pays the best ticket. A 32-leg contest fits in one transaction and settles. Sweep waits for refunds owed to tickets that never locked. Leg-count and hash guards. |

## Built during the hackathon, and prior work

Everything in this repository was written during the Solana Perps & Prediction Markets hackathon: the program, the tests and this README. Two inputs came from before it:
- **The economic rules:** the losing-side fee, refunds, floor rounding, winner-takes-all with equal tie splits, and team weights frozen at lock.
- **Their golden vectors**, which come from our own pre-hackathon design review, a Python `Fraction` reference. See [`programs/sledge/tests/fixtures/README.md`](programs/sledge/tests/fixtures/README.md).

Open-source components: Anchor 1.2.2, anchor-spl, LiteSVM.

Devnet only, with test USDC. Real-money play is out of scope until legal review.
