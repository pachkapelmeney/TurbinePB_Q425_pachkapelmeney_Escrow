use std::task::Context;

use anchor_lang::{Accounts, Bumps, Key, ToAccountInfo, prelude::{Account, CpiContext, InterfaceAccount, Program, Signer, System}};
use anchor_spl::{ associated_token::AssociatedToken, token::{Mint, TokenAccount}, 
token_interface::{TokenInterface, TransferChecked}};

use crate::state::Escrow;

#[derive(Accounts)]
#[instruction(seed: u64)] // what the user gonna pass in, gonna be saved in a seed filed in a struct
pub struct Take<'info>{
    pub taker: Signer<'info>,
    pub maker: SystemAccont<'info>,

    pub mint_a: InterfaceAccount<'info, Mint>,
    pub mint_b: InterfaceAccount<'info, Mint>,
    #[account(mut, 
        assotiated_token::mint = mint_a,
        assotiated_token::authority = maker,
        associated_token::token_program = token_program)]
    pub mint_a_ata: InterfaceAccount<'info, TokenAccount>,
    #[account(init,
    payer=maker,
    has_one = mint_a,
    seeds=[b"escrow", maker.key().as_ref(), seed.to_le_bytes().as_ref()] //this seed it being passed in by user
    space = 8 + Escrow::INIT_SPACE
    bump)]
    pub escrow: Account<'info, Escrow>,

    #[account(mut, 
        assotiated_token::mint = mint_b,
        assotiated_token::authority = taker,
        associated_token::token_program = token_program)]
    pub taker_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut, init,
        associated_token::mint = mint_a,//of what type the Coin type is going to be?
        associated_token::authority = escrow, //escrow is going to move in and out the tokens in vault, once the conditions are met
        associated_token::token_program = token_program // what type of class of f-tions we're gonna use?
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    //programs that we're gonna use
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, TokenInterface>,
    pub associated_token_program: Program<'info,AssociatedToken>
}

impl<'info> Take<'info> {
    pub fn init_escrow(&mut self, seed: u64, receive: u64, bumps: &MakeBumps) -> Result<()> //&mut self to access struct above
        {self.escrow.set_inner(
            Escrow{ seed, maker: self.taker.key(), mint_a: self.mint_a.key(), mint_b: self.mint_b.key(), receive, bump: bumps }
        );
        Ok(())
    }
    pub fn deposit(&mut self, amount: u64) -> Result<(), e>{
        // user (ATA) --> escrow
        // escrow --> vault
        let transfer_checked = TransferChecked { 
            from: self.mint_a_ata.to_account_info(), mint: self.mint_a.to_account_info(), to: self.vault.to_account_info(), authority: self.escrow.to_account_info()};
        let transfer_cpi_ctx = CpiContext::new(self.token_program.to_account_info(), accounts);
        transfer_checked(transfer_cpi_ctx, amount, decimals);

        let close_accounts = CloseAccount {
            account: self.vault.to_account_info(),
            desination: self.mint_a_ata.to_account_info(),
            authority: self.escrow
        }

        Ok(())
    }
}