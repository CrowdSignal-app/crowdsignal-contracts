#![cfg_attr(target_family = "wasm", no_std)]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype,
    token::TokenClient, Address, BytesN, Env,
};

pub const MAX_REWARD_STROOPS: i128 = 10_000_000_000_000;
pub const MAX_EXPIRY_DURATION_SECONDS: u64 = 2_592_000;
pub const TTL_THRESHOLD_LEDGERS: u32 = 100_000;
pub const TTL_EXTEND_TO_LEDGERS: u32 = 1_000_000;

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequestStatus {
    Funded,
    Paid,
    Refunded,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    pub requester: Address,
    pub reward_amount: i128,
    pub expires_at: u64,
    pub metadata_hash: BytesN<32>,
    pub status: RequestStatus,
    pub contributor: Option<Address>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Token,
    Request(BytesN<32>),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidAmount = 3,
    InvalidExpiry = 4,
    InvalidRequestId = 5,
    InvalidMetadataHash = 6,
    RequestExists = 7,
    RequestNotFound = 8,
    InvalidState = 10,
    Expired = 11,
    NotExpired = 12,
    InvalidRecipient = 13,
    ArithmeticOverflow = 14,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestCreated {
    #[topic]
    pub request_id: BytesN<32>,
    pub requester: Address,
    pub reward_amount: i128,
    pub expires_at: u64,
    pub metadata_hash: BytesN<32>,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewardReleased {
    #[topic]
    pub request_id: BytesN<32>,
    pub requester: Address,
    pub contributor: Address,
    pub reward_amount: i128,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpiredRefunded {
    #[topic]
    pub request_id: BytesN<32>,
    pub requester: Address,
    pub reward_amount: i128,
}

#[contract]
pub struct CrowdSignalEscrow;

#[contractimpl]
impl CrowdSignalEscrow {
    pub fn initialize(env: Env, token: Address) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::Token) {
            return Err(Error::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Token, &token);
        Self::bump_instance_ttl(&env);
        Ok(())
    }

    pub fn create_request(
        env: Env,
        requester: Address,
        request_id: BytesN<32>,
        reward_amount: i128,
        expires_at: u64,
        metadata_hash: BytesN<32>,
    ) -> Result<(), Error> {
        requester.require_auth();
        let token = Self::token(&env)?;
        Self::validate_request_id(&env, &request_id)?;
        Self::validate_reward(reward_amount)?;
        Self::validate_expiry(&env, expires_at)?;
        Self::validate_metadata_hash(&env, &metadata_hash)?;

        let key = DataKey::Request(request_id.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::RequestExists);
        }

        let contract = env.current_contract_address();
        TokenClient::new(&env, &token).transfer(&requester, &contract, &reward_amount);

        let request = Request {
            requester: requester.clone(),
            reward_amount,
            expires_at,
            metadata_hash: metadata_hash.clone(),
            status: RequestStatus::Funded,
            contributor: None,
        };
        env.storage().persistent().set(&key, &request);
        Self::bump_request_ttl(&env, &key);
        Self::bump_instance_ttl(&env);

        RequestCreated {
            request_id,
            requester,
            reward_amount,
            expires_at,
            metadata_hash,
        }
        .publish(&env);
        Ok(())
    }

    pub fn release_reward(
        env: Env,
        request_id: BytesN<32>,
        contributor: Address,
    ) -> Result<(), Error> {
        let key = DataKey::Request(request_id.clone());
        let mut request: Request = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(Error::RequestNotFound)?;
        request.requester.require_auth();

        if request.status != RequestStatus::Funded {
            return Err(Error::InvalidState);
        }
        if env.ledger().timestamp() > request.expires_at {
            return Err(Error::Expired);
        }
        if contributor == request.requester || contributor == env.current_contract_address() {
            return Err(Error::InvalidRecipient);
        }

        let token = Self::token(&env)?;
        let contract = env.current_contract_address();
        TokenClient::new(&env, &token).transfer(&contract, &contributor, &request.reward_amount);

        request.status = RequestStatus::Paid;
        request.contributor = Some(contributor.clone());
        env.storage().persistent().set(&key, &request);
        Self::bump_request_ttl(&env, &key);
        Self::bump_instance_ttl(&env);

        RewardReleased {
            request_id,
            requester: request.requester.clone(),
            contributor,
            reward_amount: request.reward_amount,
        }
        .publish(&env);
        Ok(())
    }

    pub fn refund_expired(env: Env, request_id: BytesN<32>) -> Result<(), Error> {
        let key = DataKey::Request(request_id.clone());
        let mut request: Request = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(Error::RequestNotFound)?;
        request.requester.require_auth();

        if request.status != RequestStatus::Funded {
            return Err(Error::InvalidState);
        }
        if env.ledger().timestamp() <= request.expires_at {
            return Err(Error::NotExpired);
        }

        let token = Self::token(&env)?;
        let contract = env.current_contract_address();
        TokenClient::new(&env, &token).transfer(
            &contract,
            &request.requester,
            &request.reward_amount,
        );

        request.status = RequestStatus::Refunded;
        env.storage().persistent().set(&key, &request);
        Self::bump_request_ttl(&env, &key);
        Self::bump_instance_ttl(&env);

        ExpiredRefunded {
            request_id,
            requester: request.requester.clone(),
            reward_amount: request.reward_amount,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_request(env: Env, request_id: BytesN<32>) -> Option<Request> {
        let key = DataKey::Request(request_id);
        let request: Option<Request> = env.storage().persistent().get(&key);
        if request.is_some() {
            Self::bump_request_ttl(&env, &key);
            Self::bump_instance_ttl(&env);
        }
        request
    }

    fn token(env: &Env) -> Result<Address, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(Error::NotInitialized)
    }

    fn validate_request_id(env: &Env, request_id: &BytesN<32>) -> Result<(), Error> {
        if *request_id == BytesN::from_array(env, &[0u8; 32]) {
            return Err(Error::InvalidRequestId);
        }
        Ok(())
    }

    fn validate_metadata_hash(env: &Env, metadata_hash: &BytesN<32>) -> Result<(), Error> {
        if *metadata_hash == BytesN::from_array(env, &[0u8; 32]) {
            return Err(Error::InvalidMetadataHash);
        }
        Ok(())
    }

    fn validate_reward(reward_amount: i128) -> Result<(), Error> {
        if reward_amount <= 0 || reward_amount > MAX_REWARD_STROOPS {
            return Err(Error::InvalidAmount);
        }
        Ok(())
    }

    fn validate_expiry(env: &Env, expires_at: u64) -> Result<(), Error> {
        let now = env.ledger().timestamp();
        let max_expires_at = now
            .checked_add(MAX_EXPIRY_DURATION_SECONDS)
            .ok_or(Error::ArithmeticOverflow)?;
        if expires_at <= now || expires_at > max_expires_at {
            return Err(Error::InvalidExpiry);
        }
        Ok(())
    }

    fn bump_request_ttl(env: &Env, key: &DataKey) {
        env.storage()
            .persistent()
            .extend_ttl(key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn bump_instance_ttl(env: &Env) {
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }
}

#[cfg(test)]
mod test;
