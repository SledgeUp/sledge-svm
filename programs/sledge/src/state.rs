use anchor_lang::prelude::*;

use crate::constants::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum Side {
    Yes,
    No,
}

impl Side {
    pub fn from_u8(v: u8) -> Option<Side> {
        match v {
            0 => Some(Side::Yes),
            1 => Some(Side::No),
            _ => None,
        }
    }
    pub fn as_u8(self) -> u8 {
        match self {
            Side::Yes => 0,
            Side::No => 1,
        }
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum Outcome {
    Pending,
    Yes,
    No,
    Void,
}

impl Outcome {
    pub fn side(self) -> Option<Side> {
        match self {
            Outcome::Yes => Some(Side::Yes),
            Outcome::No => Some(Side::No),
            _ => None,
        }
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum Status {
    /// Taking entries until `close_at`, then waiting for the resolver.
    Open,
    /// Resolver proposed an outcome; the objection window is running.
    Proposed,
    /// A participant objected; the arbiter decides.
    Disputed,
    /// Outcome is final; claims are open.
    Final,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum Settlement {
    Pending,
    Settled,
    RefundVoid,
    RefundOneSided,
    RefundMinimumNotMet,
}

impl Settlement {
    pub fn is_refund(self) -> bool {
        matches!(self, Settlement::RefundVoid | Settlement::RefundOneSided | Settlement::RefundMinimumNotMet)
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug, InitSpace)]
pub enum PoolKind {
    /// Created by a person; resolved by the creator or a named resolver.
    Standard,
    /// Short in-match pool spawned and resolved by the keeper from live data.
    Live,
}

#[account]
#[derive(InitSpace)]
pub struct Config {
    pub admin: Pubkey,
    pub arbiter: Pubkey,
    /// Wallet that owns the treasury token account (fees and rounding).
    pub treasury: Pubkey,
    /// The only accepted stake mint (test USDC on devnet).
    pub mint: Pubkey,
    pub paused: bool,
    pub pools_created: u64,
    pub contests_created: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub creator: Pubkey,
    pub resolver: Pubkey,
    pub nonce: u64,
    pub kind: PoolKind,
    #[max_len(MAX_QUESTION_LEN)]
    pub question: String,
    /// Off-chain group this pool belongs to (all zero = public).
    pub group_id: [u8; 16],
    /// External match reference (0 = none).
    pub match_id: u64,
    pub created_at: i64,
    pub close_at: i64,
    pub objection_secs: u32,
    /// After this time, an Open pool with no proposal can be voided by anyone.
    pub resolve_by: i64,
    pub fee_bps: u16,
    pub creator_share_bps: u16,
    pub min_stake: u64,
    pub max_stake: u64,
    pub min_people_per_side: u16,
    pub yes_total: u64,
    pub no_total: u64,
    pub yes_people: u32,
    pub no_people: u32,
    pub status: Status,
    pub proposed: Outcome,
    pub proposed_at: i64,
    pub outcome: Outcome,
    pub settlement: Settlement,
    pub finalized_at: i64,
    pub fee: u64,
    pub creator_fee: u64,
    pub fees_collected: bool,
    pub claimed_people: u32,
    pub winners_claimed: u32,
    pub paid_out: u64,
    pub swept: bool,
    pub bump: u8,
    pub vault_bump: u8,
}

impl Pool {
    pub fn total(&self) -> u64 {
        self.yes_total + self.no_total
    }
    pub fn side_total(&self, side: Side) -> u64 {
        match side {
            Side::Yes => self.yes_total,
            Side::No => self.no_total,
        }
    }
    pub fn side_people(&self, side: Side) -> u32 {
        match side {
            Side::Yes => self.yes_people,
            Side::No => self.no_people,
        }
    }
}

/// One owner's aggregated stake on one side of one pool.
#[account]
#[derive(InitSpace)]
pub struct Position {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub side: Side,
    pub stake: u64,
    pub entries: u16,
    /// Who paid the account rent; refunded when the position closes on claim.
    pub rent_payer: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Contest {
    pub creator: Pubkey,
    pub resolver: Pubkey,
    pub nonce: u64,
    #[max_len(MAX_TITLE_LEN)]
    pub title: String,
    /// SHA-256 of the canonical leg list (text lives off-chain). Commits the
    /// legs so they cannot change after anyone stakes.
    pub legs_hash: [u8; 32],
    pub n_questions: u8,
    pub group_id: [u8; 16],
    pub entry_fee: u64,
    pub sponsor_total: u64,
    pub fee_bps: u16,
    pub creator_share_bps: u16,
    pub min_entries: u16,
    pub max_team: u8,
    /// Parlay rule: only entries correct on every non-void leg win; if none
    /// is, every stake is refunded. Otherwise the best score wins.
    pub perfect_only: bool,
    pub created_at: i64,
    pub close_at: i64,
    pub objection_secs: u32,
    pub resolve_by: i64,
    pub status: Status,
    pub proposed_yes: u32,
    pub proposed_void: u32,
    pub proposed_at: i64,
    pub results_yes: u32,
    pub results_void: u32,
    pub cancelled: bool,
    /// Set with `cancelled` when a perfect-only contest has no perfect entry.
    pub no_winner: bool,
    pub finalized_at: i64,
    pub entries_created: u32,
    pub locked_entries: u32,
    pub scored_entries: u32,
    pub max_score: u8,
    pub winners: u32,
    pub entry_pot: u64,
    pub fee: u64,
    pub creator_fee: u64,
    pub fees_collected: bool,
    pub sponsor_refunded: bool,
    pub members_to_claim: u32,
    pub members_claimed: u32,
    pub paid_out: u64,
    pub swept: bool,
    pub bump: u8,
    pub vault_bump: u8,
}

impl Contest {
    pub fn prize_pot(&self) -> u64 {
        self.entry_pot - self.fee + self.sponsor_total
    }
}

/// A team (or solo) entry. Members fund their own share; the entry locks only
/// when every member has funded before close. Funding is each member's consent
/// to the answers, which are fixed when the entry is created.
#[account]
#[derive(InitSpace)]
pub struct Entry {
    pub contest: Pubkey,
    pub leader: Pubkey,
    #[max_len(MAX_LABEL_LEN)]
    pub label: String,
    pub answers_yes: u32,
    pub n_members: u8,
    pub members: [Pubkey; MAX_TEAM],
    pub shares: [u64; MAX_TEAM],
    pub funded_mask: u8,
    pub claimed_mask: u8,
    pub locked: bool,
    pub lock_seq: u32,
    pub scored: bool,
    pub score: u8,
    pub bump: u8,
}

impl Entry {
    pub fn member_index(&self, key: &Pubkey) -> Option<usize> {
        self.members[..self.n_members as usize].iter().position(|m| m == key)
    }
    pub fn all_funded(&self) -> bool {
        let full = ((1u16 << self.n_members) - 1) as u8;
        self.funded_mask & full == full
    }
    /// Owner weights frozen at lock: contributions, or equal for a free entry.
    pub fn weights(&self) -> ([u64; MAX_TEAM], u64) {
        let n = self.n_members as usize;
        let total: u64 = self.shares[..n].iter().sum();
        let mut w = [0u64; MAX_TEAM];
        if total == 0 {
            for x in w.iter_mut().take(n) {
                *x = 1;
            }
            (w, n as u64)
        } else {
            w[..n].copy_from_slice(&self.shares[..n]);
            (w, total)
        }
    }
}
