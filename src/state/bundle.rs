use super::{read_field, write_field, Pubkey};
use crate::constant::PUBKEY_BYTES;
use crate::state::request_tier::RequestTier;
use crate::{
    MaybePubkey, VerifierPolicy, BUNDLE_DURATION, REQUESTS_PER_BUNDLE, V3_VERIFIERS_PER_AUCTION,
    VERIFIERS_PER_AUCTION,
};
use bytemuck::{offset_of, Pod, Zeroable};
use num_enum::{IntoPrimitive, TryFromPrimitive};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::num::NonZeroU64;

#[derive(Default, Pod, Clone, Copy, Zeroable, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(C)]
pub struct Verifiers {
    pub keys: [Pubkey; VERIFIERS_PER_AUCTION],
}

pub const REQUEST_BUNDLE_V3_VERSION: u64 = 3;

#[derive(Default, Pod, Clone, Copy, Zeroable, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(C)]
pub struct VerifiersV3 {
    pub keys: [Pubkey; V3_VERIFIERS_PER_AUCTION],
}

/// A bundle is a block of economically similar requests
#[derive(Pod, Clone, Copy, Zeroable, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(C)]
pub struct RequestBundle {
    /// Current status of the bundle
    pub status: BundleStatus,
    /// Context length tier type
    pub context_length_tier: RequestTier,
    /// Expiry duration tier type
    pub expiry_duration_tier: RequestTier,
    /// The auction for this bundle.
    pub auction: MaybePubkey,
    /// Assigned verifiers for this bundle.
    pub verifiers: Verifiers,
    /// The slot after which the auction cannot receive any more bids and is considered ended.
    pub expiry_slot: u64,
    /// The maximum input tokens each request can have
    pub max_context_length: u64,
    /// Total number of requests contained in this bundle.
    pub requests_len: u64,
    /// The number of job requests that were successfully verified
    pub num_verified_requests: u64,
    /// limit how much time winning bidder can take to submit all jobs
    pub job_submission_duration: u64,
    /// Total amount commited by the requesters
    pub request_committed_amount: u64,
    /// Total input tokens in the requests
    pub total_input_tokens: u64,
    /// Maximum output tokens to be generated for the requests
    pub maximum_output_tokens: u64,
    /// Total output tokens generated for the requests
    pub output_tokens_generated: u64,
    /// the parent bundle key is bundle is derived from
    pub parent_bundle_key: Pubkey,
    /// The child bundle key to be derived from this bundle
    pub child_bundle_key: MaybePubkey,
    /// bump for this bundle account
    pub bump: u64,
    /// assuming child_bundle bump is not zero (possible but statistically improbable)
    pub child_bundle_bump: Option<NonZeroU64>,
    /// assuming auction bump is not zero (possible but statistically improbable)
    pub auction_bump: Option<NonZeroU64>,
    /// payer key for the bundle account creation
    pub payer: Pubkey,
    /// The clearing price from the concluded auction for this bundle.
    /// Denotes the payment rate (in lamports) per output token that the
    /// winning bidder will receive for fulfilling the bundle’s requests.
    pub price_per_output_token: Option<NonZeroU64>,
}

/// V3 bundle account layout. V2 remains `RequestBundle` and keeps fixed
/// three-slot verifier arrays for backwards compatibility.
#[derive(Pod, Clone, Copy, Zeroable, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(C)]
pub struct RequestBundleV3 {
    pub version: u64,
    pub status: BundleStatus,
    pub context_length_tier: RequestTier,
    pub expiry_duration_tier: RequestTier,
    pub auction: MaybePubkey,
    pub verifiers: VerifiersV3,
    pub verifier_policy: VerifierPolicy,
    pub expiry_slot: u64,
    pub max_context_length: u64,
    pub requests_len: u64,
    pub num_verified_requests: u64,
    pub job_submission_duration: u64,
    pub request_committed_amount: u64,
    pub total_input_tokens: u64,
    pub maximum_output_tokens: u64,
    pub output_tokens_generated: u64,
    pub parent_bundle_key: Pubkey,
    pub child_bundle_key: MaybePubkey,
    pub bump: u64,
    pub child_bundle_bump: Option<NonZeroU64>,
    pub auction_bump: Option<NonZeroU64>,
    pub payer: Pubkey,
    pub price_per_output_token: Option<NonZeroU64>,
}

impl RequestBundle {
    pub const LEN: usize = std::mem::size_of::<RequestBundle>();
    pub fn new(
        payer: [u8; PUBKEY_BYTES],
        parent_bundle_key: [u8; PUBKEY_BYTES],
        bump: u64,
        current_slot: u64,
        context_length_tier: RequestTier,
        expiry_duration_tier: RequestTier,
        max_context_length: u64,
    ) -> Self {
        RequestBundle {
            payer: payer.into(),
            parent_bundle_key: parent_bundle_key.into(),
            bump,
            expiry_slot: current_slot.saturating_add(BUNDLE_DURATION),
            context_length_tier,
            expiry_duration_tier,
            max_context_length,
            ..Default::default()
        }
    }
    pub fn add_request_record(
        &mut self,
        commited_amount: u64,
        input_tokens: u64,
        max_output_tokens: u64,
    ) {
        self.requests_len = self.requests_len.saturating_add(1);
        self.request_committed_amount = self
            .request_committed_amount
            .saturating_add(commited_amount);
        self.total_input_tokens = self.total_input_tokens.saturating_add(input_tokens);
        self.maximum_output_tokens = self.maximum_output_tokens.saturating_add(max_output_tokens);
    }

    fn read_expiry_slot_from_bytes(bytes: &[u8]) -> Option<u64> {
        let offset = offset_of!(RequestBundle, expiry_slot);
        read_field(bytes, offset)
    }
    fn read_requests_len_from_bytes(bytes: &[u8]) -> Option<u64> {
        let offset = offset_of!(RequestBundle, requests_len);
        read_field(bytes, offset)
    }
    pub fn cancel_bundle_from_bytes(bytes: &mut [u8]) -> bool {
        let offset = offset_of!(RequestBundle, status);
        write_field(bytes, offset, BundleStatus::Canceled)
    }
    pub fn is_expired_from_bytes(bytes: &[u8], slot: u64) -> Option<bool> {
        let requests_len = Self::read_requests_len_from_bytes(bytes)?;
        let expiry_slot = Self::read_expiry_slot_from_bytes(bytes)?;
        Some(requests_len < REQUESTS_PER_BUNDLE as u64 && expiry_slot <= slot)
    }
}

impl RequestBundleV3 {
    pub const LEN: usize = std::mem::size_of::<RequestBundleV3>();

    pub fn new(
        payer: [u8; PUBKEY_BYTES],
        parent_bundle_key: [u8; PUBKEY_BYTES],
        bump: u64,
        current_slot: u64,
        context_length_tier: RequestTier,
        expiry_duration_tier: RequestTier,
        max_context_length: u64,
    ) -> Self {
        RequestBundleV3 {
            payer: payer.into(),
            parent_bundle_key: parent_bundle_key.into(),
            bump,
            expiry_slot: current_slot.saturating_add(BUNDLE_DURATION),
            context_length_tier,
            expiry_duration_tier,
            max_context_length,
            ..Default::default()
        }
    }

    pub fn active_verifier_count(&self) -> usize {
        self.verifier_policy.active_verifier_count as usize
    }

    pub fn quorum_threshold(&self) -> usize {
        self.verifier_policy.quorum_threshold as usize
    }

    pub fn add_request_record(
        &mut self,
        commited_amount: u64,
        input_tokens: u64,
        max_output_tokens: u64,
    ) {
        self.requests_len = self.requests_len.saturating_add(1);
        self.request_committed_amount = self
            .request_committed_amount
            .saturating_add(commited_amount);
        self.total_input_tokens = self.total_input_tokens.saturating_add(input_tokens);
        self.maximum_output_tokens = self.maximum_output_tokens.saturating_add(max_output_tokens);
    }
}
impl Default for RequestBundle {
    fn default() -> Self {
        Self {
            requests_len: 0,
            job_submission_duration: RequestTier::Eco.get_job_submission_duration_slots(),
            request_committed_amount: 0,
            total_input_tokens: 0,
            maximum_output_tokens: 0,
            output_tokens_generated: 0,
            parent_bundle_key: Default::default(),
            child_bundle_key: Default::default(),
            num_verified_requests: 0,
            context_length_tier: RequestTier::Eco,
            expiry_duration_tier: RequestTier::Eco,
            auction: Default::default(),
            verifiers: Default::default(),
            expiry_slot: 0,
            max_context_length: RequestTier::Eco.get_max_context_length_tokens(),
            status: BundleStatus::Active,
            bump: 0,
            child_bundle_bump: None,
            auction_bump: None,
            payer: Default::default(),
            price_per_output_token: None,
        }
    }
}

impl Default for RequestBundleV3 {
    fn default() -> Self {
        Self {
            version: REQUEST_BUNDLE_V3_VERSION,
            requests_len: 0,
            job_submission_duration: RequestTier::Eco.get_job_submission_duration_slots(),
            request_committed_amount: 0,
            total_input_tokens: 0,
            maximum_output_tokens: 0,
            output_tokens_generated: 0,
            parent_bundle_key: Default::default(),
            child_bundle_key: Default::default(),
            num_verified_requests: 0,
            context_length_tier: RequestTier::Eco,
            expiry_duration_tier: RequestTier::Eco,
            auction: Default::default(),
            verifiers: Default::default(),
            verifier_policy: VerifierPolicy::mainnet_v3(),
            expiry_slot: 0,
            max_context_length: RequestTier::Eco.get_max_context_length_tokens(),
            status: BundleStatus::Active,
            bump: 0,
            child_bundle_bump: None,
            auction_bump: None,
            payer: Default::default(),
            price_per_output_token: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, TryFromPrimitive, IntoPrimitive, Zeroable)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(u64)]
pub enum BundleStatus {
    /// The bundle is currently active and accepting requests.
    Active = 0,
    /// The bundle is filled, awaiting job output submission
    Full = 2,
    /// The auction job output is not validated yet
    PendingVerification = 3,
    /// The auction job output has been validated
    Verified = 4,
    /// The job output is invalid
    BadJobOutput = 5,
    /// The bundle has failed to conclude
    Canceled = 6,
}
unsafe impl Pod for BundleStatus {}
#[cfg(test)]
mod tests {
    use super::*;
    use memoffset::offset_of;

    // Verify that the memory layout of RequestBundle matches assumptions made
    // elsewhere in the system (e.g., raw writes or FFI). Changes that break
    // these tests may require updating dependent code.
    #[test]
    fn layout_offsets() {
        assert_eq!(offset_of!(RequestBundle, status), 0);
        assert_eq!(offset_of!(RequestBundle, context_length_tier), 8);
        assert_eq!(offset_of!(RequestBundle, expiry_duration_tier), 16);
        assert_eq!(offset_of!(RequestBundle, expiry_slot), 152);
        assert_eq!(offset_of!(RequestBundle, requests_len), 168);
    }

    #[test]
    fn layout_sizes() {
        assert_eq!(size_of::<RequestTier>(), 8);
        assert_eq!(size_of::<BundleStatus>(), 8);

        let request = RequestBundle::default();
        let _: BundleStatus = request.status;
        let _: RequestTier = request.context_length_tier;
        let _: RequestTier = request.expiry_duration_tier;
        let _: u64 = request.expiry_slot;
        let _: u64 = request.requests_len;
    }

    #[test]
    fn v2_bundle_keeps_three_verifier_slots() {
        assert_eq!(VERIFIERS_PER_AUCTION, 3);
        assert_eq!(
            std::mem::size_of::<Verifiers>(),
            3 * std::mem::size_of::<Pubkey>()
        );
    }

    #[test]
    fn v3_bundle_has_six_slots_and_mainnet_policy() {
        let bundle = RequestBundleV3::default();
        assert_eq!(bundle.version, REQUEST_BUNDLE_V3_VERSION);
        assert_eq!(bundle.verifiers.keys.len(), 6);
        assert_eq!(bundle.active_verifier_count(), 6);
        assert_eq!(bundle.quorum_threshold(), 4);
        assert!(bundle.verifier_policy.is_valid());
    }
}
