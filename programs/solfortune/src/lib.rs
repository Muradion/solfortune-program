use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("C1xK6TNwvjfKhDR2CySc5riFxP5VL6WKCVxAiztVPd8c");

#[cfg(not(feature = "no-entrypoint"))]
solana_security_txt::security_txt! {
    name: "SolFortune",
    project_url: "https://solfortune.app",
    contacts: "email:solfortunesolana@gmail.com,link:https://solfortune.app,discord:solfortune",
    policy: "https://solfortune.app/privacy",
    preferred_languages: "en,id",
    source_code: "https://github.com/Muradion/solfortune-program",
    auditors: "None"
}

const TREASURY: &str = "6GqPtFyqqYeBcMWXvym2kUxzNG1awFRjh9JZPFFQEds9";

#[program]
pub mod solfortune {
    use super::*;

    pub fn process_payment(ctx: Context<ProcessPayment>, amount: u64) -> Result<()> {
        require!(amount > 0, SolFortuneError::InvalidAmount);

        require!(
            ctx.accounts.recipient.key().to_string() == TREASURY,
            SolFortuneError::InvalidRecipient
        );

        let cpi_context = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.payer.to_account_info(),
                to: ctx.accounts.recipient.to_account_info(),
            },
        );
        system_program::transfer(cpi_context, amount)?;

        emit!(PaymentSettled {
            payer: ctx.accounts.payer.key(),
            recipient: ctx.accounts.recipient.key(),
            amount,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct ProcessPayment<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(mut)]
    /// CHECK: Platform revenue account - validated in handler
    pub recipient: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[event]
pub struct PaymentSettled {
    pub payer: Pubkey,
    pub recipient: Pubkey,
    pub amount: u64,
    pub timestamp: i64,
}

#[error_code]
pub enum SolFortuneError {
    #[msg("Payment amount must be greater than zero")]
    InvalidAmount,
    #[msg("Payments can only be sent to the platform treasury")]
    InvalidRecipient,
}
