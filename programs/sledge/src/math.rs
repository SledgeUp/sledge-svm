//! Pure settlement maths for Sledge pools and competitions.
//!
//! Ported from the pre-hackathon C0 reference (`c0_reference.py`, schema
//! `a-c0-economics-0.1`). Every amount is an integer in token minor units, every
//! division rounds down, and intermediates use u128 so nothing can overflow for
//! u64 inputs. The remainder of every split is left in the vault and swept to the
//! treasury as disclosed rounding.

pub const BPS: u64 = 10_000;

/// floor(a * b / c) without overflow. `c` must be non-zero.
#[inline]
pub fn mul_div_floor(a: u64, b: u64, c: u64) -> u64 {
    ((a as u128 * b as u128) / c as u128) as u64
}

/// Fee in basis points, rounded down.
#[inline]
pub fn bps_of(amount: u64, bps: u16) -> u64 {
    mul_div_floor(amount, bps as u64, BPS)
}

/// Why a pool or contest returns every stake instead of settling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefundReason {
    Void,
    OneSided,
    MinimumNotMet,
}

/// Decide whether a finalised pool refunds. `outcome_void` is the final result
/// being Void; people counts are distinct owners per side at close.
pub fn pool_refund_reason(outcome_void: bool, yes_people: u32, no_people: u32, min_people: u16) -> Option<RefundReason> {
    if outcome_void {
        return Some(RefundReason::Void);
    }
    let fewest = yes_people.min(no_people);
    if fewest == 0 {
        return Some(RefundReason::OneSided);
    }
    if fewest < min_people as u32 {
        return Some(RefundReason::MinimumNotMet);
    }
    None
}

/// Fee split for a settled pool: (total fee, creator share, platform share).
/// The fee is charged on the losing side only, so a winner never gets back less
/// than their stake.
pub fn pool_fees(lose_total: u64, fee_bps: u16, creator_share_bps: u16) -> (u64, u64, u64) {
    let fee = bps_of(lose_total, fee_bps);
    let creator = bps_of(fee, creator_share_bps);
    (fee, creator, fee - creator)
}

/// Gross payout for a winning position: stake + floor((L - fee) * stake / W).
pub fn winner_gross(stake: u64, win_total: u64, lose_total: u64, fee: u64) -> u64 {
    if win_total == 0 {
        return stake;
    }
    stake + mul_div_floor(lose_total - fee, stake, win_total)
}

/// Pre-close estimate for adding `stake` to `side_total`, against `other_total`.
/// Returns (estimated gross, estimated fee). Equal to the stake when the other
/// side is empty (refund if unchanged).
pub fn estimate_gross(stake: u64, side_total: u64, other_total: u64, fee_bps: u16) -> (u64, u64) {
    let win = side_total + stake;
    let fee = bps_of(other_total, fee_bps);
    if win == 0 {
        return (stake, fee);
    }
    (stake + mul_div_floor(other_total - fee, stake, win), fee)
}

/// floor(amount * weight / total). Remainders stay with the caller.
#[inline]
pub fn share_floor(amount: u64, weight: u64, total: u64) -> u64 {
    if total == 0 {
        return 0;
    }
    mul_div_floor(amount, weight, total)
}

/// Split `amount` by weights, each part rounded down; returns (parts, remainder).
pub fn split_floor(amount: u64, weights: &[u64]) -> (Vec<u64>, u64) {
    let total: u64 = weights.iter().sum();
    let parts: Vec<u64> = weights.iter().map(|w| share_floor(amount, *w, total)).collect();
    let paid: u64 = parts.iter().sum();
    (parts, amount - paid)
}

// ---------------------------------------------------------------------------
// Competitions
// ---------------------------------------------------------------------------

/// Bit mask with the low `n` bits set (up to 32 legs).
#[inline]
pub fn question_mask(n_questions: u8) -> u32 {
    if n_questions >= 32 {
        u32::MAX
    } else {
        (1u32 << n_questions) - 1
    }
}

/// Number of legs that count (not void).
#[inline]
pub fn valid_legs(n_questions: u8, results_void: u32) -> u8 {
    (question_mask(n_questions) & !results_void).count_ones() as u8
}

/// Score = correct answers over non-void questions. Bit i of `answers_yes` /
/// `results_yes` is 1 for Yes; bit i of `results_void` marks question i void.
pub fn contest_score(answers_yes: u32, results_yes: u32, results_void: u32, n_questions: u8) -> u8 {
    let valid = question_mask(n_questions) & !results_void;
    (!(answers_yes ^ results_yes) & valid).count_ones() as u8
}

/// Perfect-only contests pay nothing when the best entry missed a counted leg.
#[inline]
pub fn no_winner(perfect_only: bool, max_score: u8, n_questions: u8, results_void: u32) -> bool {
    perfect_only && max_score < valid_legs(n_questions, results_void)
}

/// Contest economics once results are final: (fee, creator fee, prize pot).
/// The fee applies to entry fees only; sponsor money is never charged.
pub fn contest_pot(entry_pot: u64, sponsor: u64, fee_bps: u16, creator_share_bps: u16) -> (u64, u64, u64) {
    let fee = bps_of(entry_pot, fee_bps);
    let creator = bps_of(fee, creator_share_bps);
    (fee, creator, entry_pot - fee + sponsor)
}

/// Whether a finalised contest is cancelled (everything refunded).
pub fn contest_cancel_reason(locked_entries: u32, min_entries: u16, results_void: u32, n_questions: u8) -> Option<RefundReason> {
    if locked_entries < min_entries as u32 {
        return Some(RefundReason::MinimumNotMet);
    }
    if question_mask(n_questions) & !results_void == 0 {
        return Some(RefundReason::Void);
    }
    None
}

/// Prize per tied winning entry (winner takes all, equal tie split).
#[inline]
pub fn prize_per_winner(prize_pot: u64, winners: u32) -> u64 {
    if winners == 0 {
        return 0;
    }
    prize_pot / winners as u64
}
