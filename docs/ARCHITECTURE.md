# Stub — Architecture

## Overview

Stub has three components:

1. **On-chain program** (`programs/stub`) — owns ticket lifecycle state and enforces rules.
2. **Web app** (`app/web`) — organizers create events and mint ticket batches; attendees buy in USDG.
3. **Verifier app** (`app/verifier`) — runs at the gate; scans a wallet, verifies ownership on-chain, marks the ticket used.

## Ticket lifecycle

```
created ──mint──▶ issued ──sale(USDG)──▶ owned ──transfer(≤ cap)──▶ owned
                                            │
                                       check-in (gate)
                                            ▼
                                          used  (cannot be re-scanned)
```

## On-chain state (draft)

- **Event** — organizer, name, ticket supply, resale price cap, treasury (USDG).
- **Ticket** — compressed NFT (cNFT) under the event's Merkle tree.
- **Check-in record** — marks a ticket `used`; prevents reuse at the gate.

## Compressed NFTs

Tickets are minted as cNFTs via state compression so per-ticket cost stays near-zero at scale (thousands of tickets per event). Ownership and validity are verified on-chain at check-in time.

## Payments

Primary sales settle in **USDG**. Resale is allowed up to an organizer-set price cap to discourage scalping.

## Open questions / next steps

- Merkle tree sizing per event vs. shared tree.
- Check-in proof: wallet signature challenge vs. session token at the gate.
- Offline / poor-connectivity fallback for door scanning.
