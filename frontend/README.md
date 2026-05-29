# No-Loss Auction Frontend

Vite React frontend for the Soroban no-loss auction contract.

## Deployed Contract

The app defaults to the testnet contract:

`CDYTXAVPCBP3UNVIECUNRMT7MGE2VQZQDSIBS2R5LF7TCFMJ7QPFUQJN`

To point the UI at another deployment, set:

```sh
VITE_CONTRACT_ID=YOUR_CONTRACT_ID
```

## Run

```sh
npm install
npm run dev
```

Connect Freighter on Stellar testnet, enter a SEP-41 token contract, and use the
Create, Bid, Read, Finalize, and Cancel actions.
