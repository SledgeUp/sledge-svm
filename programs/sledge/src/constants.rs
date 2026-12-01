use anchor_lang::prelude::*;

#[constant]
pub const CONFIG_SEED: &[u8] = b"config";
#[constant]
pub const POOL_SEED: &[u8] = b"pool";
#[constant]
pub const POSITION_SEED: &[u8] = b"position";
#[constant]
pub const VAULT_SEED: &[u8] = b"vault";
#[constant]
pub const CONTEST_SEED: &[u8] = b"contest";
#[constant]
pub const ENTRY_SEED: &[u8] = b"entry";

/// Longest question stored on-chain (bytes).
pub const MAX_QUESTION_LEN: usize = 160;
/// Longest contest title or team label stored on-chain (bytes).
pub const MAX_TITLE_LEN: usize = 64;
pub const MAX_LABEL_LEN: usize = 32;
/// Longest single contest question (bytes).
pub const MAX_CONTEST_QUESTION_LEN: usize = 96;

/// Fee cap: 10% of the losing side (pools) or of entry fees (contests).
pub const MAX_FEE_BPS: u16 = 1_000;
/// Objection window bounds. Live micro-pools use short windows.
pub const MIN_OBJECTION_SECS: u32 = 30;
pub const MAX_OBJECTION_SECS: u32 = 7 * 24 * 3600;
/// The resolver must propose within this window after close, or anyone can void.
pub const MIN_RESOLVE_WINDOW_SECS: u32 = 60;
pub const MAX_RESOLVE_WINDOW_SECS: u32 = 14 * 24 * 3600;
/// After this long, unclaimed balances can be swept to the treasury.
pub const CLAIM_WINDOW_SECS: i64 = 30 * 24 * 3600;

/// Competitions: question count and team size.
pub const MIN_QUESTIONS: u8 = 2;
pub const MAX_QUESTIONS: u8 = 8;
pub const MAX_QUESTIONS_USIZE: usize = 8;
pub const MAX_TEAM: usize = 5;
