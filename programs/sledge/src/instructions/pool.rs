use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked},
};

use crate::{
    constants::*,
    error::SledgeError,
    events::*,
    math,
    state::{Config, Outcome, Pool, PoolKind, Position, Settlement, Side, Status},
};

/// Move tokens out of a vault owned by `authority` (a pool or contest PDA).
pub fn vault_transfer<'info>(
    token_program: &Interface<'info, TokenInterface>,
    vault: &InterfaceAccount<'info, TokenAccount>,
    to: &InterfaceAccount<'info, TokenAccount>,
    mint: &InterfaceAccount<'info, Mint>,
    authority: AccountInfo<'info>,
    signer_seeds: &[&[&[u8]]],
    amount: u64,
) -> Result<()> {
    if amount == 0 {
        return Ok(());
    }
    let accounts = TransferChecked {
        from: vault.to_account_info(),
        mint: mint.to_account_info(),
        to: to.to_account_info(),
        authority,
    };
    transfer_checked(
        CpiContext::new_with_signer(token_program.key(), accounts, signer_seeds),
        amount,
        mint.decimals,
    )
}

fn check_window(objection_secs: u32, resolve_window_secs: u32) -> Result<()> {
    require!(
        (MIN_OBJECTION_SECS..=MAX_OBJECTION_SECS).contains(&objection_secs)
            && (MIN_RESOLVE_WINDOW_SECS..=MAX_RESOLVE_WINDOW_SECS).contains(&resolve_window_secs),
        SledgeError::BadWindow
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// create_pool
// ---------------------------------------------------------------------------

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct CreatePoolArgs {
    pub nonce: u64,
    pub kind: PoolKind,
    pub question: String,
    pub group_id: [u8; 16],
    pub match_id: u64,
    pub close_at: i64,
    pub objection_secs: u32,
    pub resolve_window_secs: u32,
    pub fee_bps: u16,
    pub creator_share_bps: u16,
    pub min_stake: u64,
    pub max_stake: u64,
    pub min_people_per_side: u16,
    pub resolver: Pubkey,
}

#[derive(Accounts)]
#[instruction(args: CreatePoolArgs)]
pub struct CreatePool<'info> {
    /// Pays rent and fees (the Sledge relayer for gasless users).
    #[account(mut)]
    pub payer: Signer<'info>,
    pub creator: Signer<'info>,
    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = payer,
        space = 8 + Pool::INIT_SPACE,
        seeds = [POOL_SEED, creator.key().as_ref(), &args.nonce.to_le_bytes()],
        bump
    )]
    pub pool: Box<Account<'info, Pool>>,
    #[account(
        init,
        payer = payer,
        seeds = [VAULT_SEED, pool.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = pool,
        token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(address = config.mint @ SledgeError::WrongMint)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_pool(ctx: Context<CreatePool>, args: CreatePoolArgs) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(!config.paused, SledgeError::Paused);
    let now = Clock::get()?.unix_timestamp;
    let q = args.question.trim();
    require!(!q.is_empty() && args.question.len() <= MAX_QUESTION_LEN, SledgeError::BadQuestion);
    require!(args.close_at > now, SledgeError::CloseInPast);
    require!(args.fee_bps <= MAX_FEE_BPS, SledgeError::FeeTooHigh);
    require!(args.creator_share_bps as u64 <= math::BPS, SledgeError::BadShare);
    require!(
        args.min_stake >= 1 && args.max_stake >= args.min_stake && args.min_people_per_side >= 1,
        SledgeError::BadStakeLimits
    );
    check_window(args.objection_secs, args.resolve_window_secs)?;

    let pool = &mut ctx.accounts.pool;
    pool.creator = ctx.accounts.creator.key();
    pool.resolver = args.resolver;
    pool.nonce = args.nonce;
    pool.kind = args.kind;
    pool.question = args.question;
    pool.group_id = args.group_id;
    pool.match_id = args.match_id;
    pool.created_at = now;
    pool.close_at = args.close_at;
    pool.objection_secs = args.objection_secs;
    pool.resolve_by = args.close_at + args.resolve_window_secs as i64;
    pool.fee_bps = args.fee_bps;
    pool.creator_share_bps = args.creator_share_bps;
    pool.min_stake = args.min_stake;
    pool.max_stake = args.max_stake;
    pool.min_people_per_side = args.min_people_per_side;
    pool.yes_total = 0;
    pool.no_total = 0;
    pool.yes_people = 0;
    pool.no_people = 0;
    pool.status = Status::Open;
    pool.proposed = Outcome::Pending;
    pool.proposed_at = 0;
    pool.outcome = Outcome::Pending;
    pool.settlement = Settlement::Pending;
    pool.finalized_at = 0;
    pool.fee = 0;
    pool.creator_fee = 0;
    pool.fees_collected = false;
    pool.claimed_people = 0;
    pool.winners_claimed = 0;
    pool.paid_out = 0;
    pool.swept = false;
    pool.bump = ctx.bumps.pool;
    pool.vault_bump = ctx.bumps.vault;
    config.pools_created += 1;

    emit!(PoolCreated {
        pool: pool.key(),
        creator: pool.creator,
        resolver: pool.resolver,
        kind: pool.kind,
        close_at: pool.close_at,
        group_id: pool.group_id,
    });
    Ok(())
}

// ---------------------------------------------------------------------------
// stake
// ---------------------------------------------------------------------------

#[derive(Accounts)]
#[instruction(side: u8)]
pub struct StakeOnPool<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub owner: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [POOL_SEED, pool.creator.as_ref(), &pool.nonce.to_le_bytes()], bump = pool.bump)]
    pub pool: Box<Account<'info, Pool>>,
    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + Position::INIT_SPACE,
        seeds = [POSITION_SEED, pool.key().as_ref(), owner.key().as_ref(), &[side]],
        bump
    )]
    pub position: Account<'info, Position>,
    #[account(mut, token::mint = mint, token::authority = owner, token::token_program = token_program)]
    pub owner_token: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, seeds = [VAULT_SEED, pool.key().as_ref()], bump = pool.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(address = config.mint @ SledgeError::WrongMint)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handle_stake(ctx: Context<StakeOnPool>, side: u8, amount: u64) -> Result<()> {
    require!(!ctx.accounts.config.paused, SledgeError::Paused);
    let side = Side::from_u8(side).ok_or(SledgeError::BadSide)?;
    let now = Clock::get()?.unix_timestamp;
    let pool = &mut ctx.accounts.pool;
    require!(pool.status == Status::Open && now < pool.close_at, SledgeError::EntriesClosed);
    require!(amount >= pool.min_stake && amount <= pool.max_stake, SledgeError::StakeOutOfRange);

    let position = &mut ctx.accounts.position;
    if position.entries == 0 {
        position.pool = pool.key();
        position.owner = ctx.accounts.owner.key();
        position.side = side;
        position.stake = 0;
        position.rent_payer = ctx.accounts.payer.key();
        position.bump = ctx.bumps.position;
        match side {
            Side::Yes => pool.yes_people += 1,
            Side::No => pool.no_people += 1,
        }
    }
    position.stake = position.stake.checked_add(amount).ok_or(SledgeError::Overflow)?;
    position.entries = position.entries.saturating_add(1);
    match side {
        Side::Yes => pool.yes_total = pool.yes_total.checked_add(amount).ok_or(SledgeError::Overflow)?,
        Side::No => pool.no_total = pool.no_total.checked_add(amount).ok_or(SledgeError::Overflow)?,
    }

    let accounts = TransferChecked {
        from: ctx.accounts.owner_token.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };
    transfer_checked(
        CpiContext::new(ctx.accounts.token_program.key(), accounts),
        amount,
        ctx.accounts.mint.decimals,
    )?;

    emit!(Staked {
        pool: pool.key(),
        owner: position.owner,
        side,
        amount,
        yes_total: pool.yes_total,
        no_total: pool.no_total,
    });
    Ok(())
}

// ---------------------------------------------------------------------------
// resolution: propose -> (object -> arbitrate) -> finalize
// ---------------------------------------------------------------------------

/// Apply a final outcome and freeze the settlement terms.
fn settle_pool(pool: &mut Pool, outcome: Outcome, now: i64) {
    pool.outcome = outcome;
    pool.status = Status::Final;
    pool.finalized_at = now;
    let reason = math::pool_refund_reason(outcome == Outcome::Void, pool.yes_people, pool.no_people, pool.min_people_per_side);
    pool.settlement = match reason {
        Some(math::RefundReason::Void) => Settlement::RefundVoid,
        Some(math::RefundReason::OneSided) => Settlement::RefundOneSided,
        Some(math::RefundReason::MinimumNotMet) => Settlement::RefundMinimumNotMet,
        None => {
            let win = outcome.side().expect("settled outcome has a side");
            let lose_side = if win == Side::Yes { Side::No } else { Side::Yes };
            let (fee, creator_fee, _) = math::pool_fees(pool.side_total(lose_side), pool.fee_bps, pool.creator_share_bps);
            pool.fee = fee;
            pool.creator_fee = creator_fee;
            Settlement::Settled
        }
    };
    if pool.settlement.is_refund() || pool.fee == 0 {
        pool.fees_collected = true;
    }
}

#[derive(Accounts)]
pub struct ProposeOutcome<'info> {
    pub resolver: Signer<'info>,
    #[account(
        mut,
        seeds = [POOL_SEED, pool.creator.as_ref(), &pool.nonce.to_le_bytes()],
        bump = pool.bump,
        has_one = resolver @ SledgeError::NotResolver
    )]
    pub pool: Box<Account<'info, Pool>>,
}

pub fn handle_propose(ctx: Context<ProposeOutcome>, outcome: Outcome) -> Result<()> {
    require!(outcome != Outcome::Pending, SledgeError::BadOutcome);
    let now = Clock::get()?.unix_timestamp;
    let pool = &mut ctx.accounts.pool;
    require!(pool.status == Status::Open, SledgeError::WrongState);
    require!(now >= pool.close_at, SledgeError::StillOpen);
    pool.status = Status::Proposed;
    pool.proposed = outcome;
    pool.proposed_at = now;
    emit!(OutcomeProposed { pool: pool.key(), outcome, objection_ends: now + pool.objection_secs as i64 });
    Ok(())
}

#[derive(Accounts)]
pub struct ObjectToOutcome<'info> {
    pub objector: Signer<'info>,
    #[account(mut, seeds = [POOL_SEED, pool.creator.as_ref(), &pool.nonce.to_le_bytes()], bump = pool.bump)]
    pub pool: Box<Account<'info, Pool>>,
    #[account(
        seeds = [POSITION_SEED, pool.key().as_ref(), objector.key().as_ref(), &[position.side.as_u8()]],
        bump = position.bump,
        constraint = position.owner == objector.key() && position.stake > 0 @ SledgeError::NotParticipant
    )]
    pub position: Account<'info, Position>,
}

pub fn handle_object(ctx: Context<ObjectToOutcome>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let pool = &mut ctx.accounts.pool;
    require!(pool.status == Status::Proposed, SledgeError::WrongState);
    require!(now < pool.proposed_at + pool.objection_secs as i64, SledgeError::ObjectionWindowOver);
    pool.status = Status::Disputed;
    emit!(Objected { pool: pool.key(), by: ctx.accounts.objector.key() });
    Ok(())
}

#[derive(Accounts)]
pub struct ArbitratePool<'info> {
    pub arbiter: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump, has_one = arbiter @ SledgeError::NotArbiter)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [POOL_SEED, pool.creator.as_ref(), &pool.nonce.to_le_bytes()], bump = pool.bump)]
    pub pool: Box<Account<'info, Pool>>,
}

/// The arbiter decides a disputed pool, or voids a broken one at any time
/// before it is final. A Yes/No decision is only allowed after close.
pub fn handle_arbitrate(ctx: Context<ArbitratePool>, outcome: Outcome) -> Result<()> {
    require!(outcome != Outcome::Pending, SledgeError::BadOutcome);
    let now = Clock::get()?.unix_timestamp;
    let key = ctx.accounts.pool.key();
    let pool = &mut ctx.accounts.pool;
    require!(pool.status != Status::Final, SledgeError::WrongState);
    if outcome != Outcome::Void {
        require!(now >= pool.close_at, SledgeError::StillOpen);
    }
    settle_pool(pool, outcome, now);
    emit!(PoolFinalized { pool: key, outcome, settlement: pool.settlement, fee: pool.fee });
    Ok(())
}

#[derive(Accounts)]
pub struct FinalizePool<'info> {
    #[account(mut, seeds = [POOL_SEED, pool.creator.as_ref(), &pool.nonce.to_le_bytes()], bump = pool.bump)]
    pub pool: Box<Account<'info, Pool>>,
}

/// Permissionless: confirms an unchallenged proposal once the window has passed,
/// or voids a pool whose resolver never proposed by `resolve_by`.
pub fn handle_finalize(ctx: Context<FinalizePool>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let key = ctx.accounts.pool.key();
    let pool = &mut ctx.accounts.pool;
    let outcome = match pool.status {
        Status::Proposed => {
            require!(now >= pool.proposed_at + pool.objection_secs as i64, SledgeError::ObjectionWindowRunning);
            pool.proposed
        }
        Status::Open => {
            require!(now > pool.resolve_by, SledgeError::WrongState);
            Outcome::Void
        }
        _ => return err!(SledgeError::WrongState),
    };
    settle_pool(pool, outcome, now);
    emit!(PoolFinalized { pool: key, outcome, settlement: pool.settlement, fee: pool.fee });
    Ok(())
}

// ---------------------------------------------------------------------------
// claim (permissionless crank; always pays the position owner)
// ---------------------------------------------------------------------------

#[derive(Accounts)]
pub struct ClaimPosition<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: the position owner; receives the payout. Bound by `has_one` on the position.
    pub owner: UncheckedAccount<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [POOL_SEED, pool.creator.as_ref(), &pool.nonce.to_le_bytes()], bump = pool.bump)]
    pub pool: Box<Account<'info, Pool>>,
    #[account(
        mut,
        seeds = [POSITION_SEED, pool.key().as_ref(), owner.key().as_ref(), &[position.side.as_u8()]],
        bump = position.bump,
        has_one = owner @ SledgeError::WrongOwner,
        has_one = pool,
        close = rent_receiver
    )]
    pub position: Account<'info, Position>,
    /// CHECK: refunded the position rent; must be whoever paid it.
    #[account(mut, address = position.rent_payer @ SledgeError::WrongRentReceiver)]
    pub rent_receiver: UncheckedAccount<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = owner,
        associated_token::token_program = token_program
    )]
    pub owner_token: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, seeds = [VAULT_SEED, pool.key().as_ref()], bump = pool.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(address = config.mint @ SledgeError::WrongMint)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handle_claim(ctx: Context<ClaimPosition>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    require!(pool.status == Status::Final, SledgeError::WrongState);
    let position = &ctx.accounts.position;
    let refund = pool.settlement.is_refund();
    let winner = !refund && pool.outcome.side() == Some(position.side);
    let gross = if refund {
        position.stake
    } else if winner {
        let win = position.side;
        let lose = if win == Side::Yes { Side::No } else { Side::Yes };
        math::winner_gross(position.stake, pool.side_total(win), pool.side_total(lose), pool.fee)
    } else {
        0
    };

    let nonce = pool.nonce.to_le_bytes();
    let seeds: &[&[u8]] = &[POOL_SEED, pool.creator.as_ref(), &nonce, &[pool.bump]];
    vault_transfer(
        &ctx.accounts.token_program,
        &ctx.accounts.vault,
        &ctx.accounts.owner_token,
        &ctx.accounts.mint,
        ctx.accounts.pool.to_account_info(),
        &[seeds],
        gross,
    )?;

    let side = position.side;
    let stake = position.stake;
    let owner = position.owner;
    let pool_key = ctx.accounts.pool.key();
    let pool = &mut ctx.accounts.pool;
    pool.claimed_people += 1;
    if refund || winner {
        pool.winners_claimed += 1;
    }
    pool.paid_out = pool.paid_out.checked_add(gross).ok_or(SledgeError::Overflow)?;
    emit!(Claimed { pool: pool_key, owner, side, stake, gross });
    Ok(())
}

// ---------------------------------------------------------------------------
// fees and rounding
// ---------------------------------------------------------------------------

#[derive(Accounts)]
pub struct CollectPoolFees<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [POOL_SEED, pool.creator.as_ref(), &pool.nonce.to_le_bytes()], bump = pool.bump)]
    pub pool: Box<Account<'info, Pool>>,
    #[account(mut, seeds = [VAULT_SEED, pool.key().as_ref()], bump = pool.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: receives the creator share.
    #[account(address = pool.creator @ SledgeError::NotCreator)]
    pub creator: UncheckedAccount<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = creator,
        associated_token::token_program = token_program
    )]
    pub creator_token: Box<InterfaceAccount<'info, TokenAccount>>,
    /// CHECK: receives the platform share.
    #[account(address = config.treasury @ SledgeError::WrongTreasury)]
    pub treasury: UncheckedAccount<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = treasury,
        associated_token::token_program = token_program
    )]
    pub treasury_token: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(address = config.mint @ SledgeError::WrongMint)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handle_collect_fees(ctx: Context<CollectPoolFees>) -> Result<()> {
    let pool = &ctx.accounts.pool;
    require!(pool.status == Status::Final && pool.settlement == Settlement::Settled, SledgeError::WrongState);
    require!(!pool.fees_collected, SledgeError::AlreadyClaimed);
    let nonce = pool.nonce.to_le_bytes();
    let seeds: &[&[u8]] = &[POOL_SEED, pool.creator.as_ref(), &nonce, &[pool.bump]];
    let creator_fee = pool.creator_fee;
    let platform_fee = pool.fee - pool.creator_fee;
    let authority = ctx.accounts.pool.to_account_info();
    vault_transfer(&ctx.accounts.token_program, &ctx.accounts.vault, &ctx.accounts.creator_token, &ctx.accounts.mint, authority.clone(), &[seeds], creator_fee)?;
    vault_transfer(&ctx.accounts.token_program, &ctx.accounts.vault, &ctx.accounts.treasury_token, &ctx.accounts.mint, authority, &[seeds], platform_fee)?;
    ctx.accounts.pool.fees_collected = true;
    Ok(())
}

#[derive(Accounts)]
pub struct SweepPool<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [POOL_SEED, pool.creator.as_ref(), &pool.nonce.to_le_bytes()], bump = pool.bump)]
    pub pool: Box<Account<'info, Pool>>,
    #[account(mut, seeds = [VAULT_SEED, pool.key().as_ref()], bump = pool.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: the treasury wallet.
    #[account(address = config.treasury @ SledgeError::WrongTreasury)]
    pub treasury: UncheckedAccount<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = treasury,
        associated_token::token_program = token_program
    )]
    pub treasury_token: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(address = config.mint @ SledgeError::WrongMint)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

/// Sends the rounding remainder (or, after the claim window, anything left) to
/// the treasury once every payable position has been claimed.
pub fn handle_sweep(ctx: Context<SweepPool>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let pool = &ctx.accounts.pool;
    require!(pool.status == Status::Final && !pool.swept, SledgeError::WrongState);
    require!(pool.fees_collected, SledgeError::FeesNotCollected);
    let payable = if pool.settlement.is_refund() {
        pool.yes_people + pool.no_people
    } else {
        pool.side_people(pool.outcome.side().expect("settled"))
    };
    require!(
        pool.winners_claimed >= payable || now > pool.finalized_at + CLAIM_WINDOW_SECS,
        SledgeError::SweepNotReady
    );
    let amount = ctx.accounts.vault.amount;
    let nonce = pool.nonce.to_le_bytes();
    let seeds: &[&[u8]] = &[POOL_SEED, pool.creator.as_ref(), &nonce, &[pool.bump]];
    vault_transfer(
        &ctx.accounts.token_program,
        &ctx.accounts.vault,
        &ctx.accounts.treasury_token,
        &ctx.accounts.mint,
        ctx.accounts.pool.to_account_info(),
        &[seeds],
        amount,
    )?;
    let key = ctx.accounts.pool.key();
    ctx.accounts.pool.swept = true;
    emit!(Swept { account: key, amount });
    Ok(())
}
