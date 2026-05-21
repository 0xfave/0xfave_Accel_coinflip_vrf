use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::{commit, delegate, ephemeral};
use ephemeral_rollups_sdk::cpi::DelegateConfig;
use ephemeral_rollups_sdk::ephem::commit_and_undelegate_accounts;
use ephemeral_vrf_sdk::anchor::vrf;
use ephemeral_vrf_sdk::instructions::{create_request_randomness_ix, RequestRandomnessParams};
use ephemeral_vrf_sdk::types::SerializableAccountMeta;

declare_id!("D74Ho1cWBHgZNpVG4FnBBA4JtjX4HFZ5QqqRXXVKA8gM");

pub const GAME_SEED: &[u8] = b"coinflip";
pub const HEADS: u8 = 0;
pub const TAILS: u8 = 1;

#[ephemeral]
#[program]
pub mod coin_flip_delegated {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let game = &mut ctx.accounts.game;
        game.player = ctx.accounts.payer.key();
        game.state = GameState::Idle;
        game.outcome = HEADS;
        game.bump = ctx.bumps.game;

        msg!("Delegated coin flip game created for {:?}", game.player);
        Ok(())
    }

    pub fn request_flip_delegated(
        ctx: Context<RequestFlipDelegatedCtx>,
        client_seed: u8,
    ) -> Result<()> {
        let game = &ctx.accounts.game;
        require!(game.state == GameState::Idle, GameError::WrongState);

        let game_key = game.key();
        let game_pubkey = game.key();
        let player = game.player;
        let caller_seed = build_caller_seed(game_key, client_seed);

        let ix = create_request_randomness_ix(RequestRandomnessParams {
            payer: ctx.accounts.payer.key(),
            oracle_queue: ctx.accounts.oracle_queue.key(),
            callback_program_id: ID,
            callback_discriminator: instruction::CallbackFlipDelegated::DISCRIMINATOR.to_vec(),
            accounts_metas: Some(vec![SerializableAccountMeta {
                pubkey: game_pubkey,
                is_signer: false,
                is_writable: true,
            }]),
            caller_seed,
            ..Default::default()
        });

        ctx.accounts
            .invoke_signed_vrf(&ctx.accounts.payer.to_account_info(), &ix)?;

        let game = &mut ctx.accounts.game;
        game.state = GameState::Requested;
        msg!("Delegated coin flip requested for {:?}", player);
        Ok(())
    }

    pub fn callback_flip_delegated(
        ctx: Context<CallbackFlipDelegated>,
        randomness: [u8; 32],
    ) -> Result<()> {
        let game = &mut ctx.accounts.game;
        require!(game.state == GameState::Requested, GameError::WrongState);

        game.outcome = randomness[0] % 2;
        game.state = GameState::Settled;

        msg!(
            "Delegated coin flip result for {:?}: {}",
            game.player,
            if game.outcome == HEADS {
                "HEADS"
            } else {
                "TAILS"
            }
        );
        Ok(())
    }

    /// Set specific validator based on ER, see MagicBlock local setup docs.
    pub fn delegate(ctx: Context<DelegateInput>) -> Result<()> {
        ctx.accounts.delegate_game(
            &ctx.accounts.user,
            &[GAME_SEED, &ctx.accounts.user.key().to_bytes().as_slice()],
            DelegateConfig {
                validator: ctx.remaining_accounts.first().map(|acc| acc.key()),
                ..Default::default()
            },
        )?;
        Ok(())
    }

    pub fn undelegate(ctx: Context<Undelegate>) -> Result<()> {
        commit_and_undelegate_accounts(
            &ctx.accounts.payer.to_account_info(),
            vec![&ctx.accounts.game.to_account_info()],
            &ctx.accounts.magic_context.to_account_info(),
            &ctx.accounts.magic_program.to_account_info(),
        )?;
        Ok(())
    }
}

fn build_caller_seed(game_key: Pubkey, client_seed: u8) -> [u8; 32] {
    let mut caller_seed = [0u8; 32];
    caller_seed[..31].copy_from_slice(&game_key.to_bytes()[..31]);
    caller_seed[31] = client_seed;
    caller_seed
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + Game::INIT_SPACE,
        seeds = [GAME_SEED, payer.key().to_bytes().as_slice()],
        bump
    )]
    pub game: Account<'info, Game>,
    pub system_program: Program<'info, System>,
}

#[vrf]
#[derive(Accounts)]
pub struct RequestFlipDelegatedCtx<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [GAME_SEED, payer.key().to_bytes().as_slice()],
        bump = game.bump
    )]
    pub game: Account<'info, Game>,
    /// CHECK: MagicBlock's ER VRF queue
    #[account(mut, address = ephemeral_vrf_sdk::consts::DEFAULT_EPHEMERAL_QUEUE)]
    pub oracle_queue: AccountInfo<'info>,
}

#[derive(Accounts)]
pub struct CallbackFlipDelegated<'info> {
    /// CHECK: Verified signer PDA from the VRF program
    #[account(address = ephemeral_vrf_sdk::consts::VRF_PROGRAM_IDENTITY)]
    pub vrf_program_identity: Signer<'info>,
    #[account(
        mut,
        seeds = [GAME_SEED, game.player.as_ref()],
        bump = game.bump
    )]
    pub game: Account<'info, Game>,
}

#[delegate]
#[derive(Accounts)]
pub struct DelegateInput<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        del,
        seeds = [GAME_SEED, user.key().to_bytes().as_slice()],
        bump
    )]
    pub game: Account<'info, Game>,
}

#[commit]
#[derive(Accounts)]
pub struct Undelegate<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [GAME_SEED, payer.key().to_bytes().as_slice()],
        bump = game.bump
    )]
    pub game: Account<'info, Game>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, InitSpace)]
pub enum GameState {
    Idle,
    Requested,
    Settled,
}

#[account]
#[derive(InitSpace)]
pub struct Game {
    pub player: Pubkey,
    pub state: GameState,
    pub outcome: u8,
    pub bump: u8,
}

#[error_code]
pub enum GameError {
    #[msg("Game is not in the expected state for this instruction")]
    WrongState,
}
