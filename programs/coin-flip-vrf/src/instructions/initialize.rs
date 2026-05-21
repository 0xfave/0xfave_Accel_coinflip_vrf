use crate::{constants::*, state::*};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + Game::INIT_SPACE,
        seeds = [GAME_SEED, payer.key().as_ref()],
        bump
    )]
    pub game: Account<'info, Game>,
    pub system_program: Program<'info, System>,
}

pub fn initialize_handler(ctx: Context<Initialize>) -> Result<()> {
    let game = &mut ctx.accounts.game;
    game.player = ctx.accounts.payer.key();
    game.state = GameState::Idle;
    game.outcome = HEADS; // placeholder until flip
    game.bump = ctx.bumps.game;

    msg!("Coin flip game created for {:?}", game.player);
    Ok(())
}
