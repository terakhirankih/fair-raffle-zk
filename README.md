# Fair Raffle — ZK Verifiable Draw

Undian onchain dengan bukti Groth16 (BN254) via sp1-sui; DA opsional via Walrus.

## Quickstart

### 1) Setup toolchains
- Rust stable (for host) + nightly if needed.
- Move CLI + Sui (testnet).
- Node.js 20+ and pnpm.
- Walrus CLI (optional for data availability).

### 2) zk (SP1) layout
```
zk/
  program/    # zkVM program (runs inside SP1)
  host/       # prover CLI (runs on your machine)
```

### 3) Prover env
Set one of:
```
export SP1_PROVER=mock   # or cpu|cuda|network
```

### 4) Build & run (host CLI)
```
cd zk/host
cargo run --bin prover -- --help
```

### 5) Contracts
```
cd contracts
# Update Move.toml addresses and sp1-sui git revs before building
sui move build
```

### 6) Web
```
cd web
pnpm i
pnpm dev
```


### Raffle specifics
- Deterministic RNG: seed publik + merkle_root.
- Public inputs minimal: k, winners[], merkle_root, seed_public.
- Anti-replay dengan raffle_id unik di kontrak.

