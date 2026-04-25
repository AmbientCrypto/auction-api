use super::{
    AccountDiscriminator, AccountHeaderV1, AccountLayoutVersion, ParsedAccountLayout, Pubkey,
    RequestTier,
};
use crate::VERIFIERS_PER_AUCTION;
use bytemuck::{Pod, Zeroable};
use num_enum::{IntoPrimitive, TryFromPrimitive};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Pod, Clone, Copy, Zeroable, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(C)]
pub struct BundleEscrowV2 {
    pub status: BundleEscrowV2Status,
    pub reward_tier: RequestTier,
    pub coordinator: Pubkey,
    pub requester_refund_recipient: Pubkey,
    pub bundle_version: u32,
    pub _reserved0: [u8; 4],
    pub bundle_hash: [u8; 32],
    pub total_input_tokens: u64,
    pub max_output_tokens: u64,
    pub winner_node_pubkey: Pubkey,
    pub winner_vote_account: Pubkey,
    pub clearing_price_per_output_token: u64,
    pub selected_verifiers: [Pubkey; VERIFIERS_PER_AUCTION],
    pub auction_hash: [u8; 32],
    pub result_hash: [u8; 32],
    pub verification_hash: [u8; 32],
    pub posted_output_tokens: u64,
    pub accepted_output_tokens: u64,
    pub settlement_deadline_slot: u64,
    pub result_deadline_slot: u64,
    pub verification_deadline_slot: u64,
    pub claim_deadline_slot: u64,
    pub winner_reward_claimed: u8,
    pub verifier_reward_claimed_bitmap: u8,
    pub quorum_verifier_bitmap: u8,
    pub _reserved1: [u8; 5],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidBundleEscrowV2Transition {
    pub from: BundleEscrowV2Status,
    pub to: BundleEscrowV2Status,
}

impl InvalidBundleEscrowV2Transition {
    const fn new(from: BundleEscrowV2Status, to: BundleEscrowV2Status) -> Self {
        Self { from, to }
    }
}

impl BundleEscrowV2 {
    pub const LEN: usize = std::mem::size_of::<BundleEscrowV2>();
    pub const HEADERED_LEN: usize = AccountHeaderV1::LEN + Self::LEN;

    pub fn from_bytes(bytes: &[u8]) -> Option<&Self> {
        bytemuck::try_from_bytes::<Self>(Self::payload(bytes)?).ok()
    }

    pub fn from_bytes_mut(bytes: &mut [u8]) -> Option<&mut Self> {
        bytemuck::try_from_bytes_mut::<Self>(Self::payload_mut(bytes)?).ok()
    }

    pub fn read(bytes: &[u8]) -> Option<Self> {
        Self::from_bytes(bytes).copied()
    }

    pub fn write_v1_bytes(&self, bytes: &mut [u8]) -> bool {
        match bytes.len() {
            Self::LEN => {
                bytes.copy_from_slice(bytemuck::bytes_of(self));
                true
            }
            Self::HEADERED_LEN => {
                let (header_bytes, payload) = bytes.split_at_mut(AccountHeaderV1::LEN);
                header_bytes.copy_from_slice(bytemuck::bytes_of(&AccountHeaderV1::new(
                    AccountDiscriminator::BundleEscrowV2,
                )));
                payload.copy_from_slice(bytemuck::bytes_of(self));
                true
            }
            _ => false,
        }
    }

    fn payload(bytes: &[u8]) -> Option<&[u8]> {
        match bytes.len() {
            Self::LEN => Some(bytes),
            Self::HEADERED_LEN => {
                let (header, payload) = bytes.split_at(AccountHeaderV1::LEN);
                let header = bytemuck::try_from_bytes::<AccountHeaderV1>(header).ok()?;
                (header.layout()
                    == Some(ParsedAccountLayout::new(
                        AccountDiscriminator::BundleEscrowV2,
                        AccountLayoutVersion::V1,
                    )))
                .then_some(payload)
            }
            _ => None,
        }
    }

    fn payload_mut(bytes: &mut [u8]) -> Option<&mut [u8]> {
        match bytes.len() {
            Self::LEN => Some(bytes),
            Self::HEADERED_LEN => {
                let (header, payload) = bytes.split_at_mut(AccountHeaderV1::LEN);
                let header = bytemuck::try_from_bytes::<AccountHeaderV1>(header).ok()?;
                (header.layout()
                    == Some(ParsedAccountLayout::new(
                        AccountDiscriminator::BundleEscrowV2,
                        AccountLayoutVersion::V1,
                    )))
                .then_some(payload)
            }
            _ => None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn award(
        &mut self,
        auction_hash: [u8; 32],
        winner_node_pubkey: Pubkey,
        winner_vote_account: Pubkey,
        clearing_price_per_output_token: u64,
        selected_verifiers: [Pubkey; VERIFIERS_PER_AUCTION],
    ) -> Result<(), InvalidBundleEscrowV2Transition> {
        if self.status != BundleEscrowV2Status::Open {
            return Err(InvalidBundleEscrowV2Transition::new(
                self.status,
                BundleEscrowV2Status::Awarded,
            ));
        }

        self.auction_hash = auction_hash;
        self.winner_node_pubkey = winner_node_pubkey;
        self.winner_vote_account = winner_vote_account;
        self.clearing_price_per_output_token = clearing_price_per_output_token;
        self.selected_verifiers = selected_verifiers;
        self.status = BundleEscrowV2Status::Awarded;

        Ok(())
    }

    pub fn post_result(
        &mut self,
        result_hash: [u8; 32],
        posted_output_tokens: u64,
    ) -> Result<(), InvalidBundleEscrowV2Transition> {
        if self.status != BundleEscrowV2Status::Awarded {
            return Err(InvalidBundleEscrowV2Transition::new(
                self.status,
                BundleEscrowV2Status::ResultPosted,
            ));
        }

        self.result_hash = result_hash;
        self.posted_output_tokens = posted_output_tokens;
        self.status = BundleEscrowV2Status::ResultPosted;

        Ok(())
    }

    pub fn finalize(
        &mut self,
        final_status: BundleEscrowV2Status,
        verification_hash: [u8; 32],
        accepted_output_tokens: u64,
        quorum_verifier_bitmap: u8,
    ) -> Result<(), InvalidBundleEscrowV2Transition> {
        if self.status != BundleEscrowV2Status::ResultPosted {
            return Err(InvalidBundleEscrowV2Transition::new(
                self.status,
                final_status,
            ));
        }

        match final_status {
            BundleEscrowV2Status::FinalizedVerified | BundleEscrowV2Status::FinalizedRejected => {}
            _ => {
                return Err(InvalidBundleEscrowV2Transition::new(
                    self.status,
                    final_status,
                ));
            }
        }

        self.verification_hash = verification_hash;
        self.accepted_output_tokens = accepted_output_tokens;
        self.quorum_verifier_bitmap = quorum_verifier_bitmap;
        self.status = final_status;

        Ok(())
    }

    pub fn expire(&mut self) -> Result<(), InvalidBundleEscrowV2Transition> {
        match self.status {
            BundleEscrowV2Status::Open
            | BundleEscrowV2Status::Awarded
            | BundleEscrowV2Status::ResultPosted => {
                self.status = BundleEscrowV2Status::Expired;
                Ok(())
            }
            status => Err(InvalidBundleEscrowV2Transition::new(
                status,
                BundleEscrowV2Status::Expired,
            )),
        }
    }

    pub fn all_quorum_verifier_rewards_claimed(&self) -> bool {
        self.verifier_reward_claimed_bitmap & self.quorum_verifier_bitmap
            == self.quorum_verifier_bitmap
    }

    pub fn final_reward_claims_complete(&self) -> bool {
        let winner_done = self.status != BundleEscrowV2Status::FinalizedVerified
            || self.winner_reward_claimed != 0;
        winner_done && self.all_quorum_verifier_rewards_claimed()
    }
}

impl Default for BundleEscrowV2 {
    fn default() -> Self {
        Self {
            status: BundleEscrowV2Status::Open,
            reward_tier: RequestTier::Eco,
            coordinator: Pubkey::default(),
            requester_refund_recipient: Pubkey::default(),
            bundle_version: 0,
            _reserved0: [0; 4],
            bundle_hash: [0; 32],
            total_input_tokens: 0,
            max_output_tokens: 0,
            winner_node_pubkey: Pubkey::default(),
            winner_vote_account: Pubkey::default(),
            clearing_price_per_output_token: 0,
            selected_verifiers: [Pubkey::default(); VERIFIERS_PER_AUCTION],
            auction_hash: [0; 32],
            result_hash: [0; 32],
            verification_hash: [0; 32],
            posted_output_tokens: 0,
            accepted_output_tokens: 0,
            settlement_deadline_slot: 0,
            result_deadline_slot: 0,
            verification_deadline_slot: 0,
            claim_deadline_slot: 0,
            winner_reward_claimed: 0,
            verifier_reward_claimed_bitmap: 0,
            quorum_verifier_bitmap: 0,
            _reserved1: [0; 5],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, TryFromPrimitive, IntoPrimitive, Zeroable)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(u64)]
pub enum BundleEscrowV2Status {
    Open = 0,
    Awarded = 1,
    ResultPosted = 2,
    FinalizedVerified = 3,
    FinalizedRejected = 4,
    Expired = 5,
}

unsafe impl Pod for BundleEscrowV2Status {}

impl BundleEscrowV2Status {
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::FinalizedVerified | Self::FinalizedRejected | Self::Expired
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_escrow_v2_len_is_raw_payload_len() {
        assert_eq!(BundleEscrowV2::LEN, std::mem::size_of::<BundleEscrowV2>());
        assert_eq!(
            BundleEscrowV2::HEADERED_LEN,
            AccountHeaderV1::LEN + BundleEscrowV2::LEN
        );
    }

    #[test]
    fn bundle_escrow_v2_reads_raw_and_headered_v1() {
        let bundle = BundleEscrowV2 {
            bundle_version: 42,
            ..BundleEscrowV2::default()
        };

        assert_eq!(
            BundleEscrowV2::from_bytes(bytemuck::bytes_of(&bundle)).copied(),
            Some(bundle)
        );

        let mut headered = vec![0; BundleEscrowV2::HEADERED_LEN];
        assert!(bundle.write_v1_bytes(&mut headered));
        assert_eq!(BundleEscrowV2::from_bytes(&headered).copied(), Some(bundle));
    }
}
