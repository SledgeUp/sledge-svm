use anchor_lang::prelude::*;

use crate::state::{Outcome, PoolKind, Settlement, Side};

#[event]
pub struct PoolCreated {
    pub pool: Pubkey,
    pub creator: Pubkey,
    pub resolver: Pubkey,
    pub kind: PoolKind,
    pub close_at: i64,
    pub group_id: [u8; 16],
}

#[event]
pub struct Staked {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub side: Side,
    pub amount: u64,
    pub yes_total: u64,
    pub no_total: u64,
}

#[event]
pub struct OutcomeProposed {
    pub pool: Pubkey,
    pub outcome: Outcome,
    pub objection_ends: i64,
}

#[event]
pub struct Objected {
    pub pool: Pubkey,
    pub by: Pubkey,
}

#[event]
pub struct PoolFinalized {
    pub pool: Pubkey,
    pub outcome: Outcome,
    pub settlement: Settlement,
    pub fee: u64,
}

#[event]
pub struct Claimed {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub side: Side,
    pub stake: u64,
    pub gross: u64,
}

#[event]
pub struct Swept {
    pub account: Pubkey,
    pub amount: u64,
}

#[event]
pub struct ContestCreated {
    pub contest: Pubkey,
    pub creator: Pubkey,
    pub entry_fee: u64,
    pub close_at: i64,
    pub n_questions: u8,
    pub perfect_only: bool,
}

#[event]
pub struct EntryLocked {
    pub contest: Pubkey,
    pub entry: Pubkey,
    pub lock_seq: u32,
}

#[event]
pub struct ContestFinalized {
    pub contest: Pubkey,
    pub results_yes: u32,
    pub results_void: u32,
    pub cancelled: bool,
}

/// Emitted when the last locked entry is scored. `no_winner` means a
/// perfect-only contest had no perfect entry and refunds everyone.
#[event]
pub struct ContestScored {
    pub contest: Pubkey,
    pub max_score: u8,
    pub winners: u32,
    pub no_winner: bool,
}

#[event]
pub struct MemberPaid {
    pub contest: Pubkey,
    pub entry: Pubkey,
    pub member: Pubkey,
    pub gross: u64,
}
