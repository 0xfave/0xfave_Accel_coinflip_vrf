pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("8fqdJp22cvMuX3DiBCsuDtKoNJBr2wyskXedYC14sFVU");

#[program]
pub mod coin_flip_vrf {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize::initialize_handler(ctx)
    }

    pub fn request_flip(ctx: Context<RequestFlip>, client_seed: u8) -> Result<()> {
        request_flip::request_flip_handler(ctx, client_seed)
    }

    pub fn callback_flip(ctx: Context<CallbackFlip>, randomness: [u8; 32]) -> Result<()> {
        callback::callback_handler(ctx, randomness)
    }
}
