#![cfg(feature = "decoder")]
use std::io::{self, Read as _};

use ambient_auction_api::{
    instruction::SubmitJobOutputArgs, Auction, AuctionConfig, Bid, JobRequest, JobRequestV3,
    JobVerificationState, Pubkey, RequestBundle, RequestBundleV3, VerificationState,
    VerificationStateV3, VerifierPolicy,
};
use base64::Engine as _;
use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;

fn pubkeys_to_string(verifiers: &[Pubkey]) -> String {
    verifiers
        .iter()
        .map(|v| bs58::encode(v).into_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn verifier_states_to_string(states: &[JobVerificationState]) -> String {
    states
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn display_policy(policy: Option<VerifierPolicy>) {
    if let Some(policy) = policy {
        eprintln!(
            "verifier policy: max_slots={}, active_count={}, quorum={}, selection_source={}, allow_self_verification={}",
            policy.max_verifier_slots,
            policy.active_verifier_count,
            policy.quorum_threshold,
            policy.selection_source,
            policy.allows_self_verification(),
        );
    }
}

fn display_verification_state(
    verification: VerificationState,
) -> ([u8; 32], Vec<u64>, String, String, [u8; 32]) {
    (
        verification.merkle_root,
        verification.verified_tokens.to_vec(),
        pubkeys_to_string(&verification.assigned_verifiers),
        verifier_states_to_string(&verification.verifier_states),
        verification.output_hash,
    )
}

fn display_verification_state_v3(
    verification: VerificationStateV3,
) -> ([u8; 32], Vec<u64>, String, String, [u8; 32]) {
    display_policy(Some(verification.policy));
    (
        verification.merkle_root,
        verification.verified_tokens.to_vec(),
        pubkeys_to_string(&verification.assigned_verifiers),
        verifier_states_to_string(&verification.verifier_states),
        verification.output_hash,
    )
}

fn display_job_request(buffer: Vec<u8>) -> Result<(), String> {
    eprintln!(
        "Expected len: v2={}, v3={}",
        JobRequest::LEN,
        JobRequestV3::LEN
    );
    let (
        version,
        bundle,
        max_output_tokens,
        input_hash,
        output_token_count,
        input_token_count,
        status,
        merkle_root,
        verified_tokens,
        assigned_verifiers_s,
        verification_states_s,
        output_hash,
    ) = match buffer.len() {
        JobRequest::LEN => {
            let request = bytemuck::try_pod_read_unaligned::<JobRequest>(&buffer).map_err(|e| {
                format!(
                    "To decode JobRequest from account bytes. Is it the right account type? {e}"
                )
            })?;
            let (
                merkle_root,
                verified_tokens,
                assigned_verifiers_s,
                verification_states_s,
                output_hash,
            ) = display_verification_state(request.verification);
            (
                2,
                request.bundle,
                request.max_output_tokens,
                request.input_hash,
                request.output_token_count,
                request.input_token_count,
                request.status,
                merkle_root,
                verified_tokens,
                assigned_verifiers_s,
                verification_states_s,
                output_hash,
            )
        }
        JobRequestV3::LEN => {
            let request =
                bytemuck::try_pod_read_unaligned::<JobRequestV3>(&buffer).map_err(|e| {
                    format!(
                        "To decode JobRequestV3 from account bytes. Is it the right account type? {e}"
                    )
                })?;
            let (
                merkle_root,
                verified_tokens,
                assigned_verifiers_s,
                verification_states_s,
                output_hash,
            ) = display_verification_state_v3(request.verification);
            (
                request.version,
                request.bundle,
                request.max_output_tokens,
                request.input_hash,
                request.output_token_count,
                request.input_token_count,
                request.status,
                merkle_root,
                verified_tokens,
                assigned_verifiers_s,
                verification_states_s,
                output_hash,
            )
        }
        len => {
            return Err(format!(
                "Unexpected JobRequest account length {len}; expected {} or {}",
                JobRequest::LEN,
                JobRequestV3::LEN
            ));
        }
    };

    let input_hash_b64 = base64::prelude::BASE64_STANDARD.encode(&input_hash);
    let output_hash_b64 = base64::prelude::BASE64_STANDARD.encode(&output_hash);
    let merkle_root_b64 = base64::prelude::BASE64_STANDARD.encode(&merkle_root);
    let bundle_b58 = bs58::encode(bundle).into_string();
    eprintln!(
        "version: {version}
bundle: {bundle_b58}
input hash: {input_hash_b64}
max output tokens: {max_output_tokens}
output token count: {output_token_count}
input token count: {input_token_count}
job status: {status}
merkle root: {merkle_root_b64}
status: {status}
output hash: {output_hash_b64}
verified tokens: {verified_tokens:?}
assigned verifiers: [{assigned_verifiers_s}]
verification states: [{verification_states_s}]"
    );
    Ok(())
}

fn display_bundle(buffer: Vec<u8>) -> Result<(), String> {
    eprintln!(
        "Expected len: v2={}, v3={}",
        RequestBundle::LEN,
        RequestBundleV3::LEN
    );
    match buffer.len() {
        RequestBundle::LEN => display_generic::<RequestBundle>(buffer),
        RequestBundleV3::LEN => display_generic::<RequestBundleV3>(buffer),
        len => Err(format!(
            "Unexpected RequestBundle account length {len}; expected {} or {}",
            RequestBundle::LEN,
            RequestBundleV3::LEN
        )),
    }
}

fn display_submit_job_output(buffer: Vec<u8>) -> Result<(), String> {
    eprintln!("Expected len: {}", size_of::<SubmitJobOutputArgs>());
    let SubmitJobOutputArgs {
        output_token_count,
        input_token_count,
        merkle_root,
        output_hash,
        output_hash_iv,
        merkle_root_iv,
        encryption_node_publickey,
    } = bytemuck::try_pod_read_unaligned(&buffer).map_err(|e| {
        format!("To decode SubmitJobOutput from transaction bytes. Is it the right data type? {e}")
    })?;
    let output_hash_b64 = base64::prelude::BASE64_STANDARD.encode(&output_hash);
    let merkle_root_b64 = base64::prelude::BASE64_STANDARD.encode(&merkle_root);
    eprintln!(
        "input token count: {input_token_count}
output token count: {output_token_count}
merkle root: {merkle_root_b64}
output hash: {output_hash_b64}
output hash iv: {output_hash_iv:?}
merkle root iv: {merkle_root_iv:?}
encryption node public key: {encryption_node_publickey:?}"
    );
    Ok(())
}

fn display_generic<T: bytemuck::Pod + Serialize>(buffer: Vec<u8>) -> Result<(), String> {
    let data = bytemuck::try_pod_read_unaligned::<T>(&buffer)
        .map_err(|e| format!("To decode from transaction bytes. Is it the right data type? {e}"))?;
    println!("{}", serde_json::to_string_pretty(&data).unwrap());
    Ok(())
}

#[derive(Parser)]
struct Cli {
    ///Whether to treat input as base64 encoded text before passing it to the struct decoder
    #[arg(short = 'd', long, value_enum, default_value_t = Default::default())]
    decoder: Decoder,
    #[command(subcommand)]
    command: Commands,
}

#[derive(ValueEnum, Clone, Default, Debug)]
enum Decoder {
    #[default]
    Raw,
    Base64,
    Base58,
    Hex,
}

#[derive(Subcommand)]
enum Commands {
    /// Decode a `JobRequest` struct from raw data
    JobRequest,
    /// Decode a `Auction` struct from raw data
    Auction,
    /// Decode the transaction input data from a submit_job_output transaction
    SubmitJobOutput,
    Bid,
    Bundle,
    AuctionConfig,
}

fn parse_string(buf: Vec<u8>) -> Result<String, String> {
    String::from_utf8(buf)
        .map_err(|e| format!("Unable to decode into utf-8, are you sure it's base64 encoded? {e}"))
}

fn main() -> Result<(), String> {
    let cli = Cli::parse();
    let mut buffer = Vec::new(); // Create a buffer to hold the input
                                 // Read from stdin
    io::stdin()
        .read_to_end(&mut buffer)
        .expect("To read account bytes from stdin");

    match cli.decoder {
        Decoder::Raw => {}
        Decoder::Base64 => {
            //... as a string
            let s = parse_string(buffer)?;
            // Then as a base64 encoded string
            buffer = base64::engine::general_purpose::STANDARD
                .decode(s)
                .map_err(|e| format!("Unable to decode as base64: {e}"))?;
        }
        Decoder::Base58 => {
            //... as a string
            let s = parse_string(buffer)?;
            // Then as a base58 encoded string
            buffer = bs58::decode(s)
                .into_vec()
                .map_err(|e| format!("Unable to decode as base58: {e}"))?;
        }
        Decoder::Hex => {
            //... as a string
            let s = parse_string(buffer)?;
            buffer = hex::decode(s).map_err(|e| format!("Unable to decode as hexadecimal: {e}"))?;
        }
    }
    eprintln!("Data len: {}", buffer.len());

    match cli.command {
        Commands::JobRequest => display_job_request(buffer),
        Commands::Auction => display_generic::<Auction>(buffer),
        Commands::SubmitJobOutput => display_submit_job_output(buffer[1..].to_vec()),
        Commands::Bid => display_generic::<Bid>(buffer),
        Commands::Bundle => display_bundle(buffer),
        Commands::AuctionConfig => display_generic::<AuctionConfig>(buffer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_request_decoder_accepts_v2_and_v3_layouts() {
        assert!(display_job_request(bytemuck::bytes_of(&JobRequest::default()).to_vec()).is_ok());
        assert!(display_job_request(bytemuck::bytes_of(&JobRequestV3::default()).to_vec()).is_ok());
    }

    #[test]
    fn bundle_decoder_accepts_v2_and_v3_layouts() {
        assert!(display_bundle(bytemuck::bytes_of(&RequestBundle::default()).to_vec()).is_ok());
        assert!(display_bundle(bytemuck::bytes_of(&RequestBundleV3::default()).to_vec()).is_ok());
    }

    #[test]
    fn auction_config_decoder_accepts_config_layout() {
        assert!(display_generic::<AuctionConfig>(
            bytemuck::bytes_of(&AuctionConfig::default()).to_vec(),
        )
        .is_ok());
    }
}
