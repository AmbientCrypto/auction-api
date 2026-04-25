use crate::{InstructionAccounts, VerifierPolicy};
use bytemuck::{Pod, Zeroable};

/// UpdateAuctionConfig instruction
///
/// Updates the verifier policy stored in the auction config PDA.
///
/// # Account References:
///
/// 0. `[WRITE]` Auction config PDA
/// 1. `[SIGNER]` Config authority
#[derive(Debug, Clone)]
#[repr(C)]
pub struct UpdateAuctionConfigAccounts<'a, T> {
    pub config: &'a T,
    pub authority: &'a T,
}

impl<'a, T> InstructionAccounts<'a, T> for UpdateAuctionConfigAccounts<'a, T> {
    fn iter(&'a self) -> impl Iterator<Item = &'a T> {
        std::iter::once(self.config).chain(std::iter::once(self.authority))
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
pub struct UpdateAuctionConfigArgs {
    pub verifier_policy: VerifierPolicy,
}
