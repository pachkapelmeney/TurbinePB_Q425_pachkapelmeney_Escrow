pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use state::*;
use instructions::*; // we do so, cause some Anchor generated instructions are named as __funciton_name()


declare_id!("9tiU2Rge3cu5YJFjgPsNL2z8SJ3HKAVkJVhmKnC6dRQ1");

#[program]
pub mod escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, seed: u64, deposit: u64, recieve: u64) -> Result<()> {
        ctx.accounts.init_escrow(seed, recieve, &ctx.bumps);
        ctx.accounts.deposit();
    }
}
