module RAFFLE::FairRaffle {
    use std::error;
    use std::vector;
    use sui::event;
    use sui::tx_context::TxContext;

    /// NOTE: Adjust the import path to the actual sp1-sui module that exposes Groth16 verify.
    /// This is a placeholder until you wire the exact path.
    /// use sp1_sui::groth16;

    struct WinnersPublished has drop, store {
        raffle_id: vector<u8>,
        winners: vector<vector<u8>>,
    }

    const EAlreadyPublished: u64 = 1;

    /// Simple storage to prevent replay; replace with proper object storage in real impl.
    struct RaffleState has key, store {
        id: vector<u8>,
        published: bool,
        winners: vector<vector<u8>>,
    }

    public fun init(raffle_id: vector<u8>, ctx: &mut TxContext): RaffleState {
        RaffleState {
            id: raffle_id,
            published: false,
            winners: vector::empty<vector<u8>>(),
        }
    }

    public fun verify_and_publish(
        state: &mut RaffleState,
        proof: vector<u8>,
        vk: vector<u8>,
        public_inputs: vector<u8>, // e.g., bcs/json packed
        ctx: &mut TxContext
    ) {
        assert!(!state.published, EAlreadyPublished);

        // TODO: Call sp1-sui verify (Groth16 on BN254) here.
        // let ok = groth16::verify(vk, proof, public_inputs);
        // assert!(ok, error::invalid_argument(EProofFailed));

        // TODO: Decode winners from public_inputs; for now set empty
        let winners = vector::empty<vector<u8>>();

        state.published = true;
        state.winners = winners;

        event::emit(WinnersPublished { raffle_id: state.id, winners: state.winners });
    }
}
