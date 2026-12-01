mod common;

use anchor_lang::prelude::Pubkey;
use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use sledge::state::*;

// Answers and results as bit masks: bit i = Yes on question i.
const YYN: u8 = 0b011;
const YNN: u8 = 0b001;
const NNN: u8 = 0b000;
const NNY: u8 = 0b100;

fn pks(ks: &[&Keypair]) -> Vec<Pubkey> {
    ks.iter().map(|k| k.pubkey()).collect()
}

#[test]
fn c01_weekend_xi_team_split() {
    let mut env = Env::new();
    let host = Keypair::new();
    let contest = env.create_contest(&host, env.contest_args(1, host.pubkey(), 100 * USDC, 2)).unwrap();
    let [maya, rohan, ali, ben, gita, hari, ivy]: [Keypair; 7] = users(7).try_into().unwrap();
    for u in [&maya, &rohan, &ali, &ben, &gita, &hari, &ivy] {
        env.fund(&u.pubkey(), 100 * USDC);
    }
    let blue = env.create_entry(&contest, &maya, "Blue XI", YYN, pks(&[&maya, &rohan]), vec![60 * USDC, 40 * USDC]).unwrap();
    let red = env.create_entry(&contest, &ali, "Red XI", YYN, pks(&[&ali, &ben]), vec![50 * USDC, 50 * USDC]).unwrap();
    let green = env.create_entry(&contest, &gita, "Green XI", YNN, pks(&[&gita]), vec![100 * USDC]).unwrap();
    let gold = env.create_entry(&contest, &hari, "Gold XI", NNN, pks(&[&hari, &ivy]), vec![70 * USDC, 30 * USDC]).unwrap();

    env.fund_entry(&contest, &blue, &maya).unwrap();
    assert!(!env.load::<Entry>(&blue).locked, "locks only when every member funds");
    assert!(env.fund_entry(&contest, &blue, &maya).is_err(), "no double funding");
    assert!(env.fund_entry(&contest, &blue, &ali).is_err(), "non-member cannot fund");
    env.fund_entry(&contest, &blue, &rohan).unwrap();
    assert!(env.load::<Entry>(&blue).locked);
    for (e, ms) in [(&red, vec![&ali, &ben]), (&green, vec![&gita]), (&gold, vec![&hari, &ivy])] {
        for m in ms {
            env.fund_entry(&contest, e, m).unwrap();
        }
    }
    let c: Contest = env.load(&contest);
    assert_eq!((c.locked_entries, c.entry_pot), (4, 400 * USDC));

    env.warp(3601);
    assert!(env.create_entry(&contest, &Keypair::new(), "Late", YYN, vec![], vec![]).is_err(), "entries closed");
    env.propose_results(&contest, &host, YYN, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    assert!(env.claim_member(&contest, &blue, &maya.pubkey()).is_err(), "claims wait for scoring");
    for e in [&blue, &red, &green, &gold] {
        env.score(&contest, e).unwrap();
    }
    assert!(env.score(&contest, &blue).is_err(), "score once");
    let c: Contest = env.load(&contest);
    assert_eq!((c.max_score, c.winners), (3, 2));

    for (e, m) in [(&blue, &maya), (&blue, &rohan), (&red, &ali), (&red, &ben), (&green, &gita), (&gold, &hari), (&gold, &ivy)] {
        env.claim_member(&contest, e, &m.pubkey()).unwrap();
    }
    assert!(env.claim_member(&contest, &blue, &maya.pubkey()).is_err(), "double claim");
    // Blue and Red split 400; Blue's 200 splits 60/40 -> 120/80.
    assert_eq!(env.balance(&env.ata(&maya.pubkey())), 40 * USDC + 120 * USDC);
    assert_eq!(env.balance(&env.ata(&rohan.pubkey())), 60 * USDC + 80 * USDC);
    assert_eq!(env.balance(&env.ata(&ali.pubkey())), 50 * USDC + 100 * USDC);
    assert_eq!(env.balance(&env.ata(&ben.pubkey())), 50 * USDC + 100 * USDC);
    assert_eq!(env.balance(&env.ata(&gita.pubkey())), 0);
    assert_eq!(env.balance(&Env::vault_pda(&contest)), 0);
    env.sweep_contest(&contest).unwrap();
}

#[test]
fn c02_sponsored_free_contest_tie() {
    let mut env = Env::new();
    let host = Keypair::new();
    env.fund(&host.pubkey(), 100 * USDC);
    let contest = env.create_contest(&host, env.contest_args(2, host.pubkey(), 0, 1)).unwrap();
    env.sponsor(&contest, &host, 100 * USDC).unwrap();
    let [asha, bilal, chen, dev]: [Keypair; 4] = users(4).try_into().unwrap();
    let mut entries = vec![];
    for (u, a) in [(&asha, YYN), (&bilal, YYN), (&chen, YNN), (&dev, NNY)] {
        let e = env.create_entry(&contest, u, "solo", a, pks(&[u]), vec![0]).unwrap();
        env.fund_entry(&contest, &e, u).unwrap(); // free: funding is just consent
        entries.push((e, u));
    }
    env.warp(3601);
    env.propose_results(&contest, &host, YYN, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    for (e, _) in &entries {
        env.score(&contest, e).unwrap();
    }
    for (e, u) in &entries {
        env.claim_member(&contest, e, &u.pubkey()).unwrap();
    }
    assert_eq!(env.balance(&env.ata(&asha.pubkey())), 50 * USDC);
    assert_eq!(env.balance(&env.ata(&bilal.pubkey())), 50 * USDC);
    assert_eq!(env.balance(&env.ata(&chen.pubkey())), 0);
    env.sweep_contest(&contest).unwrap();
}

#[test]
fn c04_cancelled_contest_refunds_entries_and_sponsor() {
    let mut env = Env::new();
    let host = Keypair::new();
    env.fund(&host.pubkey(), 50 * USDC);
    let contest = env.create_contest(&host, env.contest_args(4, host.pubkey(), 100 * USDC, 3)).unwrap();
    env.sponsor(&contest, &host, 50 * USDC).unwrap();
    let [asha, bilal]: [Keypair; 2] = users(2).try_into().unwrap();
    let mut entries = vec![];
    for u in [&asha, &bilal] {
        env.fund(&u.pubkey(), 100 * USDC);
        let e = env.create_entry(&contest, u, "solo", YYN, pks(&[u]), vec![100 * USDC]).unwrap();
        env.fund_entry(&contest, &e, u).unwrap();
        entries.push((e, u));
    }
    env.warp(3601);
    env.propose_results(&contest, &host, YYN, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    assert!(env.load::<Contest>(&contest).cancelled, "minimum entries not met");
    assert!(env.score(&contest, &entries[0].0).is_err(), "no scoring when cancelled");
    for (e, u) in &entries {
        env.claim_member(&contest, e, &u.pubkey()).unwrap();
        assert_eq!(env.balance(&env.ata(&u.pubkey())), 100 * USDC);
    }
    assert!(env.sweep_contest(&contest).is_err(), "sponsor refund first");
    env.collect_contest_fees(&contest).unwrap();
    assert_eq!(env.balance(&env.ata(&host.pubkey())), 50 * USDC);
    env.sweep_contest(&contest).unwrap();
    assert_eq!(env.balance(&Env::vault_pda(&contest)), 0);
}

#[test]
fn c06_three_way_tie_rounding_to_treasury() {
    let mut env = Env::new();
    let host = Keypair::new();
    env.fund(&host.pubkey(), 100 * USDC);
    let contest = env.create_contest(&host, env.contest_args(6, host.pubkey(), 0, 1)).unwrap();
    env.sponsor(&contest, &host, 100 * USDC).unwrap();
    let us = users(3);
    let mut entries = vec![];
    for u in &us {
        let e = env.create_entry(&contest, u, "solo", YYN, pks(&[u]), vec![0]).unwrap();
        env.fund_entry(&contest, &e, u).unwrap();
        entries.push(e);
    }
    env.warp(3601);
    env.propose_results(&contest, &host, YYN, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    for e in &entries {
        env.score(&contest, e).unwrap();
    }
    for (e, u) in entries.iter().zip(us.iter()) {
        env.claim_member(&contest, e, &u.pubkey()).unwrap();
        assert_eq!(env.balance(&env.ata(&u.pubkey())), 33_333_333);
    }
    env.sweep_contest(&contest).unwrap();
    assert_eq!(env.balance(&env.ata(&env.treasury.pubkey())), 1, "one micro-unit of rounding");
}

#[test]
fn unfunded_entry_is_excluded_and_refunded() {
    let mut env = Env::new();
    let host = Keypair::new();
    let contest = env.create_contest(&host, env.contest_args(10, host.pubkey(), 10 * USDC, 1)).unwrap();
    let [a, b, c]: [Keypair; 3] = users(3).try_into().unwrap();
    for u in [&a, &b, &c] {
        env.fund(&u.pubkey(), 10 * USDC);
    }
    let solo = env.create_entry(&contest, &a, "A", YYN, pks(&[&a]), vec![10 * USDC]).unwrap();
    env.fund_entry(&contest, &solo, &a).unwrap();
    // Team of two where only one member funds before close.
    let team = env.create_entry(&contest, &b, "BC", NNN, pks(&[&b, &c]), vec![5 * USDC, 5 * USDC]).unwrap();
    env.fund_entry(&contest, &team, &b).unwrap();
    env.warp(3601);
    assert!(env.fund_entry(&contest, &team, &c).is_err(), "funding closed");
    env.propose_results(&contest, &host, YYN, 0).unwrap();
    env.warp(601);
    env.finalize_contest(&contest).unwrap();
    assert!(env.score(&contest, &team).is_err(), "unlocked entries are not scored");
    env.score(&contest, &solo).unwrap();
    env.claim_member(&contest, &team, &b.pubkey()).unwrap();
    env.claim_member(&contest, &team, &c.pubkey()).unwrap();
    env.claim_member(&contest, &solo, &a.pubkey()).unwrap();
    assert_eq!(env.balance(&env.ata(&b.pubkey())), 10 * USDC, "funded share refunded");
    assert_eq!(env.balance(&env.ata(&c.pubkey())), 10 * USDC, "never paid, nothing moves");
    assert_eq!(env.balance(&env.ata(&a.pubkey())), 10 * USDC, "sole locked entry takes the pot");
    env.sweep_contest(&contest).unwrap();
}

#[test]
fn entry_guards() {
    let mut env = Env::new();
    let host = Keypair::new();
    let contest = env.create_contest(&host, env.contest_args(11, host.pubkey(), 10 * USDC, 1)).unwrap();
    let [a, b]: [Keypair; 2] = users(2).try_into().unwrap();
    assert!(env.create_entry(&contest, &a, "x", YYN, pks(&[&a, &b]), vec![5 * USDC, 4 * USDC]).is_err(), "shares must sum to fee");
    assert!(env.create_entry(&contest, &a, "x", 0b1000, pks(&[&a]), vec![10 * USDC]).is_err(), "answer bits beyond 3 questions");
    assert!(env.create_entry(&contest, &a, "x", YYN, pks(&[&b]), vec![10 * USDC]).is_err(), "leader must be a member");
    assert!(env.create_entry(&contest, &a, "x", YYN, pks(&[&a, &a]), vec![5 * USDC, 5 * USDC]).is_err(), "distinct members");
    let mut bad = env.contest_args(12, host.pubkey(), 0, 1);
    bad.questions = vec!["only one".into()];
    assert!(env.create_contest(&host, bad).is_err(), "at least 2 questions");
    env.warp(3601);
    assert!(env.propose_results(&contest, &host, 0b011, 0b011).is_err(), "a question can't be Yes and void");
    assert!(env.propose_results(&contest, &a, YYN, 0).is_err(), "only the resolver");
}
