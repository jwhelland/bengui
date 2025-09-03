use serde::{Deserialize, Serialize, de::DeserializeOwned};

pub const PROTOCOL_ID: u64 = 0x1122334455667788;
pub const SERVER_ADDR: &str = "127.0.0.1:5000";

#[derive(Debug, Serialize, Deserialize)]
pub enum ClientCommand {
    SetVelocity { entity_id: u32, vel: [f32; 2] },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ServerMessage {
    PositionUpdate(Vec<(u32, [f32; 2])>),
}

pub fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    bincode::serialize(value).expect("bincode serialize")
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    bincode::deserialize(bytes).ok()
}
