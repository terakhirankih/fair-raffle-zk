use anyhow::Result;
use clap::{Parser, Subcommand};
use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha20Rng;

#[derive(Parser, Debug)]
#[command(name = "prover")]
#[command(about = "SP1 prover CLI stub")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Prove the raffle winners
    ProveRaffle {
        /// Number of winners
        #[arg(long, default_value = "3")]
        k: u32,
        /// Hex seed (32 bytes) or 'random'
        #[arg(long, default_value = "random")]
        seed: String,
        /// Output dir
        #[arg(long, default_value = "artifacts")]
        out: String,
    },
    /// Prove OIDC login under a policy
    ProveOidc {
        /// Path to policy.json
        #[arg(long)]
        policy: String,
        /// id_token (JWT compact)
        #[arg(long)]
        jwt: String,
        /// JWKS JSON
        #[arg(long)]
        jwks: String,
        /// Output dir
        #[arg(long, default_value = "artifacts")]
        out: String,
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // NOTE: Typical pattern:
    // - Build/locate the zk program ELF
    // - Prepare public/private inputs
    // - Use sp1_sdk::ProverClient to generate Groth16 proof (BN254)
    // - Export vk, proof, public_inputs as JSON files

    match cli.cmd {
        Cmd::ProveRaffle { k, seed, out } => {
            std::fs::create_dir_all(&out)?;
            let mut rng = if seed == "random" {
                ChaCha20Rng::from_entropy()
            } else {
                let mut bytes = [0u8; 32];
                hex::decode_to_slice(seed.trim_start_matches("0x"), &mut bytes[..])
                    .expect("seed must be 32B hex");
                ChaCha20Rng::from_seed(bytes)
            };
            let mut seed_pub = [0u8; 32];
            rng.fill_bytes(&mut seed_pub);

            // TODO: compute winners deterministically (mirror zk program)
            let winners = vec![0u32; k as usize];

            let public_inputs = serde_json::json!({
                "merkle_root": [0u8;32],
                "seed_public": seed_pub,
                "winners": winners,
                "k": k,
            });
            std::fs::write(format!("{out}/public_inputs.json"), serde_json::to_vec_pretty(&public_inputs)?)?;

            // TODO: call sp1-sdk to prove with zk-program
            // Placeholder files:
            std::fs::write(format!("{out}/proof.bin"), b"TODO_proof")?;
            std::fs::write(format!("{out}/vk.bin"), b"TODO_vk")?;
            println!("Wrote artifacts to {out}");
        }
        Cmd::ProveOidc { policy, jwt, jwks, out } => {
            std::fs::create_dir_all(&out)?;
            let policy_json = std::fs::read_to_string(&policy)?;
            let policy_val: serde_json::Value = serde_json::from_str(&policy_json)?;
            let public_inputs = serde_json::json!({
                "policy_hash": [0u8;32],
                "nonce": [0u8;32],
                "claims_bitmap": 0,
                "issuer_id_hash": [0u8;32],
            });
            std::fs::write(format!("{out}/public_inputs.json"), serde_json::to_vec_pretty(&public_inputs)?)?;
            std::fs::write(format!("{out}/proof.bin"), b"TODO_proof")?;
            std::fs::write(format!("{out}/vk.bin"), b"TODO_vk")?;
            println!("Policy: {}", policy_val);
            println!("JWT len: {}", jwt.len());
            println!("Wrote artifacts to {out}");
        }
    }
    Ok(())
}
