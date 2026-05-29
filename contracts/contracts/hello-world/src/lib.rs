#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, Env,
    MuxedAddress, String,
};

#[contract]
pub struct NoLossAuction;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Auction {
    pub seller: Address,
    pub token: Address,
    pub title: String,
    pub deadline: u32,
    pub min_bid: i128,
    pub highest_bid: i128,
    pub highest_bidder: Option<Address>,
    pub finalized: bool,
    pub canceled: bool,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Auction(u64),
    NextAuctionId,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum AuctionError {
    AuctionNotFound = 1,
    InvalidDeadline = 2,
    InvalidBid = 3,
    AuctionClosed = 4,
    AuctionActive = 5,
    AlreadyFinalized = 6,
    AlreadyCanceled = 7,
    BidExists = 8,
    NotSeller = 9,
}

fn read_auction(env: &Env, auction_id: u64) -> Result<Auction, AuctionError> {
    env.storage()
        .persistent()
        .get(&DataKey::Auction(auction_id))
        .ok_or(AuctionError::AuctionNotFound)
}

fn write_auction(env: &Env, auction_id: u64, auction: &Auction) {
    env.storage()
        .persistent()
        .set(&DataKey::Auction(auction_id), auction);
}

fn contract_address(env: &Env) -> Address {
    env.current_contract_address()
}

#[contractimpl]
impl NoLossAuction {
    pub fn create(
        env: Env,
        seller: Address,
        token: Address,
        title: String,
        deadline: u32,
        min_bid: i128,
    ) -> Result<u64, AuctionError> {
        seller.require_auth();

        if deadline <= env.ledger().sequence() {
            return Err(AuctionError::InvalidDeadline);
        }

        if min_bid <= 0 {
            return Err(AuctionError::InvalidBid);
        }

        let auction_id = env
            .storage()
            .persistent()
            .get(&DataKey::NextAuctionId)
            .unwrap_or(0u64);

        let auction = Auction {
            seller,
            token,
            title,
            deadline,
            min_bid,
            highest_bid: 0,
            highest_bidder: None,
            finalized: false,
            canceled: false,
        };

        write_auction(&env, auction_id, &auction);
        env.storage()
            .persistent()
            .set(&DataKey::NextAuctionId, &(auction_id + 1));
        env.events()
            .publish((symbol_short!("created"), auction_id), auction.min_bid);

        Ok(auction_id)
    }

    pub fn bid(
        env: Env,
        auction_id: u64,
        bidder: Address,
        amount: i128,
    ) -> Result<(), AuctionError> {
        bidder.require_auth();

        let mut auction = read_auction(&env, auction_id)?;

        if auction.canceled {
            return Err(AuctionError::AlreadyCanceled);
        }

        if auction.finalized {
            return Err(AuctionError::AlreadyFinalized);
        }

        if env.ledger().sequence() >= auction.deadline {
            return Err(AuctionError::AuctionClosed);
        }

        if amount < auction.min_bid || amount <= auction.highest_bid {
            return Err(AuctionError::InvalidBid);
        }

        let contract = contract_address(&env);
        let token_client = token::Client::new(&env, &auction.token);
        token_client.transfer(&bidder, &MuxedAddress::from(&contract), &amount);

        if let Some(previous_bidder) = auction.highest_bidder.clone() {
            token_client.transfer(
                &contract,
                &MuxedAddress::from(&previous_bidder),
                &auction.highest_bid,
            );
        }

        auction.highest_bid = amount;
        auction.highest_bidder = Some(bidder.clone());
        write_auction(&env, auction_id, &auction);
        env.events()
            .publish((symbol_short!("bid"), auction_id, bidder), amount);

        Ok(())
    }

    pub fn finalize(env: Env, auction_id: u64) -> Result<(), AuctionError> {
        let mut auction = read_auction(&env, auction_id)?;

        if auction.canceled {
            return Err(AuctionError::AlreadyCanceled);
        }

        if auction.finalized {
            return Err(AuctionError::AlreadyFinalized);
        }

        if env.ledger().sequence() < auction.deadline {
            return Err(AuctionError::AuctionActive);
        }

        if auction.highest_bid > 0 {
            token::Client::new(&env, &auction.token).transfer(
                &contract_address(&env),
                &MuxedAddress::from(&auction.seller),
                &auction.highest_bid,
            );
        }

        auction.finalized = true;
        write_auction(&env, auction_id, &auction);
        env.events()
            .publish((symbol_short!("final"), auction_id), auction.highest_bid);

        Ok(())
    }

    pub fn cancel(env: Env, auction_id: u64, seller: Address) -> Result<(), AuctionError> {
        seller.require_auth();

        let mut auction = read_auction(&env, auction_id)?;

        if auction.seller != seller {
            return Err(AuctionError::NotSeller);
        }

        if auction.canceled {
            return Err(AuctionError::AlreadyCanceled);
        }

        if auction.finalized {
            return Err(AuctionError::AlreadyFinalized);
        }

        if auction.highest_bidder.is_some() {
            return Err(AuctionError::BidExists);
        }

        auction.canceled = true;
        write_auction(&env, auction_id, &auction);
        env.events().publish((symbol_short!("cancel"), auction_id), ());

        Ok(())
    }

    pub fn get_auction(env: Env, auction_id: u64) -> Result<Auction, AuctionError> {
        read_auction(&env, auction_id)
    }

    pub fn next_id(env: Env) -> u64 {
        env.storage()
            .persistent()
            .get(&DataKey::NextAuctionId)
            .unwrap_or(0u64)
    }
}

mod test;
