use anchor_lang::prelude::*;

declare_id!("G7TAkQSx3SP7bWGKrzvpTqRrs7iJtrPaShS6UU5uFTWW");

#[program]
pub mod calculator {
    use super::*;

    pub fn init(ctx: Context<Init> , value : u32) -> Result<()> {
        ctx.accounts.account.num = value;
        msg!("Account initialised !");
        Ok(())
    }

    pub fn double (ctx: Context<Double>) -> Result<()>{
        ctx.accounts.account.num += ctx.accounts.account.num  ;
        msg!("Account data doubled  !");
        Ok(())
    }

    pub fn half(ctx: Context<Half> ) -> Result<()>{
        ctx.accounts.account.num = ctx.accounts.account.num / 2 ;
        msg!("Account data halfed !");
        Ok(())
    }

    pub fn add(ctx: Context<Add>  , value : u32) -> Result<()>{
        ctx.accounts.account.num += value;
        msg!("Account data increased !");
        Ok(())
    }

    pub fn substract(ctx: Context<Substract>  , value : u32) -> Result<()>{
        ctx.accounts.account.num = ctx.accounts.account.num -  value;
        msg!("Account data decreased !");
        Ok(())
    }

}

#[account]
struct DataShape{
    pub num : u32;
}

#[derive(Accounts)]

pub struct Init<'l1> {
    #[account(init , payer = signer , space = 8+4)]
    pub account : Account<'l1 , DataShape>,
    pub system_program :   Program<'l1,System>,
    #[account(mut)]
    pub signer : Signer <'l1>
}

pub struct Double<'l1> {
    #[account(mut)]
    pub account : Account<'l1 , DataShape>,
    #[account(mut)]
    pub signer : Signer <'l1>
}

pub struct Half<'l1> {
    #[account(mut)]
    pub account : Account<'l1 , DataShape>,
    #[account(mut)]
    pub signer : Signer <'l1>
}

pub struct Add<'l1> {
    #[account(mut)]
    pub account : Account<'l1 , DataShape>,
    #[account(mut)]
    pub signer : Signer <'l1>
}

pub struct Substract<'l1> {
    #[account(mut)]
    pub account : Account<'l1 , DataShape>,
    #[account(mut)]
    pub signer : Signer <'l1>
}
