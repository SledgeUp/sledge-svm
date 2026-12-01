use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked},
};

use crate::{
    constants::*,
    error::SledgeError,
    events::*,
    instructions::pool::vault_transfer,
    math,
    state::{Config, Contest, Entry, Status},
};

// ---------------------------------------------------------------------------
// create_contest / sponsor
// ---------------------------------------------------------------------------

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Debug)]
pub struct CreateContestArgs {
    pub nonce: u64,
    pub title: String,
    /// SHA-256 of the canonical leg list; the text is stored off-chain.
    pub legs_hash: [u8; 32],
    pub n_questions: u8,
    pub group_id: [u8; 16],
    pub entry_fee: u64,
    pub fee_bps: u16,
    pub creator_share_bps: u16,
    pub min_entries: u16,
    pub max_team: u8,
    /// Parlay rule: pay only entries correct on every non-void leg, refund if none.
    pub perfect_only: bool,
    pub close_at: i64,
    pub objection_secs: u32,
    pub resolve_window_secs: u32,
    pub resolver: Pubkey,
}

#[derive(Accounts)]
#[instruction(args: CreateContestArgs)]
pub struct CreateContest<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub creator: Signer<'info>,
    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = payer,
        space = 8 + Contest::INIT_SPACE,
        seeds = [CONTEST_SEED, creator.key().as_ref(), &args.nonce.to_le_bytes()],
        bump
    )]
    pub contest: Box<Account<'info, Contest>>,
    #[account(
        init,
        payer = payer,
        seeds = [VAULT_SEED, contest.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = contest,
        token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(address = config.mint @ SledgeError::WrongMint)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_contest(ctx: Context<CreateContest>, args: CreateContestArgs) -> Result<()> {
    let config = &mut ctx.accounts.config;
    require!(!config.paused, SledgeError::Paused);
    let now = Clock::get()?.unix_timestamp;
    require!((MIN_QUESTIONS..=MAX_QUESTIONS).contains(&args.n_questions), SledgeError::BadQuestionCount);
    require!(args.legs_hash != [0u8; 32], SledgeError::BadLegsHash);
    require!(!args.title.trim().is_empty() && args.title.len() <= MAX_TITLE_LEN, SledgeError::BadQuestion);
    require!(args.close_at > now, SledgeError::CloseInPast);
    require!(args.fee_bps <= MAX_FEE_BPS, SledgeError::FeeTooHigh);
    require!(args.creator_share_bps as u64 <= math::BPS, SledgeError::BadShare);
    require!(args.min_entries >= 1, SledgeError::BadStakeLimits);
    require!(args.max_team >= 1 && args.max_team as usize <= MAX_TEAM, SledgeError::BadTeam);
    require!(
        (MIN_OBJECTION_SECS..=MAX_OBJECTION_SECS).contains(&args.objection_secs)
            && (MIN_RESOLVE_WINDOW_SECS..=MAX_RESOLVE_WINDOW_SECS).contains(&args.resolve_window_secs),
        SledgeError::BadWindow
    );

    let c = &mut ctx.accounts.contest;
    c.creator = ctx.accounts.creator.key();
    c.resolver = args.resolver;
    c.nonce = args.nonce;
    c.title = args.title;
    c.n_questions = args.n_questions;
    c.legs_hash = args.legs_hash;
    c.group_id = args.group_id;
    c.entry_fee = args.entry_fee;
    c.sponsor_total = 0;
    c.fee_bps = args.fee_bps;
    c.creator_share_bps = args.creator_share_bps;
    c.min_entries = args.min_entries;
    c.max_team = args.max_team;
    c.perfect_only = args.perfect_only;
    c.created_at = now;
    c.close_at = args.close_at;
    c.objection_secs = args.objection_secs;
    c.resolve_by = args.close_at + args.resolve_window_secs as i64;
    c.status = Status::Open;
    c.bump = ctx.bumps.contest;
    c.vault_bump = ctx.bumps.vault;
    config.contests_created += 1;
    emit!(ContestCreated {
        contest: c.key(),
        creator: c.creator,
        entry_fee: c.entry_fee,
        close_at: c.close_at,
        n_questions: c.n_questions,
        perfect_only: c.perfect_only,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct SponsorContest<'info> {
    pub creator: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(
        mut,
        seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()],
        bump = contest.bump,
        has_one = creator @ SledgeError::NotSponsor
    )]
    pub contest: Box<Account<'info, Contest>>,
    #[account(mut, token::mint = mint, token::authority = creator, token::token_program = token_program)]
    pub creator_token: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, seeds = [VAULT_SEED, contest.key().as_ref()], bump = contest.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(address = config.mint @ SledgeError::WrongMint)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

/// The creator prefunds prize money. Sponsor funds are never charged a fee and
/// come back in full if the contest is cancelled.
pub fn handle_sponsor(ctx: Context<SponsorContest>, amount: u64) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let c = &mut ctx.accounts.contest;
    require!(c.status == Status::Open && now < c.close_at, SledgeError::EntriesClosed);
    require!(amount > 0, SledgeError::StakeOutOfRange);
    c.sponsor_total = c.sponsor_total.checked_add(amount).ok_or(SledgeError::Overflow)?;
    let accounts = TransferChecked {
        from: ctx.accounts.creator_token.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
        authority: ctx.accounts.creator.to_account_info(),
    };
    transfer_checked(CpiContext::new(ctx.accounts.token_program.key(), accounts), amount, ctx.accounts.mint.decimals)
}

// ---------------------------------------------------------------------------
// entries: create (leader sets answers and shares) -> each member funds
// ---------------------------------------------------------------------------

#[derive(Accounts)]
pub struct CreateEntry<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub leader: Signer<'info>,
    #[account(mut, seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()], bump = contest.bump)]
    pub contest: Box<Account<'info, Contest>>,
    #[account(
        init,
        payer = payer,
        space = 8 + Entry::INIT_SPACE,
        seeds = [ENTRY_SEED, contest.key().as_ref(), leader.key().as_ref()],
        bump
    )]
    pub entry: Box<Account<'info, Entry>>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_entry(
    ctx: Context<CreateEntry>,
    label: String,
    answers_yes: u32,
    members: Vec<Pubkey>,
    shares: Vec<u64>,
) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let c = &mut ctx.accounts.contest;
    require!(c.status == Status::Open && now < c.close_at, SledgeError::EntriesClosed);
    require!(label.len() <= MAX_LABEL_LEN, SledgeError::BadQuestion);
    require!(answers_yes & !math::question_mask(c.n_questions) == 0, SledgeError::BadAnswers);
    let n = members.len();
    require!(n >= 1 && n <= c.max_team as usize && shares.len() == n, SledgeError::BadTeam);
    for i in 0..n {
        for j in (i + 1)..n {
            require!(members[i] != members[j], SledgeError::BadTeam);
        }
    }
    require!(members.contains(&ctx.accounts.leader.key()), SledgeError::BadTeam);
    let total: u64 = shares.iter().try_fold(0u64, |a, s| a.checked_add(*s)).ok_or(SledgeError::Overflow)?;
    require!(total == c.entry_fee, SledgeError::BadShares);

    let e = &mut ctx.accounts.entry;
    e.contest = c.key();
    e.leader = ctx.accounts.leader.key();
    e.label = label;
    e.answers_yes = answers_yes;
    e.n_members = n as u8;
    e.members = [Pubkey::default(); MAX_TEAM];
    e.shares = [0; MAX_TEAM];
    e.members[..n].copy_from_slice(&members);
    e.shares[..n].copy_from_slice(&shares);
    e.funded_mask = 0;
    e.claimed_mask = 0;
    e.locked = false;
    e.scored = false;
    e.bump = ctx.bumps.entry;
    c.entries_created += 1;
    Ok(())
}

#[derive(Accounts)]
pub struct FundEntry<'info> {
    pub member: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()], bump = contest.bump)]
    pub contest: Box<Account<'info, Contest>>,
    #[account(mut, seeds = [ENTRY_SEED, contest.key().as_ref(), entry.leader.as_ref()], bump = entry.bump, has_one = contest)]
    pub entry: Box<Account<'info, Entry>>,
    /// Only needed when the member's share is above zero (free contests need no token account).
    #[account(mut, token::mint = mint, token::authority = member, token::token_program = token_program)]
    pub member_token: Option<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut, seeds = [VAULT_SEED, contest.key().as_ref()], bump = contest.vault_bump)]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(address = config.mint @ SledgeError::WrongMint)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

/// A member pays their share, which is also their approval of the answers.
/// The entry locks when the last member funds before close.
pub fn handle_fund_entry(ctx: Context<FundEntry>) -> Result<()> {
    require!(!ctx.accounts.config.paused, SledgeError::Paused);
    let now = Clock::get()?.unix_timestamp;
    let c = &mut ctx.accounts.contest;
    require!(c.status == Status::Open && now < c.close_at, SledgeError::EntriesClosed);
    let e = &mut ctx.accounts.entry;
    let i = e.member_index(&ctx.accounts.member.key()).ok_or(SledgeError::NotMember)?;
    require!(e.funded_mask & (1 << i) == 0, SledgeError::AlreadyFunded);
    let share = e.shares[i];
    if share > 0 {
        let member_token = ctx.accounts.member_token.as_ref().ok_or(SledgeError::WrongOwner)?;
        let accounts = TransferChecked {
            from: member_token.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.vault.to_account_info(),
            authority: ctx.accounts.member.to_account_info(),
        };
        transfer_checked(CpiContext::new(ctx.accounts.token_program.key(), accounts), share, ctx.accounts.mint.decimals)?;
    }
    e.funded_mask |= 1 << i;
    // Every funded member is owed a claim (a prize share, zero, or a refund if
    // the entry never locks), so sweep must wait for all of them.
    c.members_to_claim += 1;
    if e.all_funded() {
        e.locked = true;
        c.locked_entries += 1;
        e.lock_seq = c.locked_entries;
        c.entry_pot = c.entry_pot.checked_add(c.entry_fee).ok_or(SledgeError::Overflow)?;
        emit!(EntryLocked { contest: c.key(), entry: e.key(), lock_seq: e.lock_seq });
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// results: propose -> (object -> arbitrate) -> finalize
// ---------------------------------------------------------------------------

fn settle_contest(c: &mut Contest, yes: u32, void: u32, now: i64) {
    c.results_yes = yes;
    c.results_void = void;
    c.status = Status::Final;
    c.finalized_at = now;
    c.cancelled = math::contest_cancel_reason(c.locked_entries, c.min_entries, void, c.n_questions).is_some();
    if !c.cancelled {
        let (fee, creator_fee, _) = math::contest_pot(c.entry_pot, c.sponsor_total, c.fee_bps, c.creator_share_bps);
        c.fee = fee;
        c.creator_fee = creator_fee;
    }
    c.fees_collected = c.cancelled || c.fee == 0;
    c.sponsor_refunded = !c.cancelled || c.sponsor_total == 0;
}

fn check_results(c: &Contest, yes: u32, void: u32) -> Result<()> {
    let mask = math::question_mask(c.n_questions);
    require!(yes & !mask == 0 && void & !mask == 0 && yes & void == 0, SledgeError::BadAnswers);
    Ok(())
}

#[derive(Accounts)]
pub struct ProposeResults<'info> {
    pub resolver: Signer<'info>,
    #[account(
        mut,
        seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()],
        bump = contest.bump,
        has_one = resolver @ SledgeError::NotResolver
    )]
    pub contest: Box<Account<'info, Contest>>,
}

pub fn handle_propose_results(ctx: Context<ProposeResults>, yes: u32, void: u32) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let c = &mut ctx.accounts.contest;
    check_results(c, yes, void)?;
    require!(c.status == Status::Open, SledgeError::WrongState);
    require!(now >= c.close_at, SledgeError::StillOpen);
    c.status = Status::Proposed;
    c.proposed_yes = yes;
    c.proposed_void = void;
    c.proposed_at = now;
    Ok(())
}

#[derive(Accounts)]
pub struct ObjectToResults<'info> {
    pub objector: Signer<'info>,
    #[account(mut, seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()], bump = contest.bump)]
    pub contest: Box<Account<'info, Contest>>,
    #[account(seeds = [ENTRY_SEED, contest.key().as_ref(), entry.leader.as_ref()], bump = entry.bump, has_one = contest)]
    pub entry: Box<Account<'info, Entry>>,
}

pub fn handle_object_results(ctx: Context<ObjectToResults>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let e = &ctx.accounts.entry;
    require!(e.locked && e.member_index(&ctx.accounts.objector.key()).is_some(), SledgeError::NotParticipant);
    let c = &mut ctx.accounts.contest;
    require!(c.status == Status::Proposed, SledgeError::WrongState);
    require!(now < c.proposed_at + c.objection_secs as i64, SledgeError::ObjectionWindowOver);
    c.status = Status::Disputed;
    Ok(())
}

#[derive(Accounts)]
pub struct ArbitrateContest<'info> {
    pub arbiter: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump, has_one = arbiter @ SledgeError::NotArbiter)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()], bump = contest.bump)]
    pub contest: Box<Account<'info, Contest>>,
}

pub fn handle_arbitrate_contest(ctx: Context<ArbitrateContest>, yes: u32, void: u32) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let key = ctx.accounts.contest.key();
    let c = &mut ctx.accounts.contest;
    check_results(c, yes, void)?;
    require!(c.status != Status::Final, SledgeError::WrongState);
    // Before close the arbiter may only cancel (all questions void).
    if void != math::question_mask(c.n_questions) {
        require!(now >= c.close_at, SledgeError::StillOpen);
    }
    settle_contest(c, yes, void, now);
    emit!(ContestFinalized { contest: key, results_yes: yes, results_void: void, cancelled: c.cancelled });
    Ok(())
}

#[derive(Accounts)]
pub struct FinalizeContest<'info> {
    #[account(mut, seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()], bump = contest.bump)]
    pub contest: Box<Account<'info, Contest>>,
}

pub fn handle_finalize_contest(ctx: Context<FinalizeContest>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let key = ctx.accounts.contest.key();
    let c = &mut ctx.accounts.contest;
    let (yes, void) = match c.status {
        Status::Proposed => {
            require!(now >= c.proposed_at + c.objection_secs as i64, SledgeError::ObjectionWindowRunning);
            (c.proposed_yes, c.proposed_void)
        }
        Status::Open => {
            require!(now > c.resolve_by, SledgeError::WrongState);
            (0, math::question_mask(c.n_questions))
        }
        _ => return err!(SledgeError::WrongState),
    };
    settle_contest(c, yes, void, now);
    emit!(ContestFinalized { contest: key, results_yes: yes, results_void: void, cancelled: c.cancelled });
    Ok(())
}

// ---------------------------------------------------------------------------
// scoring crank and claims
// ---------------------------------------------------------------------------

#[derive(Accounts)]
pub struct ScoreEntry<'info> {
    #[account(mut, seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()], bump = contest.bump)]
    pub contest: Box<Account<'info, Contest>>,
    #[account(mut, seeds = [ENTRY_SEED, contest.key().as_ref(), entry.leader.as_ref()], bump = entry.bump, has_one = contest)]
    pub entry: Box<Account<'info, Entry>>,
}

/// Permissionless. Every locked entry must be scored before prizes are paid,
/// so ties are known exactly. Lock order never breaks a tie. When the last
/// entry is scored, a perfect-only contest with no perfect entry turns into a
/// full refund (no fee, sponsor returned).
pub fn handle_score_entry(ctx: Context<ScoreEntry>) -> Result<()> {
    let key = ctx.accounts.contest.key();
    let c = &mut ctx.accounts.contest;
    require!(c.status == Status::Final && !c.cancelled, SledgeError::WrongState);
    let e = &mut ctx.accounts.entry;
    require!(e.locked, SledgeError::NotLocked);
    require!(!e.scored, SledgeError::AlreadyScored);
    let score = math::contest_score(e.answers_yes, c.results_yes, c.results_void, c.n_questions);
    e.score = score;
    e.scored = true;
    if c.scored_entries == 0 || score > c.max_score {
        c.max_score = score;
        c.winners = 1;
    } else if score == c.max_score {
        c.winners += 1;
    }
    c.scored_entries += 1;
    if c.scored_entries == c.locked_entries {
        if math::no_winner(c.perfect_only, c.max_score, c.n_questions, c.results_void) {
            c.cancelled = true;
            c.no_winner = true;
            c.fee = 0;
            c.creator_fee = 0;
            c.fees_collected = true;
            c.sponsor_refunded = c.sponsor_total == 0;
        }
        emit!(ContestScored { contest: key, max_score: c.max_score, winners: c.winners, no_winner: c.no_winner });
    }
    Ok(())
}

#[derive(Accounts)]
pub struct ClaimMember<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: the entry member being paid; must be listed on the entry.
    pub member: UncheckedAccount<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()], bump = contest.bump)]
    pub contest: Box<Account<'info, Contest>>,
    #[account(mut, seeds = [ENTRY_SEED, contest.key().as_ref(), entry.leader.as_ref()], bump = entry.bump, has_one = contest)]
    pub entry: Box<Account<'info, Entry>>,
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = member,
        associated_token::token_program = token_program
    )]
    pub member_token: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut, seeds = [VAULT_SEED, contest.key().as_ref()], bump = contest.vault_bump)]
    pub vault: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(address = config.mint @ SledgeError::WrongMint)]
    pub mint: Box<InterfaceAccount<'info, Mint>>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

/// Permissionless crank that pays one member: a refund of their funded share if
/// the contest was cancelled or the entry never locked, otherwise their weighted
/// share of the entry's prize (zero if the entry did not win).
pub fn handle_claim_member(ctx: Context<ClaimMember>) -> Result<()> {
    let c = &ctx.accounts.contest;
    require!(c.status == Status::Final, SledgeError::WrongState);
    let e = &ctx.accounts.entry;
    let i = e.member_index(&ctx.accounts.member.key()).ok_or(SledgeError::NotMember)?;
    require!(e.claimed_mask & (1 << i) == 0, SledgeError::AlreadyClaimed);

    let funded = e.funded_mask & (1 << i) != 0;
    let gross = if c.cancelled || !e.locked {
        if funded { e.shares[i] } else { 0 }
    } else {
        require!(c.scored_entries == c.locked_entries, SledgeError::ScoringIncomplete);
        if e.score == c.max_score {
            let prize = math::prize_per_winner(c.prize_pot(), c.winners);
            let (weights, total) = e.weights();
            math::share_floor(prize, weights[i], total)
        } else {
            0
        }
    };

    let nonce = c.nonce.to_le_bytes();
    let seeds: &[&[u8]] = &[CONTEST_SEED, c.creator.as_ref(), &nonce, &[c.bump]];
    vault_transfer(
        &ctx.accounts.token_program,
        &ctx.accounts.vault,
        &ctx.accounts.member_token,
        &ctx.accounts.mint,
        ctx.accounts.contest.to_account_info(),
        &[seeds],
        gross,
    )?;

    let contest_key = ctx.accounts.contest.key();
    let entry_key = ctx.accounts.entry.key();
    ctx.accounts.entry.claimed_mask |= 1 << i;
    let c = &mut ctx.accounts.contest;
    if funded {
        c.members_claimed += 1;
    }
    c.paid_out = c.paid_out.checked_add(gross).ok_or(SledgeError::Overflow)?;
    emit!(MemberPaid { contest: contest_key, entry: entry_key, member: ctx.accounts.member.key(), gross });
    Ok(())
}

#[derive(Accounts)]
pub struct SettleContestFunds<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, seeds = [CONTEST_SEED, contest.creator.as_ref(), &contest.nonce.to_le_bytes()], bump = contest.bump)]
    pub contest: Box<Account<'info, Contest>>,
    #[account(mut, seeds = [VAULT_SEED, contest.key().as_ref()], bump = contest.vault_bump)]
    pub vault: Box<InterfaceAccount<'info, TokenAccount>>,
    /// CHECK: contest creator: receives the creator fee share or the sponsor refund.
    #[account(address = contest.creator @ SledgeError::NotCreator)]
    pub creator: UncheckedAccount<'info>,
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = creator,
        associated_token::token_program = token_program
    )]
    pub creator_token: Box<InterfaceAccount<'info, TokenAccount>>,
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
    pub mint: Box<InterfaceAccount<'info, Mint>>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

/// Permissionless. Pays the creator and platform fee shares (settled contest)
/// or returns the sponsor money (cancelled contest). Idempotent.
pub fn handle_collect_contest_fees(ctx: Context<SettleContestFunds>) -> Result<()> {
    let c = &ctx.accounts.contest;
    require!(c.status == Status::Final, SledgeError::WrongState);
    // Fees wait for scoring: a perfect-only contest may still turn into a refund.
    require!(c.cancelled || c.scored_entries == c.locked_entries, SledgeError::ScoringIncomplete);
    let nonce = c.nonce.to_le_bytes();
    let seeds: &[&[u8]] = &[CONTEST_SEED, c.creator.as_ref(), &nonce, &[c.bump]];
    let authority = ctx.accounts.contest.to_account_info();
    let (to_creator, to_treasury) = if !c.fees_collected {
        (c.creator_fee, c.fee - c.creator_fee)
    } else if !c.sponsor_refunded {
        (c.sponsor_total, 0)
    } else {
        return err!(SledgeError::AlreadyClaimed);
    };
    vault_transfer(&ctx.accounts.token_program, &ctx.accounts.vault, &ctx.accounts.creator_token, &ctx.accounts.mint, authority.clone(), &[seeds], to_creator)?;
    vault_transfer(&ctx.accounts.token_program, &ctx.accounts.vault, &ctx.accounts.treasury_token, &ctx.accounts.mint, authority, &[seeds], to_treasury)?;
    let c = &mut ctx.accounts.contest;
    c.fees_collected = true;
    c.sponsor_refunded = true;
    Ok(())
}

/// Permissionless. Sends the rounding remainder to the treasury after every
/// funded member has claimed and fees/sponsor are settled, or the claim window ends.
pub fn handle_sweep_contest(ctx: Context<SettleContestFunds>) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    let c = &ctx.accounts.contest;
    require!(c.status == Status::Final && !c.swept, SledgeError::WrongState);
    require!(c.fees_collected && c.sponsor_refunded, SledgeError::FeesNotCollected);
    require!(
        c.members_claimed >= c.members_to_claim || now > c.finalized_at + CLAIM_WINDOW_SECS,
        SledgeError::SweepNotReady
    );
    let amount = ctx.accounts.vault.amount;
    let nonce = c.nonce.to_le_bytes();
    let seeds: &[&[u8]] = &[CONTEST_SEED, c.creator.as_ref(), &nonce, &[c.bump]];
    vault_transfer(
        &ctx.accounts.token_program,
        &ctx.accounts.vault,
        &ctx.accounts.treasury_token,
        &ctx.accounts.mint,
        ctx.accounts.contest.to_account_info(),
        &[seeds],
        amount,
    )?;
    let key = ctx.accounts.contest.key();
    ctx.accounts.contest.swept = true;
    emit!(Swept { account: key, amount });
    Ok(())
}
