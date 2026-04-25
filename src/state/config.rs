use super::Pubkey;
use crate::{
    MAINNET_ACTIVE_VERIFIER_COUNT, MAINNET_VERIFIER_QUORUM, MAX_VERIFIER_SLOTS,
    TESTNET_ACTIVE_VERIFIER_COUNT, TESTNET_VERIFIER_QUORUM, V2_VERIFIERS_PER_AUCTION,
};
use bytemuck::{Pod, Zeroable};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub const AUCTION_CONFIG_VERSION: u64 = 1;
pub const VERIFIER_POLICY_VERSION: u64 = 1;

pub const VERIFIER_SELECTION_SOURCE_SYSCALL: u64 = 0;
pub const VERIFIER_SELECTION_SOURCE_SERVICE_MODE: u64 = 1;

pub const VERIFIER_POLICY_ALLOW_SELF_VERIFICATION: u64 = 1 << 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(C)]
pub struct VerifierPolicy {
    pub version: u64,
    pub max_verifier_slots: u64,
    pub active_verifier_count: u64,
    pub quorum_threshold: u64,
    pub selection_source: u64,
    pub flags: u64,
}

impl VerifierPolicy {
    pub const fn testnet_v2() -> Self {
        Self {
            version: VERIFIER_POLICY_VERSION,
            max_verifier_slots: V2_VERIFIERS_PER_AUCTION as u64,
            active_verifier_count: TESTNET_ACTIVE_VERIFIER_COUNT as u64,
            quorum_threshold: TESTNET_VERIFIER_QUORUM as u64,
            selection_source: VERIFIER_SELECTION_SOURCE_SERVICE_MODE,
            flags: 0,
        }
    }

    pub const fn mainnet_v3() -> Self {
        Self {
            version: VERIFIER_POLICY_VERSION,
            max_verifier_slots: MAX_VERIFIER_SLOTS as u64,
            active_verifier_count: MAINNET_ACTIVE_VERIFIER_COUNT as u64,
            quorum_threshold: MAINNET_VERIFIER_QUORUM as u64,
            selection_source: VERIFIER_SELECTION_SOURCE_SYSCALL,
            flags: 0,
        }
    }

    pub const fn with_self_verification(mut self) -> Self {
        self.flags |= VERIFIER_POLICY_ALLOW_SELF_VERIFICATION;
        self
    }

    pub const fn allows_self_verification(&self) -> bool {
        self.flags & VERIFIER_POLICY_ALLOW_SELF_VERIFICATION != 0
    }

    pub fn is_valid(&self) -> bool {
        self.version == VERIFIER_POLICY_VERSION
            && self.max_verifier_slots > 0
            && self.max_verifier_slots <= MAX_VERIFIER_SLOTS as u64
            && self.active_verifier_count > 0
            && self.active_verifier_count <= self.max_verifier_slots
            && self.quorum_threshold > 0
            && self.quorum_threshold <= self.active_verifier_count
            && matches!(
                self.selection_source,
                VERIFIER_SELECTION_SOURCE_SYSCALL | VERIFIER_SELECTION_SOURCE_SERVICE_MODE
            )
    }
}

impl Default for VerifierPolicy {
    fn default() -> Self {
        Self::testnet_v2()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Pod, Zeroable)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[repr(C)]
pub struct AuctionConfig {
    pub version: u64,
    pub authority: Pubkey,
    pub verifier_policy: VerifierPolicy,
    pub bump: u64,
    pub reserved: [u64; 8],
}

impl AuctionConfig {
    pub const LEN: usize = std::mem::size_of::<AuctionConfig>();

    pub fn new(authority: Pubkey, verifier_policy: VerifierPolicy, bump: u64) -> Self {
        Self {
            version: AUCTION_CONFIG_VERSION,
            authority,
            verifier_policy,
            bump,
            reserved: [0; 8],
        }
    }

    pub fn is_valid(&self) -> bool {
        self.version == AUCTION_CONFIG_VERSION && self.verifier_policy.is_valid()
    }
}

impl Default for AuctionConfig {
    fn default() -> Self {
        Self::new(Pubkey::default(), VerifierPolicy::default(), 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepted_policy_defaults_are_valid() {
        let testnet = VerifierPolicy::testnet_v2();
        assert!(testnet.is_valid());
        assert_eq!(testnet.max_verifier_slots, 3);
        assert_eq!(testnet.active_verifier_count, 3);
        assert_eq!(testnet.quorum_threshold, 2);
        assert_eq!(
            testnet.selection_source,
            VERIFIER_SELECTION_SOURCE_SERVICE_MODE
        );

        let mainnet = VerifierPolicy::mainnet_v3();
        assert!(mainnet.is_valid());
        assert_eq!(mainnet.max_verifier_slots, 6);
        assert_eq!(mainnet.active_verifier_count, 6);
        assert_eq!(mainnet.quorum_threshold, 4);
        assert_eq!(mainnet.selection_source, VERIFIER_SELECTION_SOURCE_SYSCALL);
        assert!(!mainnet.allows_self_verification());
    }

    #[test]
    fn invalid_policy_bounds_are_rejected() {
        let mut policy = VerifierPolicy::mainnet_v3();
        policy.quorum_threshold = 7;
        assert!(!policy.is_valid());

        let mut policy = VerifierPolicy::mainnet_v3();
        policy.active_verifier_count = 0;
        assert!(!policy.is_valid());

        let mut policy = VerifierPolicy::mainnet_v3();
        policy.max_verifier_slots = 7;
        assert!(!policy.is_valid());
    }
}
