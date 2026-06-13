# Stub

> Mint event tickets as compressed NFTs on Solana, sell them in USDG, and verify entry by scanning the attendee's wallet at the door.

**Stub** is an on-chain event ticketing tool for event organizers and their attendees — built for independent and mid-size organizers who get squeezed by high platform fees and have no reliable way to stop fraud at the door.

## Problem

Online event tickets are trivially duplicated — screenshotted, forwarded, or counterfeited — and organizers have no verifiable record of who actually owns a ticket. Resale and scalping happen entirely off-platform with zero organizer control. Existing crypto-ticketing demos stop at "mint an NFT" and ignore the part that actually matters: **verifying entry at the gate.**

## Solution

- **Compressed NFT tickets.** Each ticket is issued as a compressed NFT (cNFT). State compression keeps per-ticket minting cost near-zero — essential when an event issues thousands of tickets.
- **USDG primary sale.** Tickets are sold in USDG, giving organizers stable, low-fee settlement.
- **Gate check-in (the core).** At the door, a verifier scans the attendee's wallet, confirms ticket ownership on-chain, and marks the ticket used so it cannot be reused.
- **Transfer with resale cap.** Tickets remain transferable with an optional organizer-set resale price cap to discourage scalping while allowing legitimate resale.

## Why Solana

State compression makes minting thousands of tickets economically viable, and fast on-chain ownership verification makes gate check-in practical in real time. The combination is what makes Stub work on Solana specifically and impractical elsewhere.

## Repository Structure

```
stub/
├── programs/
│   └── stub/              # Anchor program: ticket lifecycle, check-in, resale cap
│       └── src/
├── app/
│   ├── web/               # Organizer dashboard + attendee purchase (USDG)
│   │   └── src/
│   └── verifier/          # Gate check-in app: scan wallet, verify, mark used
│       └── src/
└── docs/
    └── ARCHITECTURE.md    # System design, ticket lifecycle, on-chain state
```

## Milestones

| # | Milestone | Target |
|---|-----------|--------|
| M1 | cNFT ticket minting (devnet) | 2026-06-30 |
| M2 | USDG primary sale | 2026-07-15 |
| M3 | Gate check-in flow (core differentiator) | 2026-07-31 |
| M4 | Transfer + resale cap | 2026-08-10 |
| M5 | Mainnet pilot, one event end-to-end | 2026-08-15 |

## Status

Early build — funded by the Superteam Agentic Engineering Grant. Designed and scaffolded with an agentic-engineering workflow (see project application).

## License

MIT
