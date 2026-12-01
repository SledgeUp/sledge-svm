//! Parlays: contests with `perfect_only`. Only tickets correct on every
//! non-void leg win; if none is, every stake and the sponsor money come back
//! with no fee. Picks and results are u32 masks (up to 32 legs), and the leg
//! text lives off-chain behind `legs_hash`.

mod common;

use anchor_lang::prelude::Pubkey;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use sledge::state::*;

const YYN: u32 = 0b011;
const YYY: u32 = 0b111;
const YNN: u32 = 0b001;
const NYN: u32 = 0b010;
const NNN: u32 = 0b000;

fn pks(ks: &[&Keypair]) -> Vec<Pubkey> {
    ks.iter().map(|k| k.pubkey()).collect()
}

fn bal(env: &Env, k: &Keypair) -> u64 {
    env.balance(&env.ata(&k.pubkey()))
}

#[test]
fn perfect_tickets_split_the_pot_by_share() {
    let mut env = Env::new();
    let host = Keypair::new();
    let mut args = env.contest_args(1, host.pubkey(), 10 * USDC, 1);
    args.perfect_only = true;
    args.fee_bps = 1_000;
    let contest = env.create_contest(&host, args).unwrap();
    let [maya, rohan, ali, gita]: [Keypair; 4] = users(4).try_into().unwrap();
    for u in [&maya, &rohan, &ali, &gita] {
        env.fund(&u.pubkey(), 10 * USDC);
    }
    let shared = env.create_entry(&contest, &maya, "Maya+Rohan", YYN, pks(&[&maya, &rohan]), vec![6 * USDC, 4 * USDC]).unwrap();
    let solo = env.create_entry(&contest, &ali, "Ali", YYN, pks(&[&ali]), vec![10 * USDC]).unwrap();
    let miss = env.create_entry(&contest, &gita, "Gita", YNN, pks(&[&gita]), vec![10 * USDC]).unwrap();
    for (e, m) in [(&shared, &maya), (&shared, &rohan), (&solo, &ali), (&miss, &gita)] {
        env.fund_entry(&contest, e, m).unwrap();
    }
    env.warp(3601);
    env.propose_results(&contest, &host, YYN, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    assert!(env.collect_contest_fees(&contest).is_err(), "fees wait until every ticket is scored");
    for e in [&shared, &solo, &miss] {
        env.score(&contest, e).unwrap();
    }
    let c: Contest = env.load(&contest);
    assert_eq!((c.max_score, c.winners, c.no_winner, c.cancelled), (3, 2, false, false));

    for (e, m) in [(&shared, &maya), (&shared, &rohan), (&solo, &ali), (&miss, &gita)] {
        env.claim_member(&contest, e, &m.pubkey()).unwrap();
    }
    // Pot 30, fee 10% = 3, prize 27 split by two perfect tickets = 13.5 each.
    // The shared ticket splits its 13.5 by 6/4 -> 8.1 / 5.4.
    assert_eq!(bal(&env, &maya), 4 * USDC + 8_100_000);
    assert_eq!(bal(&env, &rohan), 6 * USDC + 5_400_000);
    assert_eq!(bal(&env, &ali), 13_500_000);
    assert_eq!(bal(&env, &gita), 0);
    env.collect_contest_fees(&contest).unwrap();
    assert_eq!(env.balance(&env.ata(&env.treasury.pubkey())), 3 * USDC);
    env.sweep_contest(&contest).unwrap();
    assert_eq!(env.balance(&Env::vault_pda(&contest)), 0);
}

#[test]
fn void_leg_does_not_count_and_arbiter_can_correct_results() {
    let mut env = Env::new();
    let host = Keypair::new();
    let mut args = env.contest_args(2, host.pubkey(), 5 * USDC, 1);
    args.perfect_only = true;
    let contest = env.create_contest(&host, args).unwrap();
    let [a, b, c]: [Keypair; 3] = users(3).try_into().unwrap();
    let mut tickets = vec![];
    for (u, picks) in [(&a, YYN), (&b, YYY), (&c, NYN)] {
        env.fund(&u.pubkey(), 5 * USDC);
        let e = env.create_entry(&contest, u, "solo", picks, pks(&[u]), vec![5 * USDC]).unwrap();
        env.fund_entry(&contest, &e, u).unwrap();
        tickets.push((e, u));
    }
    env.warp(3601);
    env.propose_results(&contest, &host, YYN, 0).unwrap();
    env.object_results(&contest, &tickets[1].0, &b).unwrap();
    assert_eq!(env.load::<Contest>(&contest).status, Status::Disputed);
    // Leg 3 was abandoned: the arbiter voids it. Legs 1 and 2 were Yes.
    env.arbitrate_contest(&contest, 0b011, 0b100).unwrap();
    for (e, _) in &tickets {
        env.score(&contest, e).unwrap();
    }
    let s: Contest = env.load(&contest);
    assert_eq!((s.max_score, s.winners, s.no_winner), (2, 2, false), "perfect = right on both counted legs");
    for (e, u) in &tickets {
        env.claim_member(&contest, e, &u.pubkey()).unwrap();
    }
    assert_eq!(bal(&env, &a), 7_500_000);
    assert_eq!(bal(&env, &b), 7_500_000);
    assert_eq!(bal(&env, &c), 0);
    env.sweep_contest(&contest).unwrap();
}

#[test]
fn nobody_perfect_refunds_everyone_with_sponsor_and_no_fee() {
    let mut env = Env::new();
    let host = Keypair::new();
    env.fund(&host.pubkey(), 20 * USDC);
    let mut args = env.contest_args(3, host.pubkey(), 10 * USDC, 1);
    args.perfect_only = true;
    args.fee_bps = 1_000;
    let contest = env.create_contest(&host, args).unwrap();
    env.sponsor(&contest, &host, 20 * USDC).unwrap();
    let [a, b, c]: [Keypair; 3] = users(3).try_into().unwrap();
    for u in [&a, &b, &c] {
        env.fund(&u.pubkey(), 10 * USDC);
    }
    let close = env.create_entry(&contest, &a, "AB", YYN, pks(&[&a, &b]), vec![6 * USDC, 4 * USDC]).unwrap();
    let far = env.create_entry(&contest, &c, "C", NNN, pks(&[&c]), vec![10 * USDC]).unwrap();
    for (e, m) in [(&close, &a), (&close, &b), (&far, &c)] {
        env.fund_entry(&contest, e, m).unwrap();
    }
    env.warp(3601);
    env.propose_results(&contest, &host, YYY, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    assert!(env.collect_contest_fees(&contest).is_err(), "no fee before the winner is known");
    env.score(&contest, &close).unwrap();
    assert!(env.collect_contest_fees(&contest).is_err(), "still one ticket to score");
    env.score(&contest, &far).unwrap();
    let s: Contest = env.load(&contest);
    assert!(s.no_winner && s.cancelled, "best ticket got 2 of 3");
    assert_eq!(s.fee, 0);
    for (e, m) in [(&close, &a), (&close, &b), (&far, &c)] {
        env.claim_member(&contest, e, &m.pubkey()).unwrap();
    }
    for u in [&a, &b, &c] {
        assert_eq!(bal(&env, u), 10 * USDC, "full refund");
    }
    assert!(env.sweep_contest(&contest).is_err(), "sponsor first");
    env.collect_contest_fees(&contest).unwrap();
    assert_eq!(bal(&env, &host), 20 * USDC, "sponsor money returned");
    assert!(env.collect_contest_fees(&contest).is_err(), "once");
    env.sweep_contest(&contest).unwrap();
    assert_eq!(env.balance(&Env::vault_pda(&contest)), 0);
    assert_eq!(env.balance(&env.ata(&env.treasury.pubkey())), 0, "no fee taken");
}

#[test]
fn closest_ticket_wins_when_not_perfect_only() {
    let mut env = Env::new();
    let host = Keypair::new();
    let contest = env.create_contest(&host, env.contest_args(4, host.pubkey(), 10 * USDC, 1)).unwrap();
    let [a, b, c]: [Keypair; 3] = users(3).try_into().unwrap();
    for u in [&a, &b, &c] {
        env.fund(&u.pubkey(), 10 * USDC);
    }
    let close = env.create_entry(&contest, &a, "AB", YYN, pks(&[&a, &b]), vec![6 * USDC, 4 * USDC]).unwrap();
    let far = env.create_entry(&contest, &c, "C", NNN, pks(&[&c]), vec![10 * USDC]).unwrap();
    for (e, m) in [(&close, &a), (&close, &b), (&far, &c)] {
        env.fund_entry(&contest, e, m).unwrap();
    }
    env.warp(3601);
    env.propose_results(&contest, &host, YYY, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    env.score(&contest, &close).unwrap();
    env.score(&contest, &far).unwrap();
    assert!(!env.load::<Contest>(&contest).no_winner);
    for (e, m) in [(&close, &a), (&close, &b), (&far, &c)] {
        env.claim_member(&contest, e, &m.pubkey()).unwrap();
    }
    // 2 of 3 is the best score: that ticket takes the 20 pot, split 60/40.
    assert_eq!(bal(&env, &a), 4 * USDC + 12 * USDC);
    assert_eq!(bal(&env, &b), 6 * USDC + 8 * USDC);
    assert_eq!(bal(&env, &c), 0);
    env.sweep_contest(&contest).unwrap();
}

#[test]
fn thirty_two_legs_fit_in_one_transaction() {
    let mut env = Env::new();
    let host = Keypair::new();
    let mut args = env.contest_args(5, host.pubkey(), USDC, 1);
    args.n_questions = 32;
    args.perfect_only = true;
    let size = env.create_contest_tx_size(&host, args.clone());
    assert!(size <= 1232, "create_contest is {size} bytes");
    println!("create_contest with 32 legs: {size} bytes");
    let contest = env.create_contest(&host, args).unwrap();
    let [a, b]: [Keypair; 2] = users(2).try_into().unwrap();
    let mut tickets = vec![];
    for (u, picks) in [(&a, u32::MAX), (&b, u32::MAX >> 1)] {
        env.fund(&u.pubkey(), USDC);
        let e = env.create_entry(&contest, u, "32 legs", picks, pks(&[u]), vec![USDC]).unwrap();
        env.fund_entry(&contest, &e, u).unwrap();
        tickets.push((e, u));
    }
    env.warp(3601);
    env.propose_results(&contest, &host, u32::MAX, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    for (e, _) in &tickets {
        env.score(&contest, e).unwrap();
    }
    let s: Contest = env.load(&contest);
    assert_eq!((s.max_score, s.winners, s.no_winner), (32, 1, false));
    for (e, u) in &tickets {
        env.claim_member(&contest, e, &u.pubkey()).unwrap();
    }
    assert_eq!(bal(&env, &a), 2 * USDC);
    assert_eq!(bal(&env, &b), 0);
}

#[test]
fn sweep_waits_for_refunds_owed_to_unlocked_tickets() {
    let mut env = Env::new();
    let host = Keypair::new();
    let contest = env.create_contest(&host, env.contest_args(6, host.pubkey(), 10 * USDC, 1)).unwrap();
    let [a, b, c]: [Keypair; 3] = users(3).try_into().unwrap();
    for u in [&a, &b, &c] {
        env.fund(&u.pubkey(), 10 * USDC);
    }
    let solo = env.create_entry(&contest, &a, "A", YYN, pks(&[&a]), vec![10 * USDC]).unwrap();
    env.fund_entry(&contest, &solo, &a).unwrap();
    let team = env.create_entry(&contest, &b, "BC", NNN, pks(&[&b, &c]), vec![5 * USDC, 5 * USDC]).unwrap();
    env.fund_entry(&contest, &team, &b).unwrap(); // c never funds: the ticket never locks
    env.warp(3601);
    env.propose_results(&contest, &host, YYN, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    env.score(&contest, &solo).unwrap();
    env.claim_member(&contest, &solo, &a.pubkey()).unwrap();
    assert!(env.sweep_contest(&contest).is_err(), "b's refund is still in the vault");
    env.claim_member(&contest, &team, &b.pubkey()).unwrap();
    assert_eq!(bal(&env, &b), 10 * USDC);
    env.sweep_contest(&contest).unwrap();
    assert_eq!(env.balance(&Env::vault_pda(&contest)), 0);
}

#[test]
fn leg_count_and_hash_guards() {
    let mut env = Env::new();
    let host = Keypair::new();
    let mut too_many = env.contest_args(7, host.pubkey(), 0, 1);
    too_many.n_questions = 33;
    assert!(env.create_contest(&host, too_many).is_err(), "at most 32 legs");
    let mut no_hash = env.contest_args(8, host.pubkey(), 0, 1);
    no_hash.legs_hash = [0; 32];
    assert!(env.create_contest(&host, no_hash).is_err(), "legs must be committed");
    let mut ten = env.contest_args(9, host.pubkey(), 0, 1);
    ten.n_questions = 10;
    let contest = env.create_contest(&host, ten).unwrap();
    let a = Keypair::new();
    assert!(env.create_entry(&contest, &a, "x", 1 << 10, pks(&[&a]), vec![0]).is_err(), "pick beyond leg 10");
    env.create_entry(&contest, &a, "x", 0b11_1111_1111, pks(&[&a]), vec![0]).unwrap();
}
