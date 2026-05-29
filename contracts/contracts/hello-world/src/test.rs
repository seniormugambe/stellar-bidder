#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::StellarAssetClient,
    Address, Env, String,
};

struct Setup {
    env: Env,
    client: NoLossAuctionClient<'static>,
    token: Address,
    token_client: StellarAssetClient<'static>,
    seller: Address,
    bidder_a: Address,
    bidder_b: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_sequence_number(10);

    let contract_id = env.register(NoLossAuction, ());
    let client = NoLossAuctionClient::new(&env, &contract_id);

    let token_admin = Address::generate(&env);
    let token = env.register_stellar_asset_contract_v2(token_admin);
    let token_address = token.address();
    let token_client = StellarAssetClient::new(&env, &token_address);

    let seller = Address::generate(&env);
    let bidder_a = Address::generate(&env);
    let bidder_b = Address::generate(&env);

    token_client.mint(&bidder_a, &1_000);
    token_client.mint(&bidder_b, &1_000);

    Setup {
        env,
        client,
        token: token_address,
        token_client,
        seller,
        bidder_a,
        bidder_b,
    }
}

#[test]
fn create_and_cancel_when_no_bids() {
    let s = setup();

    let auction_id = s.client.create(
        &s.seller,
        &s.token,
        &String::from_str(&s.env, "Yield vault seat"),
        &20,
        &100,
    );

    assert_eq!(auction_id, 0);
    assert_eq!(s.client.next_id(), 1);

    s.client.cancel(&auction_id, &s.seller);
    assert!(s.client.get_auction(&auction_id).canceled);
}

#[test]
fn outbid_refunds_previous_highest_bidder() {
    let s = setup();
    let auction_id = s.client.create(
        &s.seller,
        &s.token,
        &String::from_str(&s.env, "Protocol grant"),
        &20,
        &100,
    );

    s.client.bid(&auction_id, &s.bidder_a, &150);
    assert_eq!(s.token_client.balance(&s.bidder_a), 850);

    s.client.bid(&auction_id, &s.bidder_b, &240);

    let auction = s.client.get_auction(&auction_id);
    assert_eq!(auction.highest_bid, 240);
    assert_eq!(auction.highest_bidder, Some(s.bidder_b.clone()));
    assert_eq!(s.token_client.balance(&s.bidder_a), 1_000);
    assert_eq!(s.token_client.balance(&s.bidder_b), 760);
}

#[test]
fn finalize_after_deadline_pays_seller() {
    let s = setup();
    let auction_id = s.client.create(
        &s.seller,
        &s.token,
        &String::from_str(&s.env, "DAO allocation"),
        &20,
        &100,
    );

    s.client.bid(&auction_id, &s.bidder_a, &175);
    s.env.ledger().set_sequence_number(20);
    s.client.finalize(&auction_id);

    let auction = s.client.get_auction(&auction_id);
    assert!(auction.finalized);
    assert_eq!(s.token_client.balance(&s.seller), 175);
}

#[test]
#[should_panic]
fn cannot_cancel_after_bid() {
    let s = setup();
    let auction_id = s.client.create(
        &s.seller,
        &s.token,
        &String::from_str(&s.env, "Builder ticket"),
        &20,
        &100,
    );

    s.client.bid(&auction_id, &s.bidder_a, &125);
    s.client.cancel(&auction_id, &s.seller);
}
