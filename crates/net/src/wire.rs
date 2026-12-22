//! Trames : longueur sur 4 octets, puis le message.

use anyhow::{Result, ensure};
use iroh::endpoint::{RecvStream, SendStream};

pub async fn write(out: &mut SendStream, payload: &[u8]) -> Result<()> {
    out.write_all(&(payload.len() as u32).to_le_bytes()).await?;
    out.write_all(payload).await?;
    Ok(())
}

/// La taille annoncée est contrôlée avant toute réservation de mémoire.
pub async fn read(input: &mut RecvStream, max: usize) -> Result<Vec<u8>> {
    let mut len = [0u8; 4];
    input.read_exact(&mut len).await?;
    let len = u32::from_le_bytes(len) as usize;
    ensure!(len <= max, "message de {len} octets refusé");
    let mut payload = vec![0u8; len];
    input.read_exact(&mut payload).await?;
    Ok(payload)
}
