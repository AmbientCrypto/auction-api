/// The maximum length of an IPFS CID (Content Identifier).
pub const MAX_IPFS_CID_LENGTH: usize = 96;

/// Number of bytes in a pubkey
pub const PUBKEY_BYTES: usize = 32;

/// Constant used as the last seed while deriving a PDA with findProgramAddress
pub const PDA_MARKER: &[u8; 21] = b"ProgramDerivedAddress";

/// The maximum number of requests per bundle
pub const REQUESTS_PER_BUNDLE: usize = 1;
pub const BUNDLE_DURATION: u64 = 150;
pub const ACTIVE_AUCTION_DURATION: u64 = 3;
pub const BID_REVEAL_DURATION: u64 = 3;

pub const REQUEST_BUNDLE_STATUS_OFFSET: usize = 0;
pub const REQUEST_BUNDLE_SEED: &[u8] = b"request_bundle";
pub const JOB_REQUEST_SEED: &[u8] = b"job_request";
pub const BUNDLE_REGISTRY_SEED: &[u8] = b"bundle_registry";
pub const BID_SEED: &[u8] = b"bid";
pub const AUCTION_SEED: &[u8] = b"auction";
pub const AUCTION_CONFIG_SEED: &[u8] = b"auction_config";
pub const BUNDLE_ESCROW_V2_SEED: &[u8] = b"bundle_escrow_v2";
/// The minimum number of bundle-auction pairs
/// Eg. if set to 2 means two bundle-auction pairs have to be submitted ie 4 accounts
pub const MINIMUM_BUNDLE_AUCTION_PAIRS: usize = 2;
/// Auction Program ID
pub const ID: [u8; PUBKEY_BYTES] =
    five8_const::decode_32_const("Auction111111111111111111111111111111111111");

/// Backwards-compatible v2 verifier slots. Do not change this value; v2 account
/// layouts use fixed three-element verifier arrays.
pub const V2_VERIFIERS_PER_AUCTION: usize = 3;

/// Mainnet-ready verifier slots for explicit v3 account layouts.
pub const V3_VERIFIERS_PER_AUCTION: usize = 6;

/// Maximum verifier slots supported by the v3 auction account ABI.
pub const MAX_VERIFIER_SLOTS: usize = V3_VERIFIERS_PER_AUCTION;

/// Testnet/development policy defaults for v2 service-mode operation.
pub const TESTNET_ACTIVE_VERIFIER_COUNT: usize = V2_VERIFIERS_PER_AUCTION;
pub const TESTNET_VERIFIER_QUORUM: usize = 2;

/// Mainnet policy defaults for v3 operation.
pub const MAINNET_ACTIVE_VERIFIER_COUNT: usize = V3_VERIFIERS_PER_AUCTION;
pub const MAINNET_VERIFIER_QUORUM: usize = 4;

/// Legacy alias retained for v2 account compatibility.
pub const VERIFIERS_PER_AUCTION: usize = V2_VERIFIERS_PER_AUCTION;
pub const V2_VERIFIER_QUORUM: usize = TESTNET_VERIFIER_QUORUM;
