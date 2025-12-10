use anchor_lang::prelude::*;

declare_id!("3u2SBMW7zenVyRekpjRvrK35K8q4BBeqHYcas6DiDxPm");

#[program]
pub mod cpi {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
