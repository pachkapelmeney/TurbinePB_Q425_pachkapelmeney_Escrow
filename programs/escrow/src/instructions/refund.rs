use std::task::Context;

use anchor_lang::{Accounts, Bumps, Key, ToAccountInfo, prelude::{Account, CpiContext, InterfaceAccount, Program, Signer, System}};
use anchor_spl::{ associated_token::AssociatedToken, token::{Mint, TokenAccount, spl_token::instruction::transfer_checked}, token_2022::spl_token_2022::extension::transfer_fee::instruction::transfer_checked_with_fee, token_interface::{TokenInterface, TransferChecked}};

use crate::state::Escrow;

#[derive(Accounts)]
#[instruction(seed: u64)] // what the user gonna pass in, gonna be saved in a seed filed in a struct
pub struct Refund<'info>{
    pub maker: Signer<'info>,
    pub mint_a: InterfaceAccount<'info, Mint>,
    pub mint_b: InterfaceAccount<'info, Mint>,
    #[account(mut, 
        assotiated_token::mint = mint_a,
        assotiated_token::authority = maker,
        associated_token::token_program = token_program)]
    pub mint_a_ata: InterfaceAccount<'info, TokenAccount>,
    #[account(
    // payer=maker, //we don't need a payer since we are not initializing
    seeds=[b"escrow", maker.key().as_ref(), seed.to_le_bytes().as_ref()] //this seed it being passed in by user
    space = 8 + Escrow::INIT_SPACE
    bump)]
    pub escrow: Account<'info, Escrow>,
    #[account(
        mut, 
        associated_token::mint = mint_a,//of what type the Coin type is going to be?
        associated_token::authority = escrow, //escrow is going to move in and out the tokens in vault, once the conditions are met
        associated_token::token_program = token_program // what type of class of f-tions we're gonna use?
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    // //programs that we're gonna use
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, TokenInterface>,
    pub associated_token_program: Program<'info,AssociatedToken> // actually a vault
}

impl<'info> Refund<'info> {
    pub fn refund(&mut self, seed: u64, refund: u64, bumps: &RefundBumps) -> Result<(), e>
    {
        let seeds:     [&[&[u8]]; 1] = [&[b"escrow", self.maker.key().as_ref(), &self.escrow.seed.to_le_bytes()[..], &[self.escrow.bump]]] //[..] - stays for "we take whoel arrayh of the bytes"

        let transfer_checked = TransferChecked { 
            from: vault.to_account_info(), mint: mint, to: &self.as, authority: todo!() };
        let cpi_ctx: CpiContext::new(token_program, transfer_checked.to_account_info());

        // transfer_checked(&self.token_program.to_account_info(), source_pubkey, mint_pubkey, destination_pubkey, authority_pubkey, signer_pubkeys, amount, decimals);
        let close_cpi_ctx = CpiContext::new(self.token_program.to_account_info(), close_accounts);

        Ok(())
    }
    // pub fn init_escrow(&mut self, seed: u64, receive: u64, bumps: &MakeBumps) -> Result<()> //&mut self to access struct above
    //     {self.escrow.set_inner(
    //         Escrow{ seed, maker: self.maker.key(), mint_a: self.mint_a.key(), mint_b: self.mint_b.key(), receive, bump: bumps }
    //     );
    //     Ok(())
    // }
    // pub fn deposit(&mut self, amount: u64) -> Result<()>{
    //     // user (ATA) --> escrow
    //     // escrow --> vault
    //     let transfer_checked = TransferChecked { 
    //         from: self.mint_a_ata.to_account_info(), mint: self.mint_a.to_account_info(), to: self.vault.to_account_info(), authority: self.maker.to_account_info()};
    //     let cpi_ctx = CpiContext::new(self.token_program.to_account_info(), accounts);
    //     transfer_checked(cpi_ctx, amount, decimals);
    // }
}