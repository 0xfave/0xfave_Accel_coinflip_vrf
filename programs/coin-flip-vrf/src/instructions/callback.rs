use crate::{constants::*, error::*, state::*};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct CallbackFlip<'info> {
    /// PDA Signer = only MagicBlock VRF can invoke this
    #[account(
        address = ephemeral_vrf_sdk::consts::VRF_PROGRAM_IDENTITY
    )]
    pub vrf_program_identity: Signer<'info>,
    #[account(
        mut,
        seeds = [GAME_SEED, game.player.as_ref()],
        bump = game.bump
    )]
    pub game: Account<'info, Game>,
}

pub fn callback_handler(ctx: Context<CallbackFlip>, randomness: [u8; 32]) -> Result<()> {
    let game = &mut ctx.accounts.game;
    require!(game.state == GameState::Requested, GameError::WrongState);

    game.outcome = randomness[0] % 2; // 0 = HEADS, 1 = TAILS
    game.state = GameState::Settled;

    msg!(
        "Coin flip result for {:?}: {}",
        game.player,
        if game.outcome == HEADS {
            "HEADS"
        } else {
            "TAILS"
        }
    );
    Ok(())
}
