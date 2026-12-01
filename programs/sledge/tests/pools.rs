mod common;

use common::*;
use solana_keypair::Keypair;
use solana_signer::Signer;
use sledge::state::*;

const YES: u8 = 0;
const NO: u8 = 1;

struct Pavilion {
    env: Env,
    host: Keypair,
    pool: anchor_lang::prelude::Pubkey,
    arjun: Keypair,
    priya: Keypair,
    rohan: Keypair,
    sam: Keypair,
    maya: Keypair,
}

/// B's Pavilion example (C0 fixture P01): Yes 30 + 18 + 12, No 25 + 15.
fn pavilion(fee_bps: u16, creator_share_bps: u16) -> Pavilion {
    let mut env = Env::new();
    let host = Keypair::new();
    let mut args = env.pool_args(1, host.pubkey(), 3600);
    args.fee_bps = fee_bps;
    args.creator_share_bps = creator_share_bps;
    let pool = env.create_pool(&host, args).unwrap();
    let [arjun, priya, rohan, sam, maya]: [Keypair; 5] = users(5).try_into().unwrap();
    for u in [&arjun, &priya, &rohan, &sam, &maya] {
        env.fund(&u.pubkey(), 100 * USDC);
    }
    env.stake(&pool, &arjun, YES, 30 * USDC).unwrap();
    env.stake(&pool, &priya, NO, 25 * USDC).unwrap();
    env.stake(&pool, &rohan, YES, 18 * USDC).unwrap();
    env.stake(&pool, &sam, NO, 15 * USDC).unwrap();
    env.stake(&pool, &maya, YES, 12 * USDC).unwrap();
    Pavilion { env, host, pool, arjun, priya, rohan, sam, maya }
}

#[test]
fn p01_pavilion_end_to_end() {
    let Pavilion { mut env, host, pool, arjun, priya, rohan, sam, maya } = pavilion(0, 0);
    let p: Pool = env.load(&pool);
    assert_eq!((p.yes_total, p.no_total, p.yes_people, p.no_people), (60 * USDC, 40 * USDC, 3, 2));
    assert_eq!(env.balance(&Env::vault_pda(&pool)), 100 * USDC);

    // Not before close, and only the resolver.
    assert!(env.propose(&pool, &host, Outcome::Yes).is_err(), "propose before close");
    env.warp(3601);
    assert!(env.stake(&pool, &maya, YES, 5 * USDC).is_err(), "stake after close");
    assert!(env.propose(&pool, &arjun, Outcome::Yes).is_err(), "non-resolver propose");
    env.propose(&pool, &host, Outcome::Yes).unwrap();
    assert!(env.finalize(&pool).is_err(), "finalize inside objection window");
    env.warp(601);
    assert!(env.object(&pool, &priya, NO).is_err(), "object after the window");
    env.finalize(&pool).unwrap();
    let p: Pool = env.load(&pool);
    assert_eq!((p.status, p.outcome, p.settlement), (Status::Final, Outcome::Yes, Settlement::Settled));

    let relayer_before = env.svm.get_account(&env.relayer.pubkey()).unwrap().lamports;
    for (u, side) in [(&arjun, YES), (&priya, NO), (&rohan, YES), (&sam, NO), (&maya, YES)] {
        env.claim(&pool, &u.pubkey(), side).unwrap();
        assert!(!env.exists(&Env::position_pda(&pool, &u.pubkey(), side)), "position closed on claim");
    }
    assert!(env.claim(&pool, &maya.pubkey(), YES).is_err(), "double claim");
    // Gross 50 / 30 / 20 to the winners; losers keep what they did not stake.
    assert_eq!(env.balance(&env.ata(&arjun.pubkey())), 120 * USDC);
    assert_eq!(env.balance(&env.ata(&rohan.pubkey())), 112 * USDC);
    assert_eq!(env.balance(&env.ata(&maya.pubkey())), 108 * USDC);
    assert_eq!(env.balance(&env.ata(&priya.pubkey())), 75 * USDC);
    assert_eq!(env.balance(&env.ata(&sam.pubkey())), 85 * USDC);
    assert_eq!(env.balance(&Env::vault_pda(&pool)), 0);
    // The relayer paid position rent at stake time and got it back on claim.
    let relayer_after = env.svm.get_account(&env.relayer.pubkey()).unwrap().lamports;
    assert!(relayer_after > relayer_before, "rent returned to the relayer");

    env.sweep(&pool).unwrap();
    assert!(env.load::<Pool>(&pool).swept);
    assert_eq!(env.balance(&env.ata(&env.treasury.pubkey())), 0);
}

#[test]
fn p04_losing_side_fee_split() {
    let Pavilion { mut env, host, pool, arjun, priya, rohan, sam, maya } = pavilion(200, 5000);
    env.warp(3601);
    env.propose(&pool, &host, Outcome::Yes).unwrap();
    env.warp(601);
    env.finalize(&pool).unwrap();
    let p: Pool = env.load(&pool);
    assert_eq!((p.fee, p.creator_fee), (800_000, 400_000));
    assert!(env.sweep(&pool).is_err(), "fees before sweep");
    for (u, side) in [(&arjun, YES), (&priya, NO), (&rohan, YES), (&sam, NO), (&maya, YES)] {
        env.claim(&pool, &u.pubkey(), side).unwrap();
    }
    assert_eq!(env.balance(&env.ata(&arjun.pubkey())), 70 * USDC + 49_600_000);
    assert_eq!(env.balance(&env.ata(&rohan.pubkey())), 82 * USDC + 29_760_000);
    assert_eq!(env.balance(&env.ata(&maya.pubkey())), 88 * USDC + 19_840_000);
    env.collect_fees(&pool, &host.pubkey()).unwrap();
    assert!(env.collect_fees(&pool, &host.pubkey()).is_err(), "fees collected once");
    assert_eq!(env.balance(&env.ata(&host.pubkey())), 400_000);
    assert_eq!(env.balance(&env.ata(&env.treasury.pubkey())), 400_000);
    env.sweep(&pool).unwrap();
    assert_eq!(env.balance(&Env::vault_pda(&pool)), 0);
}

#[test]
fn p07_rounding_goes_to_treasury() {
    let mut env = Env::new();
    let host = Keypair::new();
    let pool = env.create_pool(&host, env.pool_args(7, host.pubkey(), 60)).unwrap();
    let [a, b, c, d]: [Keypair; 4] = users(4).try_into().unwrap();
    for (u, side, amt) in [(&a, YES, 7), (&b, YES, 11), (&c, YES, 13), (&d, NO, 100)] {
        env.fund(&u.pubkey(), amt * USDC);
        env.stake(&pool, u, side, amt * USDC).unwrap();
    }
    env.warp(61);
    env.propose(&pool, &host, Outcome::Yes).unwrap();
    env.warp(601);
    env.finalize(&pool).unwrap();
    for (u, side) in [(&a, YES), (&b, YES), (&c, YES), (&d, NO)] {
        env.claim(&pool, &u.pubkey(), side).unwrap();
    }
    assert_eq!(env.balance(&env.ata(&a.pubkey())), 29_580_645);
    assert_eq!(env.balance(&env.ata(&b.pubkey())), 46_483_870);
    assert_eq!(env.balance(&env.ata(&c.pubkey())), 54_935_483);
    assert_eq!(env.balance(&Env::vault_pda(&pool)), 2, "two micro-units of rounding");
    env.sweep(&pool).unwrap();
    assert_eq!(env.balance(&env.ata(&env.treasury.pubkey())), 2);
    assert_eq!(env.balance(&Env::vault_pda(&pool)), 0);
}

#[test]
fn p05_one_sided_pool_refunds() {
    let mut env = Env::new();
    let host = Keypair::new();
    let pool = env.create_pool(&host, env.pool_args(5, host.pubkey(), 60)).unwrap();
    let [a, m]: [Keypair; 2] = users(2).try_into().unwrap();
    env.fund(&a.pubkey(), 30 * USDC);
    env.fund(&m.pubkey(), 12 * USDC);
    env.stake(&pool, &a, YES, 30 * USDC).unwrap();
    env.stake(&pool, &m, YES, 12 * USDC).unwrap();
    env.warp(61);
    env.propose(&pool, &host, Outcome::Yes).unwrap();
    env.warp(601);
    env.finalize(&pool).unwrap();
    assert_eq!(env.load::<Pool>(&pool).settlement, Settlement::RefundOneSided);
    assert!(env.sweep(&pool).is_err(), "refunds pending");
    env.claim(&pool, &a.pubkey(), YES).unwrap();
    env.claim(&pool, &m.pubkey(), YES).unwrap();
    assert_eq!(env.balance(&env.ata(&a.pubkey())), 30 * USDC);
    assert_eq!(env.balance(&env.ata(&m.pubkey())), 12 * USDC);
    env.sweep(&pool).unwrap();
}

#[test]
fn p08_multiple_entries_aggregate_into_one_position() {
    let mut env = Env::new();
    let host = Keypair::new();
    let pool = env.create_pool(&host, env.pool_args(8, host.pubkey(), 60)).unwrap();
    let [maya, priya]: [Keypair; 2] = users(2).try_into().unwrap();
    env.fund(&maya.pubkey(), 20 * USDC);
    env.fund(&priya.pubkey(), 20 * USDC);
    env.stake(&pool, &maya, YES, 5 * USDC).unwrap();
    env.stake(&pool, &maya, YES, 7 * USDC).unwrap();
    env.stake(&pool, &priya, NO, 8 * USDC).unwrap();
    let pos: Position = env.load(&Env::position_pda(&pool, &maya.pubkey(), YES));
    assert_eq!((pos.stake, pos.entries), (12 * USDC, 2));
    assert_eq!(env.load::<Pool>(&pool).yes_people, 1);
}

#[test]
fn dispute_goes_to_the_arbiter() {
    let Pavilion { mut env, host, pool, arjun, priya, rohan, sam, maya } = pavilion(0, 0);
    env.warp(3601);
    env.propose(&pool, &host, Outcome::Yes).unwrap();
    let outsider = Keypair::new();
    assert!(env.object(&pool, &outsider, NO).is_err(), "only participants object");
    env.object(&pool, &priya, NO).unwrap();
    assert_eq!(env.load::<Pool>(&pool).status, Status::Disputed);
    env.warp(601);
    assert!(env.finalize(&pool).is_err(), "disputed pools wait for the arbiter");
    env.arbitrate(&pool, Outcome::No).unwrap();
    for (u, side) in [(&arjun, YES), (&priya, NO), (&rohan, YES), (&sam, NO), (&maya, YES)] {
        env.claim(&pool, &u.pubkey(), side).unwrap();
    }
    // P02: No wins -> 62.5 / 37.5 gross.
    assert_eq!(env.balance(&env.ata(&priya.pubkey())), 75 * USDC + 62_500_000);
    assert_eq!(env.balance(&env.ata(&sam.pubkey())), 85 * USDC + 37_500_000);
    assert_eq!(env.balance(&env.ata(&maya.pubkey())), 88 * USDC);
}

#[test]
fn silent_resolver_lets_anyone_void() {
    let Pavilion { mut env, pool, arjun, priya, .. } = pavilion(0, 0);
    env.warp(3601);
    assert!(env.finalize(&pool).is_err(), "resolve window still running");
    env.warp(86_401);
    env.finalize(&pool).unwrap();
    let p: Pool = env.load(&pool);
    assert_eq!((p.outcome, p.settlement), (Outcome::Void, Settlement::RefundVoid));
    env.claim(&pool, &arjun.pubkey(), YES).unwrap();
    env.claim(&pool, &priya.pubkey(), NO).unwrap();
    assert_eq!(env.balance(&env.ata(&arjun.pubkey())), 100 * USDC);
    assert_eq!(env.balance(&env.ata(&priya.pubkey())), 100 * USDC);
}

#[test]
fn arbiter_can_void_early_but_not_decide_early() {
    let Pavilion { mut env, pool, .. } = pavilion(0, 0);
    assert!(env.arbitrate(&pool, Outcome::Yes).is_err(), "no Yes/No before close");
    env.arbitrate(&pool, Outcome::Void).unwrap();
    assert_eq!(env.load::<Pool>(&pool).settlement, Settlement::RefundVoid);
}

#[test]
fn create_and_stake_guards() {
    let mut env = Env::new();
    let host = Keypair::new();
    let mut bad = env.pool_args(1, host.pubkey(), 3600);
    bad.fee_bps = 1001;
    assert!(env.create_pool(&host, bad).is_err(), "fee cap");
    let mut bad = env.pool_args(2, host.pubkey(), -1);
    bad.close_at = env.now() - 1;
    assert!(env.create_pool(&host, bad).is_err(), "close in the past");
    let mut bad = env.pool_args(3, host.pubkey(), 3600);
    bad.objection_secs = 5;
    assert!(env.create_pool(&host, bad).is_err(), "objection window too short");
    let mut bad = env.pool_args(4, host.pubkey(), 3600);
    bad.question = String::new();
    assert!(env.create_pool(&host, bad).is_err(), "empty question");

    let pool = env.create_pool(&host, env.pool_args(5, host.pubkey(), 3600)).unwrap();
    let u = Keypair::new();
    env.fund(&u.pubkey(), 500 * USDC);
    assert!(env.stake(&pool, &u, YES, USDC / 2).is_err(), "below min stake");
    assert!(env.stake(&pool, &u, YES, 101 * USDC).is_err(), "above max stake");
    assert!(env.stake(&pool, &u, 2, USDC).is_err(), "bad side");
    env.stake(&pool, &u, YES, USDC).unwrap();
    // A user may hold both sides; each is its own position.
    env.stake(&pool, &u, NO, USDC).unwrap();
    let p: Pool = env.load(&pool);
    assert_eq!((p.yes_people, p.no_people), (1, 1));
}

#[test]
fn live_micro_pool_fast_cycle() {
    // Keeper-created in-match pool: 3-minute window, 60 s objection window.
    let mut env = Env::new();
    let keeper = Keypair::new();
    let mut args = env.pool_args(99, keeper.pubkey(), 180);
    args.kind = PoolKind::Live;
    args.question = "10+ runs this over?".to_string();
    args.objection_secs = 60;
    args.resolve_window_secs = 600;
    let pool = env.create_pool(&keeper, args).unwrap();
    let [a, b]: [Keypair; 2] = users(2).try_into().unwrap();
    env.fund(&a.pubkey(), 5 * USDC);
    env.fund(&b.pubkey(), 5 * USDC);
    env.stake(&pool, &a, YES, 2 * USDC).unwrap();
    env.stake(&pool, &b, NO, 3 * USDC).unwrap();
    env.warp(181);
    env.propose(&pool, &keeper, Outcome::No).unwrap();
    env.warp(61);
    env.finalize(&pool).unwrap();
    env.claim(&pool, &a.pubkey(), YES).unwrap();
    env.claim(&pool, &b.pubkey(), NO).unwrap();
    assert_eq!(env.balance(&env.ata(&b.pubkey())), 7 * USDC);
    assert_eq!(env.balance(&env.ata(&a.pubkey())), 3 * USDC);
}
