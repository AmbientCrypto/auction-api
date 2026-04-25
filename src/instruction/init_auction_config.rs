use crate::{InstructionAccounts, VerifierPolicy};
use bytemuck::{Pod, Zeroable};

/// InitAuctionConfig instruction
///
/// Creates the auction-program-owned verifier policy config PDA.
///
/// # Account References:
///
/// 0. `[WRITE, SIGNER]` Funding account
/// 1. `[WRITE]` Auction config PDA
/// 2. `[SIGNER]` Config authority
/// 3. `[READ]` System program
#[derive(Debug, Clone)]
#[repr(C)]
pub struct InitAuctionConfigAccounts<'a, T> {
    pub payer: &'a T,
    pub config: &'a T,
    pub authority: &'a T,
    pub system_program: &'a T,
}

impl<'a, T> InstructionAccounts<'a, T> for InitAuctionConfigAccounts<'a, T> {
    fn iter(&'a self) -> impl Iterator<Item = &'a T> {
        std::iter::once(self.payer)
            .chain(std::iter::once(self.config))
            .chain(std::iter::once(self.authority))
            .chain(std::iter::once(self.system_program))
    }

    fn iter_owned(&self) -> impl Iterator<Item = T>
    where
        T: Clone,
    {
        self.iter().cloned()
    }
}

#[derive(Pod, Clone, Copy, Zeroable, PartialEq, Eq, Debug)]
#[repr(C)]
pub struct InitAuctionConfigArgs {
    pub config_lamports: u64,
    pub config_bump: u64,
    pub verifier_policy: VerifierPolicy,
}
