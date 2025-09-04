use anchor_lang::prelude::*;

declare_id!("AgLsrKrgnKhQBTrXBktHnHQSubia3E5RvrASepJacnXE");

#[program]
pub mod mpl_core_dep {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
