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
            ..0xfd => bail!("Unsupported packet type: {:#04x}", value),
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

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn encode_decode_all_packet_types() {
        let packets = vec![
            Packet::Data {
                seq: 1000,
                payload: vec![1, 2],
            },
            Packet::Ack { ack: 1000 },
            Packet::Fin { seq: 1000 },
        ];
        for packet in packets {
            assert_eq!(
                packet,
                Packet::decode(&packet.encode().unwrap()).unwrap(),
                "encode decode unequal for {:#?}",
                packet
            );
        }
    }

    #[test]
    fn golden_bytes_all_packet_types() {
        let packets_raw_be = vec![
            vec![0xff, 0x11, 0x40, 0x10, 0x15, 0x96], // Data Packet
            vec![0xfe, 0x80, 0x2f, 0xfe, 0xc2],       // Ack Packet
            vec![0xfd, 0xa4, 0xef, 0x3b, 0x3e],       // Fin Packet
        ];

        let expected_packets = vec![
            Packet::Data {
                seq: 289411093,
                payload: vec![150],
            },
            Packet::Ack { ack: 2150629058 },
            Packet::Fin { seq: 2767141694 },
        ];

        for (packet_raw_be, packet) in packets_raw_be.into_iter().zip(expected_packets.into_iter())
        {
            assert_eq!(Packet::decode(&packet_raw_be).unwrap(), packet);
            assert_eq!(packet.encode().unwrap(), packet_raw_be);
        }
    }

    #[test]
    fn unknown_type_byte_decode_rejected() {
        let packet_raw_be = &[0x30, 0x01, 0x01, 0x01, 0x01];

        assert!(Packet::decode(packet_raw_be).is_err());
    }

    #[test]
    fn data_packet_without_payload_rejected() {
        let packet_raw_be = &[0xff, 0x01, 0x01, 0x01, 0x01];

        assert!(Packet::decode(packet_raw_be).is_err());
    }

    #[test]
    fn extra_byte_in_data_packet_header_goes_into_payload() {
        let packet_raw_be = &[0xff, 0x01, 0x01, 0x01, 0x01, 0x01];
        let packet = Packet::Data {
            seq: 16843009,
            payload: vec![0x01],
        };

        assert_eq!(Packet::decode(packet_raw_be).unwrap(), packet);
    }

    #[test]
    fn extra_byte_in_ack_packet_header_rejected() {
        let packet_raw_be = &[0xfe, 0x01, 0x01, 0x01, 0x01, 0x01];

        assert!(Packet::decode(packet_raw_be).is_err());
    }

    #[test]
    fn extra_byte_in_fin_packet_header_rejected() {
        let packet_raw_be = &[0xfd, 0x01, 0x01, 0x01, 0x01, 0x01];

        assert!(Packet::decode(packet_raw_be).is_err());
    }

    #[test]
    fn shorter_than_min_packet_size_decode_rejected() {
        let packet_raw_be = &[0xff];

        assert!(Packet::decode(packet_raw_be).is_err());
    }

    #[test]
    fn bigger_than_max_packet_size_decode_rejected() {
        let header_raw_be = [0xff, 0x01, 0x01, 0x01, 0x01].as_slice();
        let data_raw = [0xfe_u8; 1996].as_slice();

        let packet_raw_be = [header_raw_be, data_raw].concat();
        assert!(Packet::decode(&packet_raw_be).is_err());
    }
}
