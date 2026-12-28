use super::*;
use soroban_sdk::{
    testutils::{Address as _, ContractEvents, Events as _, Ledger as _},
    token::StellarAssetClient,
    xdr::{ContractEventBody, ScVal},
    IntoVal,
};

const NOW: u64 = 1_700_000_000;
const EXPIRES_AT: u64 = NOW + 3_600;
const REWARD: i128 = 100_000_000;
const MINT_AMOUNT: i128 = 10_000_000_000;

struct Fixture<'a> {
    env: &'a Env,
    contract: Address,
    client: CrowdSignalEscrowClient<'a>,
    token_client: TokenClient<'a>,
    asset_client: StellarAssetClient<'a>,
    requester: Address,
    contributor: Address,
}

fn request_id(env: &Env, seed: u8) -> BytesN<32> {
    BytesN::from_array(env, &[seed; 32])
}

fn metadata_hash(env: &Env, seed: u8) -> BytesN<32> {
    BytesN::from_array(env, &[seed.wrapping_add(100); 32])
}

fn setup(env: &Env) -> Fixture<'_> {
    env.mock_all_auths();
    env.ledger().set_timestamp(NOW);
    let admin = Address::generate(env);
    let sac = env.register_stellar_asset_contract_v2(admin);
    let token = sac.address();
    let contract = env.register(CrowdSignalEscrow, ());
    let client = CrowdSignalEscrowClient::new(env, &contract);
    assert_eq!(client.try_initialize(&token), Ok(Ok(())));
    let requester = Address::generate(env);
    let contributor = Address::generate(env);
    let asset_client = StellarAssetClient::new(env, &token);
    asset_client.mint(&requester, &MINT_AMOUNT);
    let token_client = TokenClient::new(env, &token);
    Fixture {
        env,
        contract,
        client,
        token_client,
        asset_client,
        requester,
        contributor,
    }
}

fn fund(f: &Fixture<'_>, seed: u8) -> BytesN<32> {
    let id = request_id(f.env, seed);
    f.client.create_request(
        &f.requester,
        &id,
        &REWARD,
        &EXPIRES_AT,
        &metadata_hash(f.env, seed),
    );
    id
}

#[test]
fn initialization_succeeds_once_and_second_fails() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(NOW);
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    let contract = env.register(CrowdSignalEscrow, ());
    let client = CrowdSignalEscrowClient::new(&env, &contract);
    assert_eq!(client.try_initialize(&token), Ok(Ok(())));
    assert_eq!(
        client.try_initialize(&token),
        Err(Ok(Error::AlreadyInitialized))
    );
}

#[test]
fn valid_funding_succeeds_and_exact_reward_reaches_contract() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 1);
    assert!(!f.env.auths().is_empty());

    let request = f.client.get_request(&id).unwrap();
    assert_eq!(request.requester, f.requester);
    assert_eq!(request.reward_amount, REWARD);
    assert_eq!(request.expires_at, EXPIRES_AT);
    assert_eq!(request.metadata_hash, metadata_hash(f.env, 1));
    assert_eq!(request.status, RequestStatus::Funded);
    assert_eq!(request.contributor, None);
    assert_eq!(f.token_client.balance(&f.contract), REWARD);
    assert_eq!(f.token_client.balance(&f.requester), MINT_AMOUNT - REWARD);
}

#[test]
fn duplicate_request_id_fails() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 2);

    assert_eq!(
        f.client.try_create_request(
            &f.requester,
            &id,
            &REWARD,
            &EXPIRES_AT,
            &metadata_hash(f.env, 2),
        ),
        Err(Ok(Error::RequestExists))
    );
    assert_eq!(f.token_client.balance(&f.contract), REWARD);
}

#[test]
fn invalid_or_zero_amount_fails() {
    let env = Env::default();
    let f = setup(&env);
    let id = request_id(&env, 3);
    let hash = metadata_hash(&env, 3);

    for amount in [0, -1, MAX_REWARD_STROOPS + 1] {
        assert_eq!(
            f.client.try_create_request(&f.requester, &id, &amount, &EXPIRES_AT, &hash),
            Err(Ok(Error::InvalidAmount))
        );
    }
    assert_eq!(f.token_client.balance(&f.contract), 0);
    assert_eq!(f.token_client.balance(&f.requester), MINT_AMOUNT);
}

#[test]
fn max_reward_boundary_succeeds() {
    let env = Env::default();
    let f = setup(&env);
    f.asset_client.mint(&f.requester, &MAX_REWARD_STROOPS);
    let id = request_id(&env, 19);
    assert_eq!(
        f.client.try_create_request(
            &f.requester,
            &id,
            &MAX_REWARD_STROOPS,
            &EXPIRES_AT,
            &metadata_hash(&env, 19),
        ),
        Ok(Ok(()))
    );
    assert_eq!(f.token_client.balance(&f.contract), MAX_REWARD_STROOPS);
}

#[test]
fn requester_authorization_required() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 4);

    f.env.set_auths(&[]);
    assert!(f.client.try_release_reward(&id, &f.contributor).is_err());
    assert!(f.env.auths().is_empty());
    assert_eq!(f.token_client.balance(&f.contract), REWARD);

    f.env.mock_all_auths();
    let contributor_auth = soroban_sdk::testutils::MockAuth {
        address: &f.contributor,
        invoke: &soroban_sdk::testutils::MockAuthInvoke {
            contract: &f.contract,
            fn_name: "release_reward",
            args: (&id, &f.contributor).into_val(f.env),
            sub_invokes: &[],
        },
    };
    f.env.mock_auths(&[contributor_auth]);
    assert!(f.client.try_release_reward(&id, &f.contributor).is_err());
    assert_eq!(f.token_client.balance(&f.contract), REWARD);
}

#[test]
fn release_requires_requester_auth_and_pays_exact_reward() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 5);
    let contributor_before = f.token_client.balance(&f.contributor);

    assert_eq!(f.client.try_release_reward(&id, &f.contributor), Ok(Ok(())));

    let auths = f.env.auths();
    assert!(auths.iter().any(|a| a.0 == f.requester));
    assert_eq!(f.token_client.balance(&f.contributor), contributor_before + REWARD);
    assert_eq!(f.token_client.balance(&f.contract), 0);

    let request = f.client.get_request(&id).unwrap();
    assert_eq!(request.status, RequestStatus::Paid);
    assert_eq!(request.contributor, Some(f.contributor.clone()));
    assert_eq!(request.reward_amount, REWARD);
}

#[test]
fn duplicate_payout_fails() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 6);
    f.client.release_reward(&id, &f.contributor);

    assert_eq!(
        f.client.try_release_reward(&id, &f.contributor),
        Err(Ok(Error::InvalidState))
    );
    assert_eq!(f.token_client.balance(&f.contributor), REWARD);
    assert_eq!(f.token_client.balance(&f.contract), 0);
}

#[test]
fn refund_before_expiry_and_at_expiry_fails() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 7);

    assert_eq!(
        f.client.try_refund_expired(&id),
        Err(Ok(Error::NotExpired))
    );
    f.env.ledger().set_timestamp(EXPIRES_AT);
    assert_eq!(
        f.client.try_refund_expired(&id),
        Err(Ok(Error::NotExpired))
    );
    assert_eq!(f.token_client.balance(&f.contract), REWARD);
}

#[test]
fn refund_after_expiry_succeeds_and_returns_exact_amount() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 8);
    let requester_before = f.token_client.balance(&f.requester);

    f.env.ledger().set_timestamp(EXPIRES_AT + 1);
    assert_eq!(f.client.try_refund_expired(&id), Ok(Ok(())));
    assert_eq!(f.token_client.balance(&f.requester), requester_before + REWARD);
    assert_eq!(f.token_client.balance(&f.contract), 0);
    assert_eq!(
        f.client.get_request(&id).unwrap().status,
        RequestStatus::Refunded
    );
}

#[test]
fn duplicate_refund_fails() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 9);
    f.env.ledger().set_timestamp(EXPIRES_AT + 1);
    f.client.refund_expired(&id);

    assert_eq!(
        f.client.try_refund_expired(&id),
        Err(Ok(Error::InvalidState))
    );
}

#[test]
fn payout_after_refund_fails() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 10);
    f.env.ledger().set_timestamp(EXPIRES_AT + 1);
    f.client.refund_expired(&id);

    assert_eq!(
        f.client.try_release_reward(&id, &f.contributor),
        Err(Ok(Error::InvalidState))
    );
    assert_eq!(f.token_client.balance(&f.contributor), 0);
}

#[test]
fn refund_after_payout_fails() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 11);
    f.client.release_reward(&id, &f.contributor);
    f.env.ledger().set_timestamp(EXPIRES_AT + 1);

    assert_eq!(
        f.client.try_refund_expired(&id),
        Err(Ok(Error::InvalidState))
    );
    assert_eq!(f.token_client.balance(&f.requester), MINT_AMOUNT - REWARD);
}

#[test]
fn payout_at_expiry_succeeds_but_payout_after_expiry_fails() {
    let env = Env::default();
    let f = setup(&env);
    let boundary_id = fund(&f, 12);
    f.env.ledger().set_timestamp(EXPIRES_AT);
    assert_eq!(
        f.client.try_release_reward(&boundary_id, &f.contributor),
        Ok(Ok(()))
    );

    let late_expires_at = EXPIRES_AT + 3_600;
    let late_id = request_id(&env, 13);
    f.client.create_request(
        &f.requester,
        &late_id,
        &REWARD,
        &late_expires_at,
        &metadata_hash(&env, 13),
    );
    f.env.ledger().set_timestamp(late_expires_at + 1);
    assert_eq!(
        f.client.try_release_reward(&late_id, &f.contributor),
        Err(Ok(Error::Expired))
    );
    assert_eq!(f.token_client.balance(&f.contract), REWARD);
}

#[test]
fn invalid_recipient_fails_safely() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 14);

    assert_eq!(
        f.client.try_release_reward(&id, &f.requester),
        Err(Ok(Error::InvalidRecipient))
    );
    assert_eq!(
        f.client.try_release_reward(&id, &f.contract),
        Err(Ok(Error::InvalidRecipient))
    );
    assert_eq!(
        f.client.get_request(&id).unwrap().status,
        RequestStatus::Funded
    );
    assert_eq!(f.token_client.balance(&f.contract), REWARD);
}

#[test]
fn invalid_expiry_fails() {
    let env = Env::default();
    let f = setup(&env);
    let id = request_id(&env, 15);
    let hash = metadata_hash(&env, 15);

    for expires_at in [NOW, NOW - 1, NOW + MAX_EXPIRY_DURATION_SECONDS + 1] {
        assert_eq!(
            f.client.try_create_request(&f.requester, &id, &REWARD, &expires_at, &hash),
            Err(Ok(Error::InvalidExpiry))
        );
    }
    assert_eq!(
        f.client.try_create_request(&f.requester, &id, &REWARD, &u64::MAX, &hash),
        Err(Ok(Error::InvalidExpiry))
    );
}

#[test]
fn invalid_request_id_and_metadata_hash_fail() {
    let env = Env::default();
    let f = setup(&env);
    let zero = BytesN::from_array(&env, &[0u8; 32]);
    let hash = metadata_hash(&env, 16);
    let id = request_id(&env, 16);

    assert_eq!(
        f.client.try_create_request(&f.requester, &zero, &REWARD, &EXPIRES_AT, &hash),
        Err(Ok(Error::InvalidRequestId))
    );
    assert_eq!(
        f.client.try_create_request(&f.requester, &id, &REWARD, &EXPIRES_AT, &zero),
        Err(Ok(Error::InvalidMetadataHash))
    );
}

#[test]
fn unknown_request_operations_fail() {
    let env = Env::default();
    let f = setup(&env);
    let id = request_id(&env, 17);

    assert_eq!(f.client.get_request(&id), None);
    assert_eq!(
        f.client.try_release_reward(&id, &f.contributor),
        Err(Ok(Error::RequestNotFound))
    );
    assert_eq!(
        f.client.try_refund_expired(&id),
        Err(Ok(Error::RequestNotFound))
    );
}

fn has_event(events: &ContractEvents, name: &str) -> bool {
    events.events().iter().any(|e| match &e.body {
        ContractEventBody::V0(body) => body.topics.iter().any(|topic| match topic {
            ScVal::Symbol(symbol) => symbol.0.to_string() == name,
            _ => false,
        }),
    })
}

#[test]
fn emits_lifecycle_events() {
    let env = Env::default();
    let f = setup(&env);
    let id = fund(&f, 20);
    assert!(has_event(&f.env.events().all(), "request_created"));

    f.client.release_reward(&id, &f.contributor);
    assert!(has_event(&f.env.events().all(), "reward_released"));

    let refund_id = fund(&f, 21);
    f.env.ledger().set_timestamp(EXPIRES_AT + 1);
    f.client.refund_expired(&refund_id);
    assert!(has_event(&f.env.events().all(), "expired_refunded"));
}

#[test]
fn uninitialized_contract_rejects_create_request() {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(NOW);
    let requester = Address::generate(&env);
    let contract = env.register(CrowdSignalEscrow, ());
    let client = CrowdSignalEscrowClient::new(&env, &contract);
    assert_eq!(
        client.try_create_request(
            &requester,
            &request_id(&env, 18),
            &REWARD,
            &EXPIRES_AT,
            &metadata_hash(&env, 18),
        ),
        Err(Ok(Error::NotInitialized))
    );
}
