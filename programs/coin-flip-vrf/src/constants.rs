use anchor_lang::prelude::*;

#[constant]
pub const GAME_SEED: &[u8] = b"coinflip";

pub const HEADS: u8 = 0;
pub const TAILS: u8 = 1;
