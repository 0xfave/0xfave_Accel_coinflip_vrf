use crate::{constants::*, error::*, state::*};
use anchor_lang::prelude::*;
use ephemeral_vrf_sdk::{
    anchor::vrf,
    consts::DEFAULT_QUEUE,
    instructions::{create_request_randomness_ix, RequestRandomnessParams},
    types::SerializableAccountMeta,
};

#[vrf]
#[derive(Accounts)]
pub struct RequestFlip<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [GAME_SEED, payer.key().as_ref()],
        bump = game.bump
    )]
    pub game: Account<'info, Game>,
    /// CHECK: MagicBlock's Oracle Queue
    #[account(
        mut,
        address = DEFAULT_QUEUE
    )]
    pub oracle_queue: AccountInfo<'info>,
}

fn ensure_game_idle(game: &Game) -> Result<()> {
    require!(game.state == GameState::Idle, GameError::WrongState);
    Ok(())
}

fn build_caller_seed(game_key: Pubkey, client_seed: u8) -> [u8; 32] {
    let mut caller_seed = [0u8; 32];
    caller_seed[..31].copy_from_slice(&game_key.to_bytes()[..31]);
    caller_seed[31] = client_seed;
    caller_seed
}

pub fn request_flip_handler(ctx: Context<RequestFlip>, client_seed: u8) -> Result<()> {
    let game = &ctx.accounts.game;
    ensure_game_idle(game)?;

    // Mix: game PDA bytes (deterrministic per player) + 1 byte from user
    // This prevents the user controlling the full seed (grinding)
    let game_key = game.key();
    let game_pubkey = game.key();
    let player = game.player;
    let caller_seed = build_caller_seed(game_key, client_seed);

    let ix = create_request_randomness_ix(RequestRandomnessParams {
        payer: ctx.accounts.payer.key(),
        oracle_queue: ctx.accounts.oracle_queue.key(),
        callback_program_id: crate::ID,
        callback_discriminator: crate::instruction::CallbackFlip::DISCRIMINATOR.to_vec(),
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
    msg!("Coin Flip requested for {:?}", player);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_with_state(state: GameState) -> Game {
        Game {
            player: Pubkey::new_unique(),
            state,
            outcome: HEADS,
            bump: 255,
        }
    }

    #[test]
    fn caller_seed_uses_game_key_prefix_and_client_seed_suffix() {
        let game_key = Pubkey::new_from_array([9u8; 32]);
        let caller_seed = build_caller_seed(game_key, 42);

        assert_eq!(&caller_seed[..31], &[9u8; 31]);
        assert_eq!(caller_seed[31], 42);
    }

    #[test]
    fn ensure_game_idle_accepts_idle_games() {
        let game = game_with_state(GameState::Idle);
        assert!(ensure_game_idle(&game).is_ok());
    }

    #[test]
    fn ensure_game_idle_rejects_non_idle_games() {
        let game = game_with_state(GameState::Requested);
        let err = ensure_game_idle(&game).expect_err("non-idle game should fail");
        assert_eq!(err, GameError::WrongState.into());
    }
}
