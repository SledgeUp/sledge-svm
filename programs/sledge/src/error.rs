use anchor_lang::prelude::*;

#[error_code]
pub enum SledgeError {
    #[msg("The protocol is paused")]
    Paused,
    #[msg("Only the config admin can do this")]
    NotAdmin,
    #[msg("Only the arbiter can do this")]
    NotArbiter,
    #[msg("Only the resolver can do this")]
    NotResolver,
    #[msg("Only the creator can do this")]
    NotCreator,
    #[msg("Wrong stake mint")]
    WrongMint,
    #[msg("Question is empty or too long")]
    BadQuestion,
    #[msg("Close time must be in the future")]
    CloseInPast,
    #[msg("Fee is above the cap")]
    FeeTooHigh,
    #[msg("Share must be at most 10000 bps")]
    BadShare,
    #[msg("Stake limits are invalid")]
    BadStakeLimits,
    #[msg("Objection or resolve window is out of range")]
    BadWindow,
    #[msg("Side must be Yes or No")]
    BadSide,
    #[msg("Outcome must be Yes, No or Void")]
    BadOutcome,
    #[msg("Stake is below the minimum or above the maximum per entry")]
    StakeOutOfRange,
    #[msg("Entries are closed")]
    EntriesClosed,
    #[msg("Entries are still open")]
    StillOpen,
    #[msg("Wrong state for this action")]
    WrongState,
    #[msg("The objection window has passed")]
    ObjectionWindowOver,
    #[msg("The objection window is still running")]
    ObjectionWindowRunning,
    #[msg("Only a participant can object")]
    NotParticipant,
    #[msg("Already claimed")]
    AlreadyClaimed,
    #[msg("Nothing can be swept yet")]
    SweepNotReady,
    #[msg("Fees must be collected first")]
    FeesNotCollected,
    #[msg("Wrong owner account")]
    WrongOwner,
    #[msg("Wrong rent receiver")]
    WrongRentReceiver,
    #[msg("Wrong treasury account")]
    WrongTreasury,
    #[msg("Arithmetic overflow")]
    Overflow,
    #[msg("Contest needs 2 to 32 legs")]
    BadQuestionCount,
    #[msg("Team must have 1 to 5 distinct members")]
    BadTeam,
    #[msg("Team shares must add up to the entry fee")]
    BadShares,
    #[msg("Answers use bits beyond the question count")]
    BadAnswers,
    #[msg("Not a member of this entry")]
    NotMember,
    #[msg("Already funded")]
    AlreadyFunded,
    #[msg("All locked entries must be scored first")]
    ScoringIncomplete,
    #[msg("Entry already scored")]
    AlreadyScored,
    #[msg("Entry is not locked")]
    NotLocked,
    #[msg("Only the creator can sponsor")]
    NotSponsor,
    #[msg("Legs hash must be set")]
    BadLegsHash,
}
