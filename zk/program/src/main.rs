#![no_main]
// NOTE: This is a stub zk program for SP1. Fill in the core logic.
// See: https://github.com/SoundnessLabs/sp1-examples (update to actual docs)
extern crate alloc;

use sp1_zkvm::io;
use sp1_zkvm::entry;

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub struct PublicInputs {
    pub merkle_root: [u8; 32],
    pub seed_public: [u8; 32],
    pub winners: alloc::vec::Vec<u32>,
    pub k: u32,
}

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone)]
pub struct PrivateInputs {
    pub participants_root: [u8; 32],
    // Add Merkle proofs or opaque handle to Walrus blob if you stream in chunks
}

entry!(main);
pub fn main() {
    // Read inputs supplied by host (zk/host)
    let pub_in: PublicInputs = io::read::<PublicInputs>();
    let _priv_in: PrivateInputs = io::read::<PrivateInputs>();

    // TODO: recompute winners deterministically from (seed_public || merkle_root)
    // and assert equality with pub_in.winners; also enforce k and no-duplicates.

    // If all constraints hold, program ends successfully and can be proven.
}
