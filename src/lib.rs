//! Interface definitions for Mist, the planned traffic privacy layer.
//!
//! Nothing here hides or protects traffic. The crate contains no
//! obfuscation, padding or cryptography, on purpose: see docs/roadmap.md.

use std::fmt;

/// Version of [`PacketTransform`]. Any incompatible change increases it.
pub const INTERFACE_VERSION: u32 = 1;

/// A reversible change to packets that are already encrypted.
///
/// Implementations sit between an encrypted tunnel and the network. They
/// receive ciphertext only, must not be relied on for confidentiality or
/// integrity, and must treat every input to [`decode`](Self::decode) as
/// hostile.
pub trait PacketTransform {
    /// The most bytes that [`encode`](Self::encode) can add to a packet. The
    /// tunnel subtracts this from its MTU.
    fn max_overhead(&self) -> usize;

    /// Appends the encoded form of `packet` to `out`.
    ///
    /// On error, `out` is unchanged and the caller drops the packet. It must
    /// never send the packet without encoding it.
    fn encode(&mut self, packet: &[u8], out: &mut Vec<u8>) -> Result<(), TransformError>;

    /// Appends the original packet to `out`.
    ///
    /// On error, `out` is unchanged and the caller drops the input.
    fn decode(&mut self, wire: &[u8], out: &mut Vec<u8>) -> Result<(), TransformError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransformError {
    /// The packet cannot be encoded within the size limit.
    TooLarge,
    /// The received data is not valid for this transform.
    Malformed,
}

impl fmt::Display for TransformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "the packet is too large",
            Self::Malformed => "the received data is malformed",
        })
    }
}

impl std::error::Error for TransformError {}

#[cfg(test)]
mod tests {
    use super::*;

    /// A one-byte marker. It shows that the interface is usable, nothing more.
    struct Marker;

    impl PacketTransform for Marker {
        fn max_overhead(&self) -> usize {
            1
        }

        fn encode(&mut self, packet: &[u8], out: &mut Vec<u8>) -> Result<(), TransformError> {
            out.push(0);
            out.extend_from_slice(packet);
            Ok(())
        }

        fn decode(&mut self, wire: &[u8], out: &mut Vec<u8>) -> Result<(), TransformError> {
            match wire {
                [0, packet @ ..] => {
                    out.extend_from_slice(packet);
                    Ok(())
                }
                _ => Err(TransformError::Malformed),
            }
        }
    }

    #[test]
    fn a_transform_can_meet_the_contract() {
        let mut transform: Box<dyn PacketTransform> = Box::new(Marker);
        for packet in [&b""[..], b"packet"] {
            let (mut wire, mut decoded) = (vec![], vec![]);
            transform.encode(packet, &mut wire).unwrap();
            assert!(wire.len() <= packet.len() + transform.max_overhead());
            transform.decode(&wire, &mut decoded).unwrap();
            assert_eq!(decoded, packet);
        }
        let mut out = vec![7];
        assert_eq!(
            transform.decode(b"\x01", &mut out),
            Err(TransformError::Malformed)
        );
        assert_eq!(out, [7]);
    }
}
