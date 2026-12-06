//! Versioned handshake: the client opens with [`Hello`], the server answers with [`HelloReply`].

use super::PROTOCOL_VERSION;
use serde::{Deserialize, Serialize};

/// First message from a client.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub protocol_version: u16,
    /// Free-form client identifier for logs, such as the display name and build.
    pub client_name: String,
}

/// Server answer to [`Hello`]. A mismatch is followed by a disconnect.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HelloReply {
    Accepted { server_version: u16 },
    VersionMismatch { server_version: u16 },
}

/// Decide the reply to a client's hello.
pub fn negotiate(hello: &Hello) -> HelloReply {
    if hello.protocol_version == PROTOCOL_VERSION {
        HelloReply::Accepted {
            server_version: PROTOCOL_VERSION,
        }
    } else {
        HelloReply::VersionMismatch {
            server_version: PROTOCOL_VERSION,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hello(version: u16) -> Hello {
        Hello {
            protocol_version: version,
            client_name: "test".into(),
        }
    }

    #[test]
    fn matching_version_is_accepted() {
        assert_eq!(
            negotiate(&hello(PROTOCOL_VERSION)),
            HelloReply::Accepted {
                server_version: PROTOCOL_VERSION
            }
        );
    }

    #[test]
    fn newer_or_older_client_is_rejected_with_server_version() {
        for v in [PROTOCOL_VERSION + 1, PROTOCOL_VERSION - 1, 0, u16::MAX] {
            assert_eq!(
                negotiate(&hello(v)),
                HelloReply::VersionMismatch {
                    server_version: PROTOCOL_VERSION
                },
                "client version {v}"
            );
        }
    }
}
