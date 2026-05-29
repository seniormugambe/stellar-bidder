# No-Loss Auction Protocol

Soroban smart contract for a decentralized no-loss auction using SEP-41 token
bids.

## Testnet Deployment

- Contract ID: `CDYTXAVPCBP3UNVIECUNRMT7MGE2VQZQDSIBS2R5LF7TCFMJ7QPFUQJN`
- Network: Stellar Testnet
- WASM hash:
  `66e6b780c6f93f5478ae24cb4b2da2ae2d6827b9b68a7fc47052ed2ba0fd8a87`

## Contract Functions

- `create(seller, token, title, deadline, min_bid) -> u64`
- `bid(auction_id, bidder, amount)`
- `finalize(auction_id)`
- `cancel(auction_id, seller)`
- `get_auction(auction_id) -> Auction`
- `next_id() -> u64`

## Behavior

- Bids are paid with a SEP-41 token contract.
- A new highest bid automatically refunds the previous highest bidder.
- Auctions finalize only once the ledger sequence reaches the deadline.
- Cancelation is allowed only by the seller and only before any bid exists.
