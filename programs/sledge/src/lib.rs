//! Sledge: pari-mutuel prediction pools and team competitions for cricket and
//! football friend groups.
//!
//! Pools have no house and no market maker: winners split the losing side pro
//! rata to stake, after a fee taken from the losing side only. Outcomes go
//! through a resolver proposal and an objection window; disputes go to the
//! arbiter. Every payout rounds down and the remainder is swept to the treasury.

pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod math;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("6r2eQFQed2DD9PzfgQ3cf5SUkQC5JS4tsfgLw1xkaQR3");

#[program]
pub mod sledge {
    use super::*;

    pub fn initialize_config(ctx: Context<InitializeConfig>, arbiter: Pubkey, treasury: Pubkey) -> Result<()> {
        instructions::config::handle_initialize_config(ctx, arbiter, treasury)
    }

    pub fn update_config(ctx: Context<UpdateConfig>, arbiter: Pubkey, treasury: Pubkey, paused: bool) -> Result<()> {
        instructions::config::handle_update_config(ctx, arbiter, treasury, paused)
    }

    pub fn create_pool(ctx: Context<CreatePool>, args: CreatePoolArgs) -> Result<()> {
        instructions::pool::handle_create_pool(ctx, args)
    }

    pub fn stake(ctx: Context<StakeOnPool>, side: u8, amount: u64) -> Result<()> {
        instructions::pool::handle_stake(ctx, side, amount)
    }

    pub fn propose_outcome(ctx: Context<ProposeOutcome>, outcome: Outcome) -> Result<()> {
        instructions::pool::handle_propose(ctx, outcome)
    }

    pub fn object(ctx: Context<ObjectToOutcome>) -> Result<()> {
        instructions::pool::handle_object(ctx)
    }

    pub fn arbitrate(ctx: Context<ArbitratePool>, outcome: Outcome) -> Result<()> {
        instructions::pool::handle_arbitrate(ctx, outcome)
    }

    pub fn finalize(ctx: Context<FinalizePool>) -> Result<()> {
        instructions::pool::handle_finalize(ctx)
    }

    pub fn claim(ctx: Context<ClaimPosition>) -> Result<()> {
        instructions::pool::handle_claim(ctx)
    }

    pub fn collect_fees(ctx: Context<CollectPoolFees>) -> Result<()> {
        instructions::pool::handle_collect_fees(ctx)
    }

    pub fn sweep(ctx: Context<SweepPool>) -> Result<()> {
        instructions::pool::handle_sweep(ctx)
    }

    pub fn create_contest(ctx: Context<CreateContest>, args: CreateContestArgs) -> Result<()> {
        instructions::contest::handle_create_contest(ctx, args)
    }

    pub fn sponsor_contest(ctx: Context<SponsorContest>, amount: u64) -> Result<()> {
        instructions::contest::handle_sponsor(ctx, amount)
    }

    pub fn create_entry(
        ctx: Context<CreateEntry>,
        label: String,
        answers_yes: u32,
        members: Vec<Pubkey>,
        shares: Vec<u64>,
    ) -> Result<()> {
        instructions::contest::handle_create_entry(ctx, label, answers_yes, members, shares)
    }

    pub fn fund_entry(ctx: Context<FundEntry>) -> Result<()> {
        instructions::contest::handle_fund_entry(ctx)
    }

    pub fn propose_results(ctx: Context<ProposeResults>, yes: u32, void: u32) -> Result<()> {
        instructions::contest::handle_propose_results(ctx, yes, void)
    }

    pub fn object_results(ctx: Context<ObjectToResults>) -> Result<()> {
        instructions::contest::handle_object_results(ctx)
    }

    pub fn arbitrate_contest(ctx: Context<ArbitrateContest>, yes: u32, void: u32) -> Result<()> {
        instructions::contest::handle_arbitrate_contest(ctx, yes, void)
    }

    pub fn finalize_contest(ctx: Context<FinalizeContest>) -> Result<()> {
        instructions::contest::handle_finalize_contest(ctx)
    }

    pub fn score_entry(ctx: Context<ScoreEntry>) -> Result<()> {
        instructions::contest::handle_score_entry(ctx)
    }

    pub fn claim_member(ctx: Context<ClaimMember>) -> Result<()> {
        instructions::contest::handle_claim_member(ctx)
    }

    pub fn collect_contest_fees(ctx: Context<SettleContestFunds>) -> Result<()> {
        instructions::contest::handle_collect_contest_fees(ctx)
    }

    pub fn sweep_contest(ctx: Context<SettleContestFunds>) -> Result<()> {
        instructions::contest::handle_sweep_contest(ctx)
    }
}
