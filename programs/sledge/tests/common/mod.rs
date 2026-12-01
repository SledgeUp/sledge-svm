#![allow(dead_code)]
//! LiteSVM harness: loads the built `sledge.so`, a 6-decimal test-USDC mint,
//! a relayer that pays every fee and rent (the gasless path), and helpers.

use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{instruction::Instruction, program_option::COption, program_pack::Pack},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    anchor_spl::{associated_token::get_associated_token_address, token::spl_token},
    litesvm::LiteSVM,
    solana_account::Account,
    solana_clock::Clock,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
    sledge::{accounts as acc, instruction as ix, state::*, CreateContestArgs, CreatePoolArgs},
};

pub const USDC: u64 = 1_000_000;

pub fn system_id() -> Pubkey {
    anchor_lang::solana_program::system_program::ID
}

pub struct Env {
    pub svm: LiteSVM,
    pub relayer: Keypair,
    pub admin: Keypair,
    pub arbiter: Keypair,
    pub treasury: Keypair,
    pub mint: Pubkey,
    pub config: Pubkey,
}

impl Env {
    pub fn new() -> Self {
        let mut svm = LiteSVM::new();
        let bytes = include_bytes!(concat!(env!("CARGO_TARGET_TMPDIR"), "/../deploy/sledge.so"));
        svm.add_program(sledge::id(), bytes).unwrap();
        let relayer = Keypair::new();
        let admin = Keypair::new();
        svm.airdrop(&relayer.pubkey(), 100_000_000_000).unwrap();
        svm.airdrop(&admin.pubkey(), 10_000_000_000).unwrap();

        let mint = Pubkey::new_unique();
        let mut data = vec![0u8; spl_token::state::Mint::LEN];
        spl_token::state::Mint {
            mint_authority: COption::Some(admin.pubkey()),
            supply: 0,
            decimals: 6,
            is_initialized: true,
            freeze_authority: COption::None,
        }
        .pack_into_slice(&mut data);
        svm.set_account(
            mint,
            Account { lamports: 1_000_000_000, data, owner: spl_token::ID, executable: false, rent_epoch: 0 },
        )
        .unwrap();

        let config = Pubkey::find_program_address(&[sledge::CONFIG_SEED], &sledge::id()).0;
        let mut env = Env {
            svm,
            relayer,
            admin,
            arbiter: Keypair::new(),
            treasury: Keypair::new(),
            mint,
            config,
        };
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::InitializeConfig { arbiter: env.arbiter.pubkey(), treasury: env.treasury.pubkey() }.data(),
            acc::InitializeConfig { admin: env.admin.pubkey(), config, mint, system_program: system_id() }
                .to_account_metas(None),
        );
        let admin = env.admin.insecure_clone();
        env.send_as(&admin, &[i], &[]).unwrap();
        env
    }

    /// Send with the relayer paying fees (gasless for every other signer).
    pub fn send(&mut self, ixs: &[Instruction], signers: &[&Keypair]) -> Result<(), String> {
        let relayer = self.relayer.insecure_clone();
        self.send_as(&relayer, ixs, signers)
    }

    pub fn send_as(&mut self, fee_payer: &Keypair, ixs: &[Instruction], signers: &[&Keypair]) -> Result<(), String> {
        let blockhash = self.svm.latest_blockhash();
        let msg = Message::new_with_blockhash(ixs, Some(&fee_payer.pubkey()), &blockhash);
        let mut all: Vec<&Keypair> = vec![fee_payer];
        for s in signers {
            if s.pubkey() != fee_payer.pubkey() {
                all.push(s);
            }
        }
        let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &all).map_err(|e| e.to_string())?;
        let res = self.svm.send_transaction(tx);
        self.svm.expire_blockhash();
        res.map(|_| ()).map_err(|e| format!("{:?}", e.err) + &e.meta.logs.join("\n"))
    }

    pub fn now(&self) -> i64 {
        self.svm.get_sysvar::<Clock>().unix_timestamp
    }

    pub fn warp(&mut self, secs: i64) {
        let mut c = self.svm.get_sysvar::<Clock>();
        c.unix_timestamp += secs;
        c.slot += 1;
        self.svm.set_sysvar(&c);
    }

    pub fn ata(&self, owner: &Pubkey) -> Pubkey {
        get_associated_token_address(owner, &self.mint)
    }

    /// Give `owner` an ATA holding `amount` test USDC (a faucet stand-in).
    pub fn fund(&mut self, owner: &Pubkey, amount: u64) -> Pubkey {
        let ata = self.ata(owner);
        let mut data = vec![0u8; spl_token::state::Account::LEN];
        spl_token::state::Account {
            mint: self.mint,
            owner: *owner,
            amount,
            delegate: COption::None,
            state: spl_token::state::AccountState::Initialized,
            is_native: COption::None,
            delegated_amount: 0,
            close_authority: COption::None,
        }
        .pack_into_slice(&mut data);
        self.svm
            .set_account(ata, Account { lamports: 2_039_280, data, owner: spl_token::ID, executable: false, rent_epoch: 0 })
            .unwrap();
        ata
    }

    pub fn balance(&self, token_account: &Pubkey) -> u64 {
        match self.svm.get_account(token_account) {
            Some(a) if !a.data.is_empty() => spl_token::state::Account::unpack(&a.data).unwrap().amount,
            _ => 0,
        }
    }

    pub fn exists(&self, key: &Pubkey) -> bool {
        self.svm.get_account(key).map(|a| a.lamports > 0).unwrap_or(false)
    }

    pub fn load<T: AccountDeserialize>(&self, key: &Pubkey) -> T {
        let a = self.svm.get_account(key).expect("account");
        T::try_deserialize(&mut a.data.as_slice()).unwrap()
    }

    // ---------------------------------------------------------------- pools

    pub fn pool_pda(creator: &Pubkey, nonce: u64) -> Pubkey {
        Pubkey::find_program_address(&[sledge::POOL_SEED, creator.as_ref(), &nonce.to_le_bytes()], &sledge::id()).0
    }
    pub fn vault_pda(owner_account: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[sledge::VAULT_SEED, owner_account.as_ref()], &sledge::id()).0
    }
    pub fn position_pda(pool: &Pubkey, owner: &Pubkey, side: u8) -> Pubkey {
        Pubkey::find_program_address(&[sledge::POSITION_SEED, pool.as_ref(), owner.as_ref(), &[side]], &sledge::id()).0
    }

    pub fn pool_args(&self, nonce: u64, resolver: Pubkey, close_in: i64) -> CreatePoolArgs {
        CreatePoolArgs {
            nonce,
            kind: PoolKind::Standard,
            question: "Will Kohli score 50+ today?".to_string(),
            group_id: [7u8; 16],
            match_id: 42,
            close_at: self.now() + close_in,
            objection_secs: 600,
            resolve_window_secs: 86_400,
            fee_bps: 0,
            creator_share_bps: 0,
            min_stake: USDC,
            max_stake: 100 * USDC,
            min_people_per_side: 1,
            resolver,
        }
    }

    pub fn create_pool(&mut self, creator: &Keypair, args: CreatePoolArgs) -> Result<Pubkey, String> {
        let pool = Self::pool_pda(&creator.pubkey(), args.nonce);
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::CreatePool { args }.data(),
            acc::CreatePool {
                payer: self.relayer.pubkey(),
                creator: creator.pubkey(),
                config: self.config,
                pool,
                vault: Self::vault_pda(&pool),
                mint: self.mint,
                token_program: spl_token::ID,
                system_program: system_id(),
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[creator]).map(|_| pool)
    }

    pub fn stake(&mut self, pool: &Pubkey, owner: &Keypair, side: u8, amount: u64) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::Stake { side, amount }.data(),
            acc::StakeOnPool {
                payer: self.relayer.pubkey(),
                owner: owner.pubkey(),
                config: self.config,
                pool: *pool,
                position: Self::position_pda(pool, &owner.pubkey(), side),
                owner_token: self.ata(&owner.pubkey()),
                vault: Self::vault_pda(pool),
                mint: self.mint,
                token_program: spl_token::ID,
                system_program: system_id(),
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[owner])
    }

    pub fn propose(&mut self, pool: &Pubkey, resolver: &Keypair, outcome: Outcome) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::ProposeOutcome { outcome }.data(),
            acc::ProposeOutcome { resolver: resolver.pubkey(), pool: *pool }.to_account_metas(None),
        );
        self.send(&[i], &[resolver])
    }

    pub fn object(&mut self, pool: &Pubkey, objector: &Keypair, side: u8) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::Object {}.data(),
            acc::ObjectToOutcome {
                objector: objector.pubkey(),
                pool: *pool,
                position: Self::position_pda(pool, &objector.pubkey(), side),
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[objector])
    }

    pub fn arbitrate(&mut self, pool: &Pubkey, outcome: Outcome) -> Result<(), String> {
        let arbiter = self.arbiter.insecure_clone();
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::Arbitrate { outcome }.data(),
            acc::ArbitratePool { arbiter: arbiter.pubkey(), config: self.config, pool: *pool }.to_account_metas(None),
        );
        self.send(&[i], &[&arbiter])
    }

    pub fn finalize(&mut self, pool: &Pubkey) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::Finalize {}.data(),
            acc::FinalizePool { pool: *pool }.to_account_metas(None),
        );
        self.send(&[i], &[])
    }

    pub fn claim(&mut self, pool: &Pubkey, owner: &Pubkey, side: u8) -> Result<(), String> {
        let position = Self::position_pda(pool, owner, side);
        // A closed position (already claimed) must be rejected by the program itself.
        let rent_receiver =
            if self.exists(&position) { self.load::<Position>(&position).rent_payer } else { self.relayer.pubkey() };
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::Claim {}.data(),
            acc::ClaimPosition {
                payer: self.relayer.pubkey(),
                owner: *owner,
                config: self.config,
                pool: *pool,
                position,
                rent_receiver,
                owner_token: self.ata(owner),
                vault: Self::vault_pda(pool),
                mint: self.mint,
                token_program: spl_token::ID,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: system_id(),
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[])
    }

    pub fn collect_fees(&mut self, pool: &Pubkey, creator: &Pubkey) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::CollectFees {}.data(),
            acc::CollectPoolFees {
                payer: self.relayer.pubkey(),
                config: self.config,
                pool: *pool,
                vault: Self::vault_pda(pool),
                creator: *creator,
                creator_token: self.ata(creator),
                treasury: self.treasury.pubkey(),
                treasury_token: self.ata(&self.treasury.pubkey()),
                mint: self.mint,
                token_program: spl_token::ID,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: system_id(),
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[])
    }

    pub fn sweep(&mut self, pool: &Pubkey) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::Sweep {}.data(),
            acc::SweepPool {
                payer: self.relayer.pubkey(),
                config: self.config,
                pool: *pool,
                vault: Self::vault_pda(pool),
                treasury: self.treasury.pubkey(),
                treasury_token: self.ata(&self.treasury.pubkey()),
                mint: self.mint,
                token_program: spl_token::ID,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: system_id(),
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[])
    }

    // ------------------------------------------------------------- contests

    pub fn contest_pda(creator: &Pubkey, nonce: u64) -> Pubkey {
        Pubkey::find_program_address(&[sledge::CONTEST_SEED, creator.as_ref(), &nonce.to_le_bytes()], &sledge::id()).0
    }
    pub fn entry_pda(contest: &Pubkey, leader: &Pubkey) -> Pubkey {
        Pubkey::find_program_address(&[sledge::ENTRY_SEED, contest.as_ref(), leader.as_ref()], &sledge::id()).0
    }

    pub fn contest_args(&self, nonce: u64, resolver: Pubkey, entry_fee: u64, min_entries: u16) -> CreateContestArgs {
        CreateContestArgs {
            nonce,
            title: "Weekend XI".to_string(),
            // Off-chain legs: "India win?", "Kohli 50+?", "Over 300 total?".
            legs_hash: [0xAB; 32],
            n_questions: 3,
            group_id: [9u8; 16],
            entry_fee,
            fee_bps: 0,
            creator_share_bps: 0,
            min_entries,
            max_team: 5,
            perfect_only: false,
            close_at: self.now() + 3600,
            objection_secs: 600,
            resolve_window_secs: 86_400,
            resolver,
        }
    }

    pub fn create_contest(&mut self, creator: &Keypair, args: CreateContestArgs) -> Result<Pubkey, String> {
        let contest = Self::contest_pda(&creator.pubkey(), args.nonce);
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::CreateContest { args }.data(),
            acc::CreateContest {
                payer: self.relayer.pubkey(),
                creator: creator.pubkey(),
                config: self.config,
                contest,
                vault: Self::vault_pda(&contest),
                mint: self.mint,
                token_program: spl_token::ID,
                system_program: system_id(),
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[creator]).map(|_| contest)
    }

    pub fn sponsor(&mut self, contest: &Pubkey, creator: &Keypair, amount: u64) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::SponsorContest { amount }.data(),
            acc::SponsorContest {
                creator: creator.pubkey(),
                config: self.config,
                contest: *contest,
                creator_token: self.ata(&creator.pubkey()),
                vault: Self::vault_pda(contest),
                mint: self.mint,
                token_program: spl_token::ID,
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[creator])
    }

    pub fn create_entry(
        &mut self,
        contest: &Pubkey,
        leader: &Keypair,
        label: &str,
        answers_yes: u32,
        members: Vec<Pubkey>,
        shares: Vec<u64>,
    ) -> Result<Pubkey, String> {
        let entry = Self::entry_pda(contest, &leader.pubkey());
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::CreateEntry { label: label.to_string(), answers_yes, members, shares }.data(),
            acc::CreateEntry {
                payer: self.relayer.pubkey(),
                leader: leader.pubkey(),
                contest: *contest,
                entry,
                system_program: system_id(),
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[leader]).map(|_| entry)
    }

    pub fn fund_entry(&mut self, contest: &Pubkey, entry: &Pubkey, member: &Keypair) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::FundEntry {}.data(),
            acc::FundEntry {
                member: member.pubkey(),
                config: self.config,
                contest: *contest,
                entry: *entry,
                member_token: Some(self.ata(&member.pubkey())).filter(|a| self.exists(a)),
                vault: Self::vault_pda(contest),
                mint: self.mint,
                token_program: spl_token::ID,
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[member])
    }

    pub fn propose_results(&mut self, contest: &Pubkey, resolver: &Keypair, yes: u32, void: u32) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::ProposeResults { yes, void }.data(),
            acc::ProposeResults { resolver: resolver.pubkey(), contest: *contest }.to_account_metas(None),
        );
        self.send(&[i], &[resolver])
    }

    pub fn object_results(&mut self, contest: &Pubkey, entry: &Pubkey, objector: &Keypair) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::ObjectResults {}.data(),
            acc::ObjectToResults { objector: objector.pubkey(), contest: *contest, entry: *entry }.to_account_metas(None),
        );
        self.send(&[i], &[objector])
    }

    pub fn arbitrate_contest(&mut self, contest: &Pubkey, yes: u32, void: u32) -> Result<(), String> {
        let arbiter = self.arbiter.insecure_clone();
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::ArbitrateContest { yes, void }.data(),
            acc::ArbitrateContest { arbiter: arbiter.pubkey(), config: self.config, contest: *contest }.to_account_metas(None),
        );
        self.send(&[i], &[&arbiter])
    }

    /// Wire size of the gasless create_contest transaction (relayer pays, creator signs).
    pub fn create_contest_tx_size(&self, creator: &Keypair, args: CreateContestArgs) -> usize {
        let contest = Self::contest_pda(&creator.pubkey(), args.nonce);
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::CreateContest { args }.data(),
            acc::CreateContest {
                payer: self.relayer.pubkey(),
                creator: creator.pubkey(),
                config: self.config,
                contest,
                vault: Self::vault_pda(&contest),
                mint: self.mint,
                token_program: spl_token::ID,
                system_program: system_id(),
            }
            .to_account_metas(None),
        );
        let msg = Message::new_with_blockhash(&[i], Some(&self.relayer.pubkey()), &self.svm.latest_blockhash());
        let signatures = msg.header.num_required_signatures as usize;
        1 + 64 * signatures + VersionedMessage::Legacy(msg).serialize().len()
    }

    pub fn finalize_contest(&mut self, contest: &Pubkey) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::FinalizeContest {}.data(),
            acc::FinalizeContest { contest: *contest }.to_account_metas(None),
        );
        self.send(&[i], &[])
    }

    pub fn score(&mut self, contest: &Pubkey, entry: &Pubkey) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::ScoreEntry {}.data(),
            acc::ScoreEntry { contest: *contest, entry: *entry }.to_account_metas(None),
        );
        self.send(&[i], &[])
    }

    pub fn claim_member(&mut self, contest: &Pubkey, entry: &Pubkey, member: &Pubkey) -> Result<(), String> {
        let i = Instruction::new_with_bytes(
            sledge::id(),
            &ix::ClaimMember {}.data(),
            acc::ClaimMember {
                payer: self.relayer.pubkey(),
                member: *member,
                config: self.config,
                contest: *contest,
                entry: *entry,
                member_token: self.ata(member),
                vault: Self::vault_pda(contest),
                mint: self.mint,
                token_program: spl_token::ID,
                associated_token_program: anchor_spl::associated_token::ID,
                system_program: system_id(),
            }
            .to_account_metas(None),
        );
        self.send(&[i], &[])
    }

    fn contest_funds_accounts(&self, contest: &Pubkey) -> Vec<anchor_lang::solana_program::instruction::AccountMeta> {
        let c: Contest = self.load(contest);
        acc::SettleContestFunds {
            payer: self.relayer.pubkey(),
            config: self.config,
            contest: *contest,
            vault: Self::vault_pda(contest),
            creator: c.creator,
            creator_token: self.ata(&c.creator),
            treasury: self.treasury.pubkey(),
            treasury_token: self.ata(&self.treasury.pubkey()),
            mint: self.mint,
            token_program: spl_token::ID,
            associated_token_program: anchor_spl::associated_token::ID,
            system_program: system_id(),
        }
        .to_account_metas(None)
    }

    pub fn collect_contest_fees(&mut self, contest: &Pubkey) -> Result<(), String> {
        let i = Instruction::new_with_bytes(sledge::id(), &ix::CollectContestFees {}.data(), self.contest_funds_accounts(contest));
        self.send(&[i], &[])
    }

    pub fn sweep_contest(&mut self, contest: &Pubkey) -> Result<(), String> {
        let i = Instruction::new_with_bytes(sledge::id(), &ix::SweepContest {}.data(), self.contest_funds_accounts(contest));
        self.send(&[i], &[])
    }
}

pub fn users(n: usize) -> Vec<Keypair> {
    (0..n).map(|_| Keypair::new()).collect()
}
