use color_eyre::eyre::{bail, ensure};

const MIN_PACKET_SIZE_BYTE: usize = 5; // must have headers
const MAX_PACKET_SIZE_BYTE: usize = 2000; // headers+payload

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
#[repr(u8)]
pub enum PacketKind {
    Data = 0xff,
    Ack = 0xfe,
    Fin = 0xfd,
}

impl TryFrom<u8> for PacketKind {
    type Error = color_eyre::eyre::Error;
    fn try_from(value: u8) -> color_eyre::Result<PacketKind> {
        match value {
            0xff => Ok(PacketKind::Data),
            0xfe => Ok(PacketKind::Ack),
            0xfd => Ok(PacketKind::Fin),
            ..0xfd => bail!("Not supported packet type"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Packet {
    Data { seq: u32, payload: Vec<u8> },
    Ack { ack: u32 },
    Fin { seq: u32 }, // seq here means offset of the last byte
}

impl Packet {
    pub fn encode(&self) -> color_eyre::Result<Vec<u8>> {
        let mut bytes = vec![];
        match self {
            Packet::Data { seq, payload } => {
                bytes.push(PacketKind::Data as u8);
                bytes.extend_from_slice(&seq.to_be_bytes());
                bytes.extend_from_slice(payload.as_slice());
            }
            Packet::Ack { ack } => {
                bytes.push(PacketKind::Ack as u8);
                bytes.extend_from_slice(&ack.to_be_bytes());
            }
            Packet::Fin { seq } => {
                bytes.push(PacketKind::Fin as u8);
                bytes.extend_from_slice(&seq.to_be_bytes());
            }
        };
        Ok(bytes)
    }

    fn validate_raw_packet(bytes: &[u8]) -> color_eyre::Result<()> {
        ensure!(
            MAX_PACKET_SIZE_BYTE >= bytes.len() && bytes.len() >= MIN_PACKET_SIZE_BYTE,
            "Accepted packet size should be in {}-{} range, but got {}",
            MIN_PACKET_SIZE_BYTE,
            MAX_PACKET_SIZE_BYTE,
            bytes.len()
        );
        let packet_type_raw = bytes[0];
        match PacketKind::try_from(packet_type_raw)? {
            PacketKind::Data => {
                ensure!(
                    bytes.len() > MIN_PACKET_SIZE_BYTE,
                    "Data packet must contain at least 1 byte of data except headers"
                );
            }
            PacketKind::Ack => {
                ensure!(
                    bytes.len() == MIN_PACKET_SIZE_BYTE,
                    "Ack packet must not contain payload"
                );
            }
            PacketKind::Fin => {
                ensure!(
                    bytes.len() == MIN_PACKET_SIZE_BYTE,
                    "Fin packet must not contain payload"
                );
            }
        }
        Ok(())
    }

    pub fn decode(bytes: &[u8]) -> color_eyre::Result<Self> {
        Self::validate_raw_packet(bytes)?;
        let packet_type_in_wire = PacketKind::try_from(bytes[0])?;
        let ack_or_seq = u32::from_be_bytes(bytes[1..5].try_into()?);
        Ok(match packet_type_in_wire {
            PacketKind::Data => Packet::Data {
                seq: ack_or_seq,
                payload: bytes[5..].to_vec(),
            },
            PacketKind::Ack => Packet::Ack { ack: ack_or_seq },
            PacketKind::Fin => Packet::Fin { seq: ack_or_seq },
        })
    }
}
