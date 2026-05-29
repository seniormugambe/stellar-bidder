# No-Loss Auction Protocol

Soroban no-loss auction protocol with an integrated Vite frontend.

## Testnet Contract

`CDYTXAVPCBP3UNVIECUNRMT7MGE2VQZQDSIBS2R5LF7TCFMJ7QPFUQJN`

## Deploy Frontend On Render

This repository includes `render.yaml` for Render Blueprint deployment.

In Render:

1. Create a new Blueprint from this Git repository.
2. Render will use `frontend` as the root directory.
3. Build command: `npm install && npm run build`
4. Publish directory: `dist`
5. Environment variable:
   `VITE_CONTRACT_ID=CDYTXAVPCBP3UNVIECUNRMT7MGE2VQZQDSIBS2R5LF7TCFMJ7QPFUQJN`

The deployed Render site hosts the frontend only. The smart contract is already
deployed on Stellar testnet.
