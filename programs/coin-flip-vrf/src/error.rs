use anchor_lang::prelude::*;

#[error_code]
pub enum GameError {
    #[msg("Game is not in the expected state for this instruction")]
    WrongState,
    #[msg("Callback not from MagicBlock VRF Program")]
    UnauthorisedCallback,
}
