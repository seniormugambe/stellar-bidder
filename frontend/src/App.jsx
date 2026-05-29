import { useMemo, useState } from 'react'
import {
  Address,
  BASE_FEE,
  Contract,
  Networks,
  TransactionBuilder,
  nativeToScVal,
  scValToNative,
  rpc,
} from '@stellar/stellar-sdk'
import './App.css'

const RPC_URL = 'https://soroban-testnet.stellar.org'
const NETWORK_PASSPHRASE = Networks.TESTNET
const DEPLOYED_CONTRACT_ID =
  'CDYTXAVPCBP3UNVIECUNRMT7MGE2VQZQDSIBS2R5LF7TCFMJ7QPFUQJN'
const CONTRACT_ID = import.meta.env.VITE_CONTRACT_ID || DEPLOYED_CONTRACT_ID

function unwrapFreighter(value, key) {
  return typeof value === 'object' && value !== null && key in value
    ? value[key]
    : value
}

function auctionFromResult(result) {
  if (!result) return null
  const value = scValToNative(result)
  return {
    ...value,
    highest_bidder: value.highest_bidder || '',
  }
}

function App() {
  const server = useMemo(() => new rpc.Server(RPC_URL), [])
  const contract = useMemo(
    () => (CONTRACT_ID ? new Contract(CONTRACT_ID) : null),
    [],
  )
  const [wallet, setWallet] = useState('')
  const [status, setStatus] = useState('Ready')
  const [auction, setAuction] = useState(null)
  const [createForm, setCreateForm] = useState({
    token: '',
    title: 'No-loss auction',
    deadline: '',
    minBid: '1000000',
  })
  const [actionForm, setActionForm] = useState({
    auctionId: '0',
    amount: '1100000',
  })

  async function connectWallet() {
    if (!window.freighterApi) {
      setStatus('Install Freighter to sign testnet transactions.')
      return
    }

    if (window.freighterApi.setAllowed) {
      await window.freighterApi.setAllowed()
    }

    const address = unwrapFreighter(await window.freighterApi.getAddress(), 'address')
    setWallet(address)
    setStatus(`Connected ${address.slice(0, 8)}...${address.slice(-6)}`)
  }

  async function signAndSubmit(operationBuilder) {
    if (!contract) throw new Error('Set VITE_CONTRACT_ID before using the app.')
    if (!wallet) throw new Error('Connect Freighter first.')

    setStatus('Preparing transaction...')
    const source = await server.getAccount(wallet)
    const tx = new TransactionBuilder(source, {
      fee: BASE_FEE,
      networkPassphrase: NETWORK_PASSPHRASE,
    })
      .addOperation(operationBuilder())
      .setTimeout(60)
      .build()

    const prepared = await server.prepareTransaction(tx)
    const signedXdr = unwrapFreighter(
      await window.freighterApi.signTransaction(prepared.toXDR(), {
        networkPassphrase: NETWORK_PASSPHRASE,
        address: wallet,
      }),
      'signedTxXdr',
    )

    setStatus('Submitting transaction...')
    const submitted = await server.sendTransaction(
      TransactionBuilder.fromXDR(signedXdr, NETWORK_PASSPHRASE),
    )

    if (submitted.status === 'ERROR') {
      throw new Error('Transaction rejected by RPC.')
    }

    setStatus('Waiting for confirmation...')
    let result = await server.getTransaction(submitted.hash)
    while (result.status === 'NOT_FOUND') {
      await new Promise((resolve) => setTimeout(resolve, 1200))
      result = await server.getTransaction(submitted.hash)
    }

    if (result.status !== 'SUCCESS') {
      throw new Error(`Transaction ${result.status.toLowerCase()}.`)
    }

    setStatus(`Confirmed ${submitted.hash.slice(0, 10)}...`)
    return result.returnValue
  }

  async function run(label, fn) {
    try {
      await fn()
    } catch (error) {
      setStatus(`${label}: ${error.message}`)
    }
  }

  function createAuction() {
    return run('Create failed', async () => {
      const result = await signAndSubmit(() =>
        contract.call(
          'create',
          Address.fromString(wallet).toScVal(),
          Address.fromString(createForm.token).toScVal(),
          nativeToScVal(createForm.title),
          nativeToScVal(Number(createForm.deadline), { type: 'u32' }),
          nativeToScVal(BigInt(createForm.minBid), { type: 'i128' }),
        ),
      )
      setActionForm((form) => ({
        ...form,
        auctionId: String(scValToNative(result)),
      }))
    })
  }

  function placeBid() {
    return run('Bid failed', async () => {
      await signAndSubmit(() =>
        contract.call(
          'bid',
          nativeToScVal(BigInt(actionForm.auctionId), { type: 'u64' }),
          Address.fromString(wallet).toScVal(),
          nativeToScVal(BigInt(actionForm.amount), { type: 'i128' }),
        ),
      )
      await loadAuction()
    })
  }

  function finalizeAuction() {
    return run('Finalize failed', async () => {
      await signAndSubmit(() =>
        contract.call(
          'finalize',
          nativeToScVal(BigInt(actionForm.auctionId), { type: 'u64' }),
        ),
      )
      await loadAuction()
    })
  }

  function cancelAuction() {
    return run('Cancel failed', async () => {
      await signAndSubmit(() =>
        contract.call(
          'cancel',
          nativeToScVal(BigInt(actionForm.auctionId), { type: 'u64' }),
          Address.fromString(wallet).toScVal(),
        ),
      )
      await loadAuction()
    })
  }

  async function loadAuction() {
    return run('Read failed', async () => {
      const result = await signAndSubmit(() =>
        contract.call(
          'get_auction',
          nativeToScVal(BigInt(actionForm.auctionId), { type: 'u64' }),
        ),
      )
      setAuction(auctionFromResult(result))
    })
  }

  return (
    <main className="app-shell">
      <header className="topbar">
        <div>
          <p className="eyebrow">Soroban testnet</p>
          <h1>No-Loss Auction Protocol</h1>
        </div>
        <button type="button" onClick={connectWallet}>
          {wallet ? 'Wallet connected' : 'Connect Freighter'}
        </button>
      </header>

      <section className="status-row">
        <span>{CONTRACT_ID || 'Missing VITE_CONTRACT_ID'}</span>
        <strong>{status}</strong>
      </section>

      <section className="workspace">
        <form className="panel" onSubmit={(event) => event.preventDefault()}>
          <h2>Create auction</h2>
          <label>
            SEP-41 token contract
            <input
              value={createForm.token}
              onChange={(event) =>
                setCreateForm({ ...createForm, token: event.target.value })
              }
              placeholder="CTestnetTokenContract..."
            />
          </label>
          <label>
            Title
            <input
              value={createForm.title}
              onChange={(event) =>
                setCreateForm({ ...createForm, title: event.target.value })
              }
            />
          </label>
          <div className="split">
            <label>
              Deadline ledger
              <input
                value={createForm.deadline}
                onChange={(event) =>
                  setCreateForm({ ...createForm, deadline: event.target.value })
                }
                inputMode="numeric"
              />
            </label>
            <label>
              Minimum bid
              <input
                value={createForm.minBid}
                onChange={(event) =>
                  setCreateForm({ ...createForm, minBid: event.target.value })
                }
                inputMode="numeric"
              />
            </label>
          </div>
          <button type="button" onClick={createAuction}>
            Create
          </button>
        </form>

        <form className="panel" onSubmit={(event) => event.preventDefault()}>
          <h2>Operate auction</h2>
          <div className="split">
            <label>
              Auction id
              <input
                value={actionForm.auctionId}
                onChange={(event) =>
                  setActionForm({ ...actionForm, auctionId: event.target.value })
                }
                inputMode="numeric"
              />
            </label>
            <label>
              Bid amount
              <input
                value={actionForm.amount}
                onChange={(event) =>
                  setActionForm({ ...actionForm, amount: event.target.value })
                }
                inputMode="numeric"
              />
            </label>
          </div>
          <div className="actions">
            <button type="button" onClick={placeBid}>
              Bid
            </button>
            <button type="button" onClick={loadAuction}>
              Read
            </button>
            <button type="button" onClick={finalizeAuction}>
              Finalize
            </button>
            <button type="button" onClick={cancelAuction}>
              Cancel
            </button>
          </div>
        </form>

        <section className="panel details">
          <h2>Auction state</h2>
          {auction ? (
            <dl>
              <dt>Title</dt>
              <dd>{auction.title}</dd>
              <dt>Seller</dt>
              <dd>{auction.seller}</dd>
              <dt>Token</dt>
              <dd>{auction.token}</dd>
              <dt>Deadline</dt>
              <dd>{auction.deadline}</dd>
              <dt>Highest bid</dt>
              <dd>{String(auction.highest_bid)}</dd>
              <dt>Highest bidder</dt>
              <dd>{auction.highest_bidder || 'None'}</dd>
              <dt>Status</dt>
              <dd>
                {auction.canceled
                  ? 'Canceled'
                  : auction.finalized
                    ? 'Finalized'
                    : 'Open'}
              </dd>
            </dl>
          ) : (
            <p className="empty">Read an auction to view its latest state.</p>
          )}
        </section>
      </section>
    </main>
  )
}

export default App
