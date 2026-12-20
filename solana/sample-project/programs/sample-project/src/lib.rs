use anchor_lang::prelude::*;

declare_id!("9d6fXeMq3PyTGU6jX6Ff9h4A34eBx9QRGdFQbDjoaywy");

#[program]
pub mod sample_project {
    use super::*;

    pub fn test_function(ctx: Context<TestFunction>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct TestFunction {}
