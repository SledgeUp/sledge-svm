//! Golden-vector parity: the on-chain maths must reproduce the independent C0
//! reference exactly (see tests/fixtures/README.md).

use serde_json::Value;
use sledge::math::*;

fn fixtures() -> Value {
    serde_json::from_str(include_str!("fixtures/c0-fixtures.json")).unwrap()
}

fn amt(v: &Value) -> u64 {
    v.as_str().expect("amount string").parse().unwrap()
}

fn reason_name(r: RefundReason) -> &'static str {
    match r {
        RefundReason::Void => "void",
        RefundReason::OneSided => "one_sided",
        RefundReason::MinimumNotMet => "minimum_not_met",
    }
}

struct Pos {
    owner: String,
    side: String,
    stake: u64,
}

#[test]
fn pools_match_c0_reference() {
    let d = fixtures();
    let cases = d["pools"].as_array().unwrap();
    assert_eq!(cases.len(), 10);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let t = &case["terms"];
        let fee_bps = t["feeBps"].as_u64().unwrap() as u16;
        let creator_bps = t["creatorShareBps"].as_u64().unwrap() as u16;
        let min_people = t["minParticipantsPerSide"].as_u64().unwrap() as u16;

        // Aggregate confirmed entries per (owner, side), as the program does with
        // one Position account per (pool, owner, side).
        let mut positions: Vec<Pos> = vec![];
        for e in case["entries"].as_array().unwrap() {
            if e["status"] != "confirmed" {
                continue;
            }
            let owner = e["ownerId"].as_str().unwrap().to_string();
            let side = e["side"].as_str().unwrap().to_string();
            let stake = amt(&e["stake"]);
            match positions.iter_mut().find(|p| p.owner == owner && p.side == side) {
                Some(p) => p.stake += stake,
                None => positions.push(Pos { owner, side, stake }),
            }
        }
        let total = |s: &str| positions.iter().filter(|p| p.side == s).map(|p| p.stake).sum::<u64>();
        let people = |s: &str| positions.iter().filter(|p| p.side == s).count() as u32;
        let (yes, no) = (total("yes"), total("no"));
        let outcome = case["outcome"].as_str().unwrap();
        let exp = &case["expected"];
        assert_eq!(amt(&exp["totals"]["yes"]), yes, "{id} yes total");
        assert_eq!(amt(&exp["totals"]["no"]), no, "{id} no total");

        let reason = pool_refund_reason(outcome == "void", people("yes"), people("no"), min_people);
        let mut grosses: Vec<u64> = vec![];
        match reason {
            Some(r) => {
                assert_eq!(exp["status"], "refunded", "{id}");
                assert_eq!(exp["reason"], reason_name(r), "{id}");
                grosses = positions.iter().map(|p| p.stake).collect();
                assert_eq!(amt(&exp["fee"]), 0, "{id}");
            }
            None => {
                assert_eq!(exp["status"], "settled", "{id}");
                let (win, lose) = if outcome == "yes" { (yes, no) } else { (no, yes) };
                let (fee, creator, platform) = pool_fees(lose, fee_bps, creator_bps);
                assert_eq!(amt(&exp["fee"]), fee, "{id} fee");
                assert_eq!(amt(&exp["creatorFee"]), creator, "{id} creator fee");
                assert_eq!(amt(&exp["platformFee"]), platform, "{id} platform fee");
                for p in &positions {
                    let g = if p.side == outcome { winner_gross(p.stake, win, lose, fee) } else { 0 };
                    assert!(p.side != outcome || g >= p.stake, "{id}: a winner got back less than stake");
                    grosses.push(g);
                }
                let paid: u64 = grosses.iter().sum();
                let rounding = yes + no - fee - paid;
                assert_eq!(amt(&exp["rounding"]), rounding, "{id} rounding");
            }
        }
        let exp_pos = exp["positions"].as_array().unwrap();
        assert_eq!(exp_pos.len(), positions.len(), "{id} position count");
        for (p, (e, g)) in positions.iter().zip(exp_pos.iter().zip(grosses.iter())) {
            assert_eq!(e["ownerId"].as_str().unwrap(), p.owner, "{id}");
            assert_eq!(e["side"].as_str().unwrap(), p.side, "{id}");
            assert_eq!(amt(&e["stake"]), p.stake, "{id} {} stake", p.owner);
            assert_eq!(amt(&e["gross"]), *g, "{id} {} gross", p.owner);
        }
    }
}

#[test]
fn estimates_match_c0_reference() {
    let d = fixtures();
    let cases = d["poolEstimates"].as_array().unwrap();
    assert_eq!(cases.len(), 4);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let fee_bps = case["terms"]["feeBps"].as_u64().unwrap() as u16;
        let side = case["side"].as_str().unwrap();
        let exp = &case["expected"];
        let totals = &exp["asOfTotals"];
        let (mine, other) = if side == "yes" {
            (amt(&totals["yes"]), amt(&totals["no"]))
        } else {
            (amt(&totals["no"]), amt(&totals["yes"]))
        };
        let stake = amt(&exp["stake"]);
        let (gross, fee) = estimate_gross(stake, mine, other, fee_bps);
        assert_eq!(amt(&exp["estimatedGross"]), gross, "{id} gross");
        assert_eq!(amt(&exp["estimatedFee"]), fee, "{id} fee");
        if other == 0 {
            assert_eq!(exp["kind"], "refund_if_unchanged", "{id}");
            assert_eq!(gross, stake, "{id}");
        }
    }
}

fn mask(list: &[Value], want: &str) -> u32 {
    list.iter().enumerate().fold(0u32, |m, (i, v)| if v == want { m | (1 << i) } else { m })
}

#[test]
fn contests_match_c0_reference() {
    let d = fixtures();
    let mut checked = 0;
    for case in d["contests"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let t = &case["terms"];
        if t["prizeBandsBps"].as_array().unwrap().len() != 1 {
            assert!(id.starts_with("C09"), "only C09 uses bands");
            continue; // documented alternative; not implemented on-chain
        }
        let results = case["results"].as_array().unwrap();
        let n = results.len() as u8;
        let (yes, void) = (mask(results, "yes"), mask(results, "void"));
        let sponsor = amt(&case["sponsor"]);
        let entries = case["entries"].as_array().unwrap();
        let entry_pot: u64 = entries
            .iter()
            .flat_map(|e| e["roster"].as_array().unwrap())
            .map(|m| amt(&m["contribution"]))
            .sum();
        let exp = &case["expected"];
        assert_eq!(amt(&exp["entryPot"]), entry_pot, "{id} entry pot");

        let cancel = contest_cancel_reason(entries.len() as u32, t["minEntries"].as_u64().unwrap() as u16, void, n);
        let mut grosses: Vec<u64> = vec![];
        let (fee, paid_rounding);
        if cancel.is_some() {
            assert_eq!(exp["status"], "cancelled", "{id}");
            assert_eq!(amt(&exp["sponsorReturned"]), sponsor, "{id}");
            for e in entries {
                for m in e["roster"].as_array().unwrap() {
                    grosses.push(amt(&m["contribution"]));
                }
            }
            fee = 0;
            paid_rounding = 0;
        } else {
            assert_eq!(exp["status"], "settled", "{id}");
            let (f, creator, prize_pot) = contest_pot(
                entry_pot,
                sponsor,
                t["feeBps"].as_u64().unwrap() as u16,
                t["creatorShareBps"].as_u64().unwrap() as u16,
            );
            assert_eq!(amt(&exp["fee"]), f, "{id} fee");
            assert_eq!(amt(&exp["creatorFee"]), creator, "{id} creator fee");
            assert_eq!(amt(&exp["prizePot"]), prize_pot, "{id} prize pot");
            let scores: Vec<u8> = entries
                .iter()
                .map(|e| contest_score(mask(e["answers"].as_array().unwrap(), "yes"), yes, void, n))
                .collect();
            let max = *scores.iter().max().unwrap();
            let winners = scores.iter().filter(|s| **s == max).count() as u32;
            let prize = prize_per_winner(prize_pot, winners);
            for (e, score) in entries.iter().zip(scores.iter()) {
                let roster = e["roster"].as_array().unwrap();
                // On-chain weights: contributions, or equal when the entry is free.
                let shares: Vec<u64> = roster.iter().map(|m| amt(&m["contribution"])).collect();
                let total: u64 = shares.iter().sum();
                let weights: Vec<u64> = if total == 0 { vec![1; shares.len()] } else { shares };
                let wt: u64 = weights.iter().sum();
                for w in &weights {
                    grosses.push(if *score == max { share_floor(prize, *w, wt) } else { 0 });
                }
            }
            fee = f;
            paid_rounding = entry_pot + sponsor - fee - grosses.iter().sum::<u64>();
            assert_eq!(amt(&exp["rounding"]), paid_rounding, "{id} rounding");
        }
        let owners = exp["owners"].as_array().unwrap();
        assert_eq!(owners.len(), grosses.len(), "{id} owner count");
        for (o, g) in owners.iter().zip(grosses.iter()) {
            assert_eq!(amt(&o["gross"]), *g, "{id} {} gross", o["userId"]);
        }
        let _ = (fee, paid_rounding);
        checked += 1;
    }
    assert_eq!(checked, 9, "C01-C08 and C10");
}

#[test]
fn rounding_never_exceeds_recipient_count() {
    // Deterministic sweep over awkward splits: remainder < number of recipients.
    let mut seed: u64 = 20_261_201;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..3000 {
        let n = (next() % 7 + 1) as usize;
        let stakes: Vec<u64> = (0..n).map(|_| next() % 100_000_000 + 1).collect();
        let lose = next() % 1_000_000_000;
        let fee_bps = (next() % 1001) as u16;
        let win: u64 = stakes.iter().sum();
        let (fee, _, _) = pool_fees(lose, fee_bps, 5000);
        let paid: u64 = stakes.iter().map(|s| winner_gross(*s, win, lose, fee)).sum();
        let rounding = win + lose - fee - paid;
        assert!(rounding < n as u64, "rounding {rounding} with {n} winners");
        for s in &stakes {
            assert!(winner_gross(*s, win, lose, fee) >= *s);
        }
    }
}
