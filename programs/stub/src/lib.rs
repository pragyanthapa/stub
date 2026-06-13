// Stub — on-chain event ticketing program (scaffold)
//
// Owns the ticket lifecycle: event creation, cNFT ticket minting,
// USDG primary sale, gate check-in (mark used), and capped resale transfer.
//
// This is an initial scaffold. Instruction handlers are stubbed and will be
// implemented across milestones M1–M5 (see ../../../README.md).

use anchor_lang::prelude::*;

declare_id!("Stub1111111111111111111111111111111111111");

#[program]
pub mod stub {
    use super::*;

    /// M1: create an event and its ticket Merkle tree.
    pub fn create_event(_ctx: Context<CreateEvent>) -> Result<()> {
        // TODO(M1): initialize Event account, supply, resale cap, USDG treasury.
        Ok(())
    }

    /// M1: mint a compressed NFT ticket under the event tree.
    pub fn mint_ticket(_ctx: Context<MintTicket>) -> Result<()> {
        // TODO(M1): mint cNFT into event Merkle tree.
        Ok(())
    }

    /// M2: purchase a ticket, settling in USDG.
    pub fn buy_ticket(_ctx: Context<BuyTicket>) -> Result<()> {
        // TODO(M2): transfer USDG to treasury, deliver cNFT to buyer.
        Ok(())
    }

    /// M3: verify ownership at the gate and mark the ticket used.
    pub fn check_in(_ctx: Context<CheckIn>) -> Result<()> {
        // TODO(M3): verify cNFT ownership, write check-in record, prevent reuse.
        Ok(())
    }

    /// M4: transfer a ticket, enforcing the organizer's resale price cap.
    pub fn transfer_ticket(_ctx: Context<TransferTicket>) -> Result<()> {
        // TODO(M4): enforce resale cap, move cNFT to new owner.
        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateEvent {}

#[derive(Accounts)]
pub struct MintTicket {}

#[derive(Accounts)]
pub struct BuyTicket {}

#[derive(Accounts)]
pub struct CheckIn {}

#[derive(Accounts)]
pub struct TransferTicket {}
