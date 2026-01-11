use anchor_lang::prelude::*;

declare_id!("Cbh8SCTbMHBmx42FbzD8McexhF2pv2vMPWmsTFw64LBT");

#[program]
pub mod anchor {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
