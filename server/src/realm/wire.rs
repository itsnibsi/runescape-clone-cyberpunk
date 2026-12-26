use super::proto::RealmMsg;
use std::io;

const MAX_FRAME: usize = 16 * 1024 * 1024;

/// Encode a realm message as a length-prefixed frame.
pub fn encode(msg: &RealmMsg) -> Result<Vec<u8>, io::Error> {
    let body = serde_json::to_vec(msg)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    if body.len() > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "realm frame too large",
        ));
    }
    let len = u32::try_from(body.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "realm frame too large"))?;
    let mut out = Vec::with_capacity(4 + body.len());
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&body);
    Ok(out)
}

/// Decode one length-prefixed frame from `buf`. Returns the message and bytes consumed.
pub fn decode(buf: &[u8]) -> Result<Option<(RealmMsg, usize)>, io::Error> {
    if buf.len() < 4 {
        return Ok(None);
    }
    let len = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if len > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "realm frame too large",
        ));
    }
    let total = 4 + len;
    if buf.len() < total {
        return Ok(None);
    }
    let msg: RealmMsg = serde_json::from_slice(&buf[4..total])
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    Ok(Some((msg, total)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::realm::proto::{REALM_PROTO, RealmMsg};

    #[test]
    fn frame_round_trips() {
        let msg = RealmMsg::Hello {
            proto: REALM_PROTO,
            region_id: "west".into(),
            squares: vec![(-1, 0), (0, 0)],
            token: "secret".into(),
        };
        let bytes = encode(&msg).unwrap();
        let (got, used) = decode(&bytes).unwrap().unwrap();
        assert_eq!(got, msg);
        assert_eq!(used, bytes.len());
    }

    #[test]
    fn partial_frame_waits() {
        let msg = RealmMsg::Disconnect {
            session: 7,
            reason: "bye".into(),
        };
        let bytes = encode(&msg).unwrap();
        assert!(decode(&bytes[..3]).unwrap().is_none());
        assert!(decode(&bytes[..bytes.len() - 1]).unwrap().is_none());
    }

    #[test]
    fn forwarded_frames_round_trip() {
        let msg = RealmMsg::ServerFrame {
            session: 42,
            bytes: vec![1, 2, 3, 4, 5],
        };
        let bytes = encode(&msg).unwrap();
        let (got, _) = decode(&bytes).unwrap().unwrap();
        assert_eq!(got, msg);
    }
}
