//! Serialization (postcard) and length-prefixed framing.
//!
//! A frame is a `u32` little-endian payload length followed by the payload. Lengths above [`MAX_FRAME_BYTES`]
//! are rejected as soon as the 4-byte prefix is read, before any payload is buffered.

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Largest accepted frame payload.
pub const MAX_FRAME_BYTES: usize = 64 * 1024;

/// Encoding, decoding or framing failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CodecError {
    #[error("postcard: {0}")]
    Postcard(#[from] postcard::Error),
    #[error("{0} unexpected trailing bytes after message")]
    TrailingBytes(usize),
    #[error("frame of {0} bytes exceeds the {MAX_FRAME_BYTES} byte limit")]
    FrameTooLarge(usize),
}

/// Serialize `msg` to postcard bytes (no framing).
pub fn encode<T: Serialize>(msg: &T) -> Result<Vec<u8>, CodecError> {
    Ok(postcard::to_stdvec(msg)?)
}

/// Deserialize one message; the whole slice must be consumed.
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, CodecError> {
    let (msg, rest) = postcard::take_from_bytes(bytes)?;
    if rest.is_empty() {
        Ok(msg)
    } else {
        Err(CodecError::TrailingBytes(rest.len()))
    }
}

/// Serialize `msg` and prepend the length prefix.
pub fn encode_frame<T: Serialize>(msg: &T) -> Result<Vec<u8>, CodecError> {
    let payload = encode(msg)?;
    if payload.len() > MAX_FRAME_BYTES {
        return Err(CodecError::FrameTooLarge(payload.len()));
    }
    let prefix =
        u32::try_from(payload.len()).map_err(|_| CodecError::FrameTooLarge(payload.len()))?;
    let mut frame = Vec::with_capacity(PREFIX_BYTES + payload.len());
    frame.extend_from_slice(&prefix.to_le_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}

const PREFIX_BYTES: usize = 4;

/// Accumulates bytes from a stream and yields complete frame payloads.
///
/// After any `Err` from [`FrameBuffer::next_frame`] the stream is out of sync: drop the connection.
#[derive(Default, Debug)]
pub struct FrameBuffer {
    buf: Vec<u8>,
}

impl FrameBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Append bytes read from the transport.
    pub fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    /// Next complete frame payload, `Ok(None)` if more bytes are needed.
    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, CodecError> {
        let Some(prefix) = self.buf.first_chunk::<PREFIX_BYTES>() else {
            return Ok(None);
        };
        let len = u32::from_le_bytes(*prefix) as usize;
        if len > MAX_FRAME_BYTES {
            return Err(CodecError::FrameTooLarge(len));
        }
        if self.buf.len() < PREFIX_BYTES + len {
            return Ok(None);
        }
        let payload = self.buf[PREFIX_BYTES..PREFIX_BYTES + len].to_vec();
        self.buf.drain(..PREFIX_BYTES + len);
        Ok(Some(payload))
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;
    use crate::inventory::ItemStack;
    use crate::protocol::RecoveryCache;
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};

    fn client_messages() -> Vec<ClientMessage> {
        vec![
            ClientMessage::Hello(Hello {
                protocol_version: PROTOCOL_VERSION,
                client_name: "abc".into(),
            }),
            ClientMessage::RecoverCache { run: true },
            ClientMessage::Ping { nonce: 7 },
            ClientMessage::Ping { nonce: u32::MAX },
            ClientMessage::WalkTo {
                x: -1,
                y: 2,
                run: true,
            },
            ClientMessage::WalkTo {
                x: i32::MIN,
                y: i32::MAX,
                run: false,
            },
            ClientMessage::Login {
                name: "Mara Voss".into(),
            },
        ]
    }

    fn welcome() -> ServerMessage {
        ServerMessage::Welcome {
            player_id: 1,
            tick: 7,
            position: TileCoord::new(32, 32, 0),
        }
    }

    /// A `Sync` with one mover taking `steps` steps east from (32, 32).
    fn sync(steps: i32, run: bool) -> ServerMessage {
        ServerMessage::Sync {
            tick: 7,
            moves: vec![EntityMove {
                id: 1,
                steps: (1..=steps).map(|i| TileCoord::new(32 + i, 32, 0)).collect(),
                pace: Pace::of_run(run),
            }],
        }
    }

    fn visibility(entered: u32, left: u32) -> ServerMessage {
        ServerMessage::Visibility {
            tick: 7,
            entered: (0..entered)
                .map(|i| EntityState {
                    id: 2 + i,
                    position: TileCoord::new(33 + i32::try_from(i).unwrap(), 32, 0),
                    kind: EntityKind::Player {
                        name: format!("P{i}"),
                    },
                })
                .collect(),
            left: (0..left).map(|i| 3 + i).collect(),
        }
    }

    fn server_messages() -> Vec<ServerMessage> {
        vec![
            ServerMessage::HelloReply(HelloReply::Accepted { server_version: 1 }),
            ServerMessage::HelloReply(HelloReply::VersionMismatch { server_version: 1 }),
            ServerMessage::Pong { nonce: 9 },
            ServerMessage::Exhausted {
                added: vec![(4, TileCoord::new(-3, 9, 1))],
                removed: vec![(5, TileCoord::new(3, 9, 0))],
            },
            ServerMessage::Departing {
                to: TileCoord::new(-3, 9, 1),
                ticks: 6,
            },
            ServerMessage::WindUp {
                entity: 7,
                at: TileCoord::new(-3, 9, 1),
                ticks: 18,
            },
            ServerMessage::RecoveryCache { cache: None },
            ServerMessage::RecoveryCache {
                cache: Some(RecoveryCache {
                    position: TileCoord::new(3, -4, -1),
                    items: vec![ItemStack { item: 5, count: 6 }],
                    ticks_left: 600,
                }),
            },
            ServerMessage::Disconnect {
                reason: DisconnectReason::VersionMismatch,
            },
            ServerMessage::Disconnect {
                reason: DisconnectReason::ProtocolError,
            },
            ServerMessage::Disconnect {
                reason: DisconnectReason::ServerShutdown,
            },
            welcome(),
            sync(0, false),
            sync(1, false),
            sync(2, true),
            visibility(0, 0),
            visibility(1, 1),
            visibility(3, 0),
            ServerMessage::LoginReply(LoginReply::Accepted { fingerprint: 5 }),
            ServerMessage::LoginReply(LoginReply::Rejected(LoginRejection::InvalidName)),
            ServerMessage::LoginReply(LoginReply::Rejected(LoginRejection::AlreadyLoggedIn)),
            ServerMessage::LoginReply(LoginReply::Rejected(LoginRejection::DataUnreadable)),
            ServerMessage::LoginReply(LoginReply::Rejected(LoginRejection::ServerBusy)),
        ]
    }

    #[test]
    fn every_message_round_trips() {
        for m in client_messages() {
            assert_eq!(decode::<ClientMessage>(&encode(&m).unwrap()).unwrap(), m);
        }
        for m in server_messages() {
            assert_eq!(decode::<ServerMessage>(&encode(&m).unwrap()).unwrap(), m);
        }
    }

    /// Guards the wire format: if these change, bump `PROTOCOL_VERSION` or fix the accidental change.
    #[test]
    fn golden_bytes() {
        // The version byte is 2 since protocol 2 (login and names). Changing it here is deliberate, not accidental.
        let hello = ClientMessage::Hello(Hello {
            protocol_version: 2,
            client_name: "abc".into(),
        });
        assert_eq!(encode(&hello).unwrap(), [0, 2, 3, b'a', b'b', b'c']);
        assert_eq!(encode(&ClientMessage::Ping { nonce: 7 }).unwrap(), [1, 7]);
        assert_eq!(
            encode(&ClientMessage::WalkTo {
                x: -1,
                y: 2,
                run: true
            })
            .unwrap(),
            [2, 1, 4, 1]
        );
        assert_eq!(encode(&ServerMessage::Pong { nonce: 9 }).unwrap(), [1, 9]);
        let stats = ServerMessage::DevStats {
            tick_avg_us: 5,
            tick_max_us: 300,
        };
        let bytes = encode(&stats).unwrap();
        assert_eq!(bytes[1..], [5, 172, 2]);
        assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), stats);
    }

    /// Variants appended in protocol 1 (after `Disconnect`, index 2): `Welcome` = 3, `Sync` = 4.
    #[test]
    fn golden_bytes_welcome_and_sync() {
        // index, player_id, tick, x (zigzag 64), y (zigzag 64), plane
        assert_eq!(encode(&welcome()).unwrap(), [3, 1, 7, 64, 64, 0]);
        // index, tick, #moves, id, #steps, (x, y, plane) * 2, run
        assert_eq!(
            encode(&sync(2, true)).unwrap(),
            [4, 7, 1, 1, 2, 66, 64, 0, 68, 64, 0, 1]
        );
    }

    /// `Visibility` is the next appended `ServerMessage` variant: index 5, after `Sync` = 4.
    #[test]
    fn golden_bytes_visibility() {
        // index, tick, #entered, id, x (zigzag 66), y (64), plane, kind (Player, protocol 4), name, #left, id
        assert_eq!(
            encode(&visibility(1, 1)).unwrap(),
            [5, 7, 1, 2, 66, 64, 0, 0, 2, b'P', b'0', 1, 3]
        );
        assert_eq!(encode(&visibility(0, 0)).unwrap(), [5, 7, 0, 0]);
    }

    /// Protocol 2 appends `ClientMessage::Login` (index 3) and `ServerMessage::LoginReply` (index 6).
    #[test]
    fn golden_bytes_login() {
        assert_eq!(
            encode(&ClientMessage::Login { name: "Bob".into() }).unwrap(),
            [3, 3, b'B', b'o', b'b']
        );
        // index, Accepted, fingerprint (protocol 3)
        assert_eq!(
            encode(&ServerMessage::LoginReply(LoginReply::Accepted {
                fingerprint: 5
            }))
            .unwrap(),
            [6, 0, 5]
        );
        // index, Rejected, reason index (AlreadyLoggedIn = 1)
        assert_eq!(
            encode(&ServerMessage::LoginReply(LoginReply::Rejected(
                LoginRejection::AlreadyLoggedIn
            )))
            .unwrap(),
            [6, 1, 1]
        );
    }

    /// Protocol 47 appends `SetAutoRetaliate`.
    #[test]
    fn golden_bytes_auto_retaliate() {
        let last = encode(&ClientMessage::Goodbye).unwrap()[0];
        let off = ClientMessage::SetAutoRetaliate { on: false };
        let bytes = encode(&off).unwrap();
        assert_eq!(bytes, [last + 1, 0]);
        assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), off);
    }

    /// Protocol 46 appends what running a server for strangers needs.
    #[test]
    fn golden_bytes_running_a_realm() {
        let banned = ServerMessage::LoginReply(LoginReply::Banned {
            seconds_left: Some(5),
            why: "no".into(),
        });
        let bytes = encode(&banned).unwrap();
        // LoginReply = 6, Banned = 2, Some, 5, the words.
        assert_eq!(bytes, [6, 2, 1, 5, 2, b'n', b'o']);
        assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), banned);
        // The last of protocol 45 in each direction, and what follows it.
        let last = encode(&ClientMessage::ExchangeClose).unwrap()[0];
        assert_eq!(encode(&ClientMessage::Goodbye).unwrap(), [last + 1]);
        let last = encode(&ServerMessage::ExchangeClosed).unwrap()[0] + 1;
        let queued = ServerMessage::Queued { place: 7 };
        assert_eq!(encode(&queued).unwrap(), [last + 1, 7]);
        let cut = ServerMessage::Disconnect {
            reason: DisconnectReason::TakenOver,
        };
        assert_eq!(encode(&cut).unwrap(), [2, 3]);
        let off = ServerMessage::PutOff { text: "no".into() };
        let bytes = encode(&off).unwrap();
        assert_eq!(bytes, [last + 2, 2, b'n', b'o']);
        assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), off);
        let cut = ServerMessage::Disconnect {
            reason: DisconnectReason::PutOff,
        };
        assert_eq!(encode(&cut).unwrap(), [2, 4]);
    }

    /// Protocol 40 appends `SignIn`, `ChannelChat` (after `WindUp`) and the reasons a server with accounts refuses.
    #[test]
    fn golden_bytes_accounts_and_channels() {
        use crate::protocol::{Channel, Password};
        let sign_in = ClientMessage::SignIn {
            name: "Bob".into(),
            password: Password("pw".into()),
            create: true,
        };
        let skip = encode(&ClientMessage::SkipArrival).unwrap()[0];
        assert_eq!(
            encode(&sign_in).unwrap(),
            [skip + 1, 3, b'B', b'o', b'b', 2, b'p', b'w', 1]
        );
        assert!(!format!("{sign_in:?}").contains("pw"), "never in a log");
        let exhausted = encode(&ServerMessage::Exhausted {
            added: Vec::new(),
            removed: Vec::new(),
        })
        .unwrap()[0];
        assert_eq!(
            encode(&ServerMessage::ChannelChat {
                channel: Channel::WhisperFrom,
                name: "Al".into(),
                text: "hi".into(),
            })
            .unwrap(),
            [exhausted + 2, 2, 2, b'A', b'l', 2, b'h', b'i']
        );
        assert_eq!(
            encode(&LoginRejection::ServerFull).unwrap(),
            [10],
            "append only"
        );
    }

    /// Protocol 43 appends `Parry` (after `Dodge`), `WindUpWide` and `ParryWait` (after `Strides`), a kind of hit and two effects.
    #[test]
    fn golden_bytes_answers() {
        use crate::protocol::{Effect, HitKind};
        let dodge = encode(&ClientMessage::Dodge).unwrap()[0];
        assert_eq!(encode(&ClientMessage::Parry).unwrap(), [dodge + 1]);
        let strides = encode(&ServerMessage::Strides {
            tick: 0,
            strides: Vec::new(),
        })
        .unwrap()[0];
        let wide = ServerMessage::WindUpWide {
            entity: 1,
            at: TileCoord::new(32, 32, 0),
            ticks: 18,
            reach: 1,
        };
        let bytes = encode(&wide).unwrap();
        assert_eq!(bytes, [strides + 1, 1, 64, 64, 0, 18, 1]);
        assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), wide);
        assert_eq!(
            encode(&ServerMessage::ParryWait { ticks: 30 }).unwrap(),
            [strides + 2, 30]
        );
        assert_eq!(encode(&HitKind::Parried).unwrap(), [5]);
        assert_eq!(encode(&Effect::Parrying).unwrap(), [3]);
        assert_eq!(encode(&Effect::Open).unwrap(), [4]);
    }

    /// Protocol 44 appends the trade intents (after `Parry`), and `Trade` and `TradeClosed` (after `ParryWait`).
    #[test]
    fn golden_bytes_trade() {
        use crate::inventory::SlotItem;
        use crate::protocol::TradeStage;
        let parry = encode(&ClientMessage::Parry).unwrap()[0];
        let asked = [
            (
                ClientMessage::TradeRequest { entity: 7 },
                vec![parry + 1, 7],
            ),
            (
                ClientMessage::TradeOffer {
                    slot: 2,
                    item: 9,
                    amount: 5,
                },
                vec![parry + 2, 2, 9, 5],
            ),
            (
                ClientMessage::TradeWithdraw {
                    slot: 2,
                    item: 9,
                    amount: 1,
                },
                vec![parry + 3, 2, 9, 1],
            ),
            (
                ClientMessage::TradeAccept { revision: 3 },
                vec![parry + 4, 3],
            ),
            (ClientMessage::TradeDecline, vec![parry + 5]),
        ];
        for (msg, bytes) in asked {
            assert_eq!(encode(&msg).unwrap(), bytes, "{msg:?}");
            assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), msg);
        }
        let wait = encode(&ServerMessage::ParryWait { ticks: 0 }).unwrap()[0];
        let offered = SlotItem {
            slot: 1,
            item: 9,
            count: 5,
        };
        let trade = ServerMessage::Trade {
            with: "Al".into(),
            revision: 2,
            stage: TradeStage::Confirm,
            mine: vec![offered],
            theirs: Vec::new(),
            marked: vec![4],
            accepted: true,
            they_accepted: false,
        };
        let bytes = encode(&trade).unwrap();
        assert_eq!(
            bytes,
            [wait + 1, 2, b'A', b'l', 2, 1, 1, 1, 9, 5, 0, 1, 4, 1, 0]
        );
        assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), trade);
        assert_eq!(
            encode(&ServerMessage::TradeClosed { done: true }).unwrap(),
            [wait + 2, 1]
        );
    }

    /// Protocol 45 appends the Exchange intents (after `TradeDecline`) and messages (after `TradeClosed`).
    #[test]
    fn golden_bytes_exchange() {
        use crate::protocol::ExchangeOffer;
        let decline = encode(&ClientMessage::TradeDecline).unwrap()[0];
        let asked = [
            (
                ClientMessage::ExchangePlace {
                    slot: 1,
                    buying: true,
                    item: 9,
                    amount: 5,
                    price: 3,
                },
                vec![decline + 1, 1, 1, 9, 5, 3],
            ),
            (
                ClientMessage::ExchangeCancel { slot: 2 },
                vec![decline + 2, 2],
            ),
            (
                ClientMessage::ExchangeCollect { slot: 2 },
                vec![decline + 3, 2],
            ),
            (ClientMessage::ExchangeAsk { item: 9 }, vec![decline + 4, 9]),
            (ClientMessage::ExchangeClose, vec![decline + 5]),
        ];
        for (msg, bytes) in asked {
            assert_eq!(encode(&msg).unwrap(), bytes, "{msg:?}");
            assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), msg);
        }
        let closed = encode(&ServerMessage::TradeClosed { done: true }).unwrap()[0];
        let offer = ExchangeOffer {
            slot: 1,
            buying: false,
            item: 9,
            price: 3,
            quantity: 5,
            traded: 2,
            items: 0,
            scrip: 6,
            off: false,
        };
        let told = [
            (
                ServerMessage::ExchangeOpened {
                    slots: 6,
                    offers: vec![offer],
                },
                vec![closed + 1, 6, 1, 1, 0, 9, 3, 5, 2, 0, 6, 0],
            ),
            (
                ServerMessage::Exchange { offers: Vec::new() },
                vec![closed + 2, 0],
            ),
            (ServerMessage::ExchangeClosed, vec![closed + 3]),
            (
                ServerMessage::ExchangePrices {
                    item: 9,
                    guide: 4,
                    last: Some(3),
                    volume: 7,
                    limit: 10,
                    bought: 1,
                },
                vec![closed + 4, 9, 4, 1, 3, 7, 10, 1],
            ),
        ];
        for (msg, bytes) in told {
            assert_eq!(encode(&msg).unwrap(), bytes, "{msg:?}");
            assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), msg);
        }
    }

    /// Protocol 4 appends the interaction intents (4, 5), `GameMessage` (7) and `RunEnergy` (8), and NPC entities.
    #[test]
    fn golden_bytes_interaction() {
        let talk = ClientMessage::InteractNpc {
            entity: 1,
            option: 0,
            run: true,
        };
        assert_eq!(encode(&talk).unwrap(), [4, 1, 0, 1]);
        let salvage = ClientMessage::InteractObject {
            object: 3,
            x: -1,
            y: 2,
            option: 1,
            run: false,
        };
        assert_eq!(encode(&salvage).unwrap(), [5, 3, 1, 4, 1, 0]);
        let said = ServerMessage::GameMessage {
            text: "Hi".into(),
            speaker: Some(1),
        };
        assert_eq!(encode(&said).unwrap(), [7, 2, b'H', b'i', 1, 1]);
        let energy = ServerMessage::RunEnergy { energy: 10 };
        assert_eq!(encode(&energy).unwrap(), [8, 10]);
        let npc = EntityState {
            id: 1,
            position: TileCoord::new(32, 32, 0),
            kind: EntityKind::Npc { npc: 4 },
        };
        assert_eq!(encode(&npc).unwrap(), [1, 64, 64, 0, 1, 4]);
        for m in [talk, salvage] {
            assert_eq!(decode::<ClientMessage>(&encode(&m).unwrap()).unwrap(), m);
        }
        for m in [said, energy] {
            assert_eq!(decode::<ServerMessage>(&encode(&m).unwrap()).unwrap(), m);
        }
    }

    /// Protocol 9 appends `ClientMessage::SetLayout` (index 7) and `ServerMessage::Layout` (index 9).
    #[test]
    fn golden_bytes_layout() {
        let set = ClientMessage::SetLayout {
            layout: "ab".into(),
        };
        assert_eq!(encode(&set).unwrap(), [7, 2, b'a', b'b']);
        let kept = ServerMessage::Layout {
            layout: "ab".into(),
        };
        assert_eq!(encode(&kept).unwrap(), [9, 2, b'a', b'b']);
        assert_eq!(
            decode::<ClientMessage>(&encode(&set).unwrap()).unwrap(),
            set
        );
        assert_eq!(
            decode::<ServerMessage>(&encode(&kept).unwrap()).unwrap(),
            kept
        );
    }

    /// Protocol 10 appends `ClientMessage::Say` (index 8) and `ServerMessage::Chat` (index 10).
    #[test]
    fn golden_bytes_chat() {
        let say = ClientMessage::Say { text: "Hi".into() };
        assert_eq!(encode(&say).unwrap(), [8, 2, b'H', b'i']);
        let heard = ServerMessage::Chat {
            speaker: 1,
            name: "Bo".into(),
            text: "Hi".into(),
        };
        assert_eq!(
            encode(&heard).unwrap(),
            [10, 1, 2, b'B', b'o', 2, b'H', b'i']
        );
        assert_eq!(
            decode::<ClientMessage>(&encode(&say).unwrap()).unwrap(),
            say
        );
        assert_eq!(
            decode::<ServerMessage>(&encode(&heard).unwrap()).unwrap(),
            heard
        );
    }

    /// Protocol 11 appends the item intents (9 to 12), `Inventory` (11) and `GroundItems` (12).
    #[test]
    fn golden_bytes_items() {
        use crate::inventory::SlotItem;
        let intents = [
            (ClientMessage::MoveItem { from: 1, to: 2 }, vec![9, 1, 2]),
            (ClientMessage::DropItem { slot: 3 }, vec![10, 3]),
            (
                ClientMessage::PickUp {
                    ground: 4,
                    run: true,
                },
                vec![11, 4, 1],
            ),
            (
                ClientMessage::UseItem {
                    slot: 5,
                    on: UseTarget::Npc(6),
                    run: false,
                },
                vec![12, 5, 1, 6, 0],
            ),
        ];
        for (msg, bytes) in intents {
            assert_eq!(encode(&msg).unwrap(), bytes);
            assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), msg);
        }
        let carried = ServerMessage::Inventory {
            items: vec![SlotItem {
                slot: 2,
                item: 7,
                count: 3,
            }],
        };
        assert_eq!(encode(&carried).unwrap(), [11, 1, 2, 7, 3]);
        let lying = ServerMessage::GroundItems {
            added: vec![GroundItem {
                id: 1,
                position: TileCoord::new(32, 32, 0),
                item: 7,
                count: 3,
            }],
            removed: vec![9],
        };
        assert_eq!(encode(&lying).unwrap(), [12, 1, 1, 64, 64, 0, 7, 3, 1, 9]);
    }

    /// Protocol 12 appends `Equip` (13), `Unequip` (14), `Equipment` (13) and `Appearance` (14).
    #[test]
    fn golden_bytes_equipment() {
        use crate::inventory::SlotItem;
        for (msg, bytes) in [
            (ClientMessage::Equip { slot: 3 }, vec![13, 3]),
            (ClientMessage::Unequip { slot: 5 }, vec![14, 5]),
        ] {
            assert_eq!(encode(&msg).unwrap(), bytes);
            assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), msg);
        }
        let worn = ServerMessage::Equipment {
            items: vec![SlotItem {
                slot: 5,
                item: 7,
                count: 1,
            }],
        };
        assert_eq!(encode(&worn).unwrap(), [13, 1, 5, 7, 1]);
        let looks = ServerMessage::Appearance {
            entity: 2,
            worn: vec![7, 9],
        };
        assert_eq!(encode(&looks).unwrap(), [14, 2, 2, 7, 9]);
    }

    /// Protocol 13 appends the bank: client 15 to 20, server 15 to 17.
    #[test]
    fn golden_bytes_bank() {
        use crate::inventory::SlotItem;
        for (msg, bytes) in [
            (
                ClientMessage::Deposit { slot: 3, amount: 5 },
                vec![15, 3, 5],
            ),
            (ClientMessage::DepositWorn { slot: 5 }, vec![16, 5]),
            (ClientMessage::DepositAll { worn: true }, vec![17, 1]),
            (
                ClientMessage::Withdraw {
                    slot: 200,
                    item: 7,
                    amount: u32::MAX,
                },
                vec![18, 200, 7, 255, 255, 255, 255, 15],
            ),
            (
                ClientMessage::BankMove {
                    from: 1,
                    to: 2,
                    item: 7,
                },
                vec![19, 1, 2, 7],
            ),
            (ClientMessage::BankClose, vec![20]),
            (
                ClientMessage::BankEquip { slot: 4, item: 7 },
                vec![21, 4, 7],
            ),
        ] {
            assert_eq!(encode(&msg).unwrap(), bytes);
            assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), msg);
        }
        let items = vec![SlotItem {
            slot: 0,
            item: 7,
            count: 3,
        }];
        for (msg, bytes) in [
            (
                ServerMessage::BankOpened {
                    items: items.clone(),
                },
                vec![15, 1, 0, 7, 3],
            ),
            (ServerMessage::Bank { items }, vec![16, 1, 0, 7, 3]),
            (ServerMessage::BankClosed, vec![17]),
        ] {
            assert_eq!(encode(&msg).unwrap(), bytes);
        }
    }

    /// Protocol 14 appends the shop: client 22 to 24, server 18 to 20.
    #[test]
    fn golden_bytes_shop() {
        use crate::inventory::SlotItem;
        for (msg, bytes) in [
            (
                ClientMessage::Buy {
                    slot: 3,
                    item: 7,
                    amount: 5,
                },
                vec![22, 3, 7, 5],
            ),
            (
                ClientMessage::Sell {
                    slot: 27,
                    item: 7,
                    amount: u32::MAX,
                },
                vec![23, 27, 7, 255, 255, 255, 255, 15],
            ),
            (ClientMessage::ShopClose, vec![24]),
        ] {
            assert_eq!(encode(&msg).unwrap(), bytes);
            assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), msg);
        }
        let items = vec![SlotItem {
            slot: 0,
            item: 7,
            count: 0,
        }];
        for (msg, bytes) in [
            (
                ServerMessage::ShopOpened {
                    shop: 1,
                    items: items.clone(),
                },
                vec![18, 1, 1, 0, 7, 0],
            ),
            (ServerMessage::Shop { items }, vec![19, 1, 0, 7, 0]),
            (ServerMessage::ShopClosed, vec![20]),
        ] {
            assert_eq!(encode(&msg).unwrap(), bytes);
        }
    }

    /// Protocol 16 appends conversations: client 25 to 27, server 22 to 24.
    #[test]
    fn golden_bytes_dialogue() {
        for (msg, bytes) in [
            (ClientMessage::DialogueContinue { seq: 3 }, vec![25, 3]),
            (
                ClientMessage::DialogueChoose {
                    seq: 300,
                    option: 4,
                },
                vec![26, 172, 2, 4],
            ),
            (ClientMessage::DialogueClose, vec![27]),
            (
                ClientMessage::Make {
                    recipe: 3,
                    amount: 5,
                },
                vec![28, 3, 5],
            ),
            (ClientMessage::MakeClose, vec![29]),
            (ClientMessage::Eat { slot: 3 }, vec![30, 3]),
        ] {
            assert_eq!(encode(&msg).unwrap(), bytes);
            assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), msg);
        }
        for (msg, bytes) in [
            (
                ServerMessage::DialogueSay {
                    speaker: 1,
                    seq: 2,
                    text: "a".into(),
                },
                vec![22, 1, 2, 1, b'a'],
            ),
            (
                ServerMessage::DialogueOptions {
                    speaker: 1,
                    seq: 2,
                    options: vec!["b".into()],
                },
                vec![23, 1, 2, 1, 1, b'b'],
            ),
            (ServerMessage::DialogueClosed, vec![24]),
            (
                ServerMessage::Vars {
                    values: vec![(3, -1)],
                },
                vec![34, 1, 3, 1],
            ),
            (ServerMessage::Stats { xp: vec![5, 0] }, vec![25, 2, 5, 0]),
            (
                ServerMessage::XpGained {
                    skill: 2,
                    amount: 15,
                },
                vec![26, 2, 15],
            ),
            (
                ServerMessage::Working {
                    entity: 1,
                    at: None,
                },
                vec![27, 1, 0],
            ),
            (ServerMessage::MakeOpened { station: 9 }, vec![28, 9]),
            (ServerMessage::MakeClosed, vec![29]),
            (
                ServerMessage::Facing {
                    entity: 1,
                    at: TileCoord::new(33, 32, 0),
                },
                vec![30, 1, 66, 64, 0],
            ),
            (
                ServerMessage::Teleported {
                    at: TileCoord::new(20, 15, 0),
                },
                vec![31, 40, 30, 0],
            ),
            (
                ServerMessage::Health {
                    entity: 2,
                    current: 40,
                    max: 100,
                },
                vec![32, 2, 40, 100],
            ),
            (
                ServerMessage::Hit {
                    attacker: 2,
                    target: 7,
                    damage: 12,
                },
                vec![33, 2, 7, 12],
            ),
        ] {
            assert_eq!(encode(&msg).unwrap(), bytes);
        }
    }

    #[test]
    fn sync_with_no_moves_round_trips() {
        let m = ServerMessage::Sync {
            tick: u64::MAX,
            moves: Vec::new(),
        };
        assert_eq!(decode::<ServerMessage>(&encode(&m).unwrap()).unwrap(), m);
    }

    #[test]
    fn frame_has_little_endian_length_prefix() {
        let frame = encode_frame(&ClientMessage::Ping { nonce: 7 }).unwrap();
        assert_eq!(frame, [2, 0, 0, 0, 1, 7]);
    }

    #[test]
    fn frame_split_across_pushes() {
        let frame = encode_frame(&ClientMessage::Ping { nonce: 300 }).unwrap();
        let mut fb = FrameBuffer::new();
        for b in &frame[..frame.len() - 1] {
            fb.push(&[*b]);
            assert_eq!(fb.next_frame().unwrap(), None);
        }
        fb.push(&frame[frame.len() - 1..]);
        let payload = fb.next_frame().unwrap().unwrap();
        assert_eq!(
            decode::<ClientMessage>(&payload).unwrap(),
            ClientMessage::Ping { nonce: 300 }
        );
        assert_eq!(fb.next_frame().unwrap(), None);
    }

    #[test]
    fn several_frames_in_one_push() {
        let msgs = client_messages();
        let mut bytes = Vec::new();
        for m in &msgs {
            bytes.extend(encode_frame(m).unwrap());
        }
        let mut fb = FrameBuffer::new();
        fb.push(&bytes);
        let mut out = Vec::new();
        while let Some(p) = fb.next_frame().unwrap() {
            out.push(decode::<ClientMessage>(&p).unwrap());
        }
        assert_eq!(out, msgs);
    }

    #[test]
    fn oversize_prefix_is_rejected_before_payload_arrives() {
        let mut fb = FrameBuffer::new();
        fb.push(&(u32::try_from(MAX_FRAME_BYTES).unwrap() + 1).to_le_bytes());
        assert_eq!(
            fb.next_frame(),
            Err(CodecError::FrameTooLarge(MAX_FRAME_BYTES + 1))
        );
        let mut fb = FrameBuffer::new();
        fb.push(&[0xFF; 4]);
        assert!(matches!(fb.next_frame(), Err(CodecError::FrameTooLarge(_))));
    }

    #[test]
    fn frame_at_the_limit_is_accepted() {
        let mut fb = FrameBuffer::new();
        fb.push(&u32::try_from(MAX_FRAME_BYTES).unwrap().to_le_bytes());
        assert_eq!(fb.next_frame().unwrap(), None); // waiting for payload, not an error
    }

    #[test]
    fn encode_frame_rejects_oversize_messages() {
        let big = ClientMessage::Hello(Hello {
            protocol_version: 1,
            client_name: "x".repeat(MAX_FRAME_BYTES),
        });
        assert!(matches!(
            encode_frame(&big),
            Err(CodecError::FrameTooLarge(_))
        ));
    }

    #[test]
    fn truncated_payloads_error() {
        for m in client_messages() {
            let bytes = encode(&m).unwrap();
            for n in 0..bytes.len() {
                assert!(
                    decode::<ClientMessage>(&bytes[..n]).is_err(),
                    "{m:?} cut to {n}"
                );
            }
        }
    }

    #[test]
    fn trailing_bytes_error() {
        let mut bytes = encode(&ClientMessage::Ping { nonce: 7 }).unwrap();
        bytes.push(0);
        assert_eq!(
            decode::<ClientMessage>(&bytes),
            Err(CodecError::TrailingBytes(1))
        );
    }

    #[test]
    fn unknown_variant_errors() {
        assert!(decode::<ClientMessage>(&[200, 0]).is_err());
    }

    #[test]
    fn random_garbage_never_panics() {
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..2000 {
            let len = rng.random_range(0..64);
            let bytes: Vec<u8> = (0..len).map(|_| rng.random()).collect();
            let _ = decode::<ClientMessage>(&bytes);
            let _ = decode::<ServerMessage>(&bytes);
            let mut fb = FrameBuffer::new();
            fb.push(&bytes);
            while let Ok(Some(_)) = fb.next_frame() {}
        }
    }
    /// Protocol 34 appends `Departing` after `DialogueChoices`.
    #[test]
    fn golden_bytes_departing() {
        let last = encode(&ServerMessage::DialogueChoices {
            speaker: 0,
            seq: 0,
            options: vec![],
        })
        .unwrap()[0];
        let notice = ServerMessage::Departing {
            to: TileCoord::new(1, 2, 0),
            ticks: 6,
        };
        assert_eq!(encode(&notice).unwrap(), vec![last + 1, 2, 4, 0, 6]);
        assert_eq!(
            decode::<ServerMessage>(&encode(&notice).unwrap()).unwrap(),
            notice
        );
    }

    /// Protocol 41 appends `Steer`, and `Steered`, `PutBack` and `Strides` after `ChannelChat`.
    #[test]
    fn golden_bytes_steering() {
        use crate::protocol::Stride;
        use crate::steer::Spot;
        let to = Spot { x: 300, y: -1 };
        let skip = encode(&ClientMessage::SkipArrival).unwrap()[0];
        let steer = ClientMessage::Steer {
            seq: 5,
            turn: 1,
            to,
            facing: 64,
        };
        assert_eq!(encode(&steer).unwrap(), [skip + 2, 5, 1, 0xD8, 4, 1, 64]);
        assert_eq!(encode(&ClientMessage::Dodge).unwrap(), [skip + 3]);
        let exhausted = encode(&ServerMessage::Exhausted {
            added: Vec::new(),
            removed: Vec::new(),
        })
        .unwrap()[0];
        let steered = encode(&ServerMessage::Steered { seq: 5 }).unwrap();
        assert_eq!(steered, [exhausted + 3, 5]);
        let back = encode(&ServerMessage::PutBack { to }).unwrap();
        assert_eq!(back, [exhausted + 4, 0xD8, 4, 1]);
        let stride = Stride {
            id: 7,
            to,
            facing: 64,
        };
        let strides = ServerMessage::Strides {
            tick: 9,
            strides: vec![stride],
        };
        let bytes = encode(&strides).unwrap();
        assert_eq!(bytes, [exhausted + 5, 9, 1, 7, 0xD8, 4, 1, 64]);
    }

    /// Protocol 39 appends `WindUp` after `Exhausted`.
    #[test]
    fn golden_bytes_wind_up() {
        let last = encode(&ServerMessage::Exhausted {
            added: Vec::new(),
            removed: Vec::new(),
        })
        .unwrap()[0];
        let msg = ServerMessage::WindUp {
            entity: 7,
            at: TileCoord::new(1, 2, 0),
            ticks: 18,
        };
        assert_eq!(encode(&msg).unwrap(), vec![last + 1, 7, 2, 4, 0, 18]);
    }

    /// Protocol 32 appends `HitKinded` and `DialogueChoices` after `RideStarted`, and the kinds in their own order.
    #[test]
    fn golden_bytes_hit_kinds_and_choices() {
        let last = encode(&ServerMessage::RideStarted {
            entity: 0,
            at: TileCoord::new(0, 0, 0),
            ahead: TileCoord::new(0, 0, 0),
            to: String::new(),
            steps: 0,
        })
        .unwrap()[0];
        let hit = ServerMessage::HitKinded {
            attacker: 2,
            target: 7,
            damage: 12,
            kind: HitKind::Guarded,
        };
        assert_eq!(encode(&hit).unwrap(), vec![last + 1, 2, 7, 12, 2]);
        let choices = ServerMessage::DialogueChoices {
            speaker: 1,
            seq: 2,
            options: vec![
                DialogueOption {
                    text: "b".into(),
                    locked: None,
                },
                DialogueOption {
                    text: "c".into(),
                    locked: Some("d".into()),
                },
            ],
        };
        assert_eq!(
            encode(&choices).unwrap(),
            vec![last + 2, 1, 2, 2, 1, b'b', 0, 1, b'c', 1, 1, b'd']
        );
        for (i, kind) in [
            HitKind::Hit,
            HitKind::Miss,
            HitKind::Guarded,
            HitKind::Sure,
            HitKind::OverTime,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(encode(&kind).unwrap(), vec![u8::try_from(i).unwrap()]);
        }
        for msg in [hit, choices] {
            assert_eq!(
                decode::<ServerMessage>(&encode(&msg).unwrap()).unwrap(),
                msg
            );
        }
    }

    /// Protocol 24 appends `ClientMessage::SetCombatStyle`.
    #[test]
    fn golden_bytes_combat_style() {
        let set = ClientMessage::SetCombatStyle { style: 2 };
        let bytes = encode(&set).unwrap();
        assert_eq!(bytes[1..], [2]);
        assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), set);
    }

    /// Protocol 37 adds the shot to `CartStarted` and appends `ClientMessage::SkipArrival`.
    #[test]
    fn golden_bytes_arrival_shots() {
        let skip = ClientMessage::SkipArrival;
        let bytes = encode(&skip).unwrap();
        assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), skip);
        let cart = ServerMessage::CartStarted {
            entity: 3,
            at: TileCoord::new(-566, 46, 0),
            ahead: TileCoord::new(-565, 46, 0),
            to: "The junction".into(),
            steps: 62,
            shot: 1,
        };
        let bytes = encode(&cart).unwrap();
        assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), cart);
    }

    /// Protocol 31 appends the Line tram's messages.
    #[test]
    fn golden_bytes_tram() {
        let ride = ClientMessage::Ride { stop: 5 };
        let bytes = encode(&ride).unwrap();
        assert_eq!(bytes[1..], [5]);
        assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), ride);
        for msg in [
            ServerMessage::Departures {
                name: "The junction".into(),
                x: 40,
                y: -12,
                stops: vec![Stop {
                    object: 9,
                    name: "The cokeworks".into(),
                    distance: 240,
                    x: 300,
                    y: 45,
                    known: true,
                }],
            },
            ServerMessage::RideStarted {
                entity: 3,
                at: TileCoord::new(40, 45, 0),
                ahead: TileCoord::new(41, 45, 0),
                to: "Pleasant Acres".into(),
                steps: 433,
            },
        ] {
            let bytes = encode(&msg).unwrap();
            assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), msg);
        }
    }

    /// Protocol 29 appends riding; protocol 30 takes `GetOff` away again.
    #[test]
    fn golden_bytes_riding() {
        let on = ServerMessage::Riding {
            entity: 7,
            on: true,
        };
        let bytes = encode(&on).unwrap();
        assert_eq!(bytes[1..], [7, 1]);
        assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), on);
    }

    /// Protocol 27 appends implants.
    #[test]
    fn golden_bytes_implants() {
        let cell = ClientMessage::UseCell { slot: 2 };
        let bytes = encode(&cell).unwrap();
        assert_eq!(bytes[1..], [2]);
        assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), cell);
        for msg in [
            ServerMessage::Implants { items: Vec::new() },
            ServerMessage::Charge { percent: 85 },
        ] {
            let bytes = encode(&msg).unwrap();
            assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), msg);
        }
    }

    /// Protocol 26 appends abilities.
    #[test]
    fn golden_bytes_abilities() {
        let press = ClientMessage::UseAbility { ability: 3 };
        let bytes = encode(&press).unwrap();
        assert_eq!(bytes[1..], [3]);
        assert_eq!(decode::<ClientMessage>(&bytes).unwrap(), press);
        for msg in [
            ServerMessage::Adrenaline { percent: 50 },
            ServerMessage::Cooldowns {
                global: 18,
                abilities: vec![(2, 60)],
            },
            ServerMessage::AbilityQueued {
                next: Some(4),
                armed: None,
            },
            ServerMessage::AbilityRefused {
                ability: 4,
                why: "Not ready yet.".into(),
            },
            ServerMessage::Effect {
                entity: 1,
                effect: Effect::Stunned,
                ticks: 30,
            },
        ] {
            let bytes = encode(&msg).unwrap();
            assert_eq!(decode::<ServerMessage>(&bytes).unwrap(), msg);
        }
    }
}
