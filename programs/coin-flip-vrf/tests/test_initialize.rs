use {
    anchor_lang::{
        solana_program::system_program, AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_address::Address,
    solana_instruction::{AccountMeta, Instruction},
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

fn to_address(pubkey: &anchor_lang::prelude::Pubkey) -> Address {
    Address::from(pubkey.to_bytes())
}

#[test]
fn test_initialize() {
    let program_id = coin_flip_vrf::id();
    let payer = Keypair::new();
    let payer_pubkey = anchor_lang::prelude::Pubkey::new_from_array(*payer.pubkey().as_array());
    let program_address = to_address(&program_id);
    let payer_address = to_address(&payer_pubkey);
    let (game, game_bump) = anchor_lang::prelude::Pubkey::find_program_address(
        &[coin_flip_vrf::GAME_SEED, payer_pubkey.as_ref()],
        &program_id,
    );
    let game_address = to_address(&game);
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/coin_flip_vrf.so");
    svm.add_program(program_address, bytes).unwrap();
    svm.airdrop(&payer_address, 1_000_000_000).unwrap();

    let instruction = Instruction {
        program_id: program_address,
        data: coin_flip_vrf::instruction::Initialize {}.data(),
        accounts: coin_flip_vrf::accounts::Initialize {
            payer: payer_pubkey,
            game,
            system_program: system_program::ID,
        }
        .to_account_metas(None)
        .into_iter()
        .map(|meta| {
            let pubkey = Address::from(meta.pubkey.to_bytes());
            if meta.is_writable {
                AccountMeta::new(pubkey, meta.is_signer)
            } else {
                AccountMeta::new_readonly(pubkey, meta.is_signer)
            }
        })
        .collect(),
    };

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&payer_address), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[&payer]).unwrap();

    svm.send_transaction(tx).expect("initialize should succeed");

    let game_account = svm
        .get_account(&game_address)
        .expect("game account should exist");
    let game_state = coin_flip_vrf::Game::try_deserialize(&mut game_account.data.as_ref())
        .expect("game account should deserialize");

    assert_eq!(game_state.player, payer_pubkey);
    assert!(matches!(game_state.state, coin_flip_vrf::GameState::Idle));
    assert_eq!(game_state.outcome, coin_flip_vrf::HEADS);
    assert_eq!(game_state.bump, game_bump);
}
