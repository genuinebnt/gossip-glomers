use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

pub static NODE_ID: OnceLock<String> = OnceLock::new();

#[derive(Debug, Serialize, Deserialize)]
pub struct Message {
    src: String,
    dest: String,
    body: MessageBody,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MessageBody {
    #[serde(skip_serializing_if = "Option::is_none", default)]
    in_reply_to: Option<usize>,
    #[serde(flatten)]
    payload: MessagePayload,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum MessagePayload {
    Init {
        msg_id: usize,
        node_id: String,
        node_ids: Vec<String>,
    },
    InitOk {},
    Echo {
        msg_id: usize,
        echo: String,
    },
    EchoOk {
        msg_id: usize,
        echo: String,
    },
    Generate {
        msg_id: usize,
    },
    GenerateOk {
        id: String,
    },
}

pub fn process_message(message: serde_json::Value) -> Result<Value, String> {
    let message = Message::deserialize(message).expect("failed to deserialize message");

    match message.body.payload {
        MessagePayload::Echo { msg_id, echo, .. } => {
            let reply = Message {
                src: message.dest,
                dest: message.src,
                body: MessageBody {
                    in_reply_to: Some(msg_id),
                    payload: MessagePayload::EchoOk { msg_id, echo },
                },
            };

            Ok(serde_json::to_value(reply).expect("failed to serialize echo response"))
        }
        MessagePayload::Init {
            msg_id, node_id, ..
        } => {
            NODE_ID.set(node_id).unwrap();
            let reply = Message {
                src: message.dest,
                dest: message.src,
                body: MessageBody {
                    in_reply_to: Some(msg_id),
                    payload: MessagePayload::InitOk {},
                },
            };
            Ok(serde_json::to_value(reply).expect("failed to parse init ok"))
        }
        MessagePayload::Generate { msg_id } => {
            let reply = Message {
                src: message.dest,
                dest: message.src,
                body: MessageBody {
                    in_reply_to: Some(msg_id),
                    payload: MessagePayload::GenerateOk {
                        id: format!("{}:{}", msg_id, NODE_ID.get().unwrap()),
                    },
                },
            };
            Ok(serde_json::to_value(reply).expect("failed to parse reply"))
        }
        _ => Err("invalid request".to_string()),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn echo_request_returns_echo_ok() {
        let request = json!({
            "src": "c1",
            "dest": "n1",
            "body": {
                "type": "echo",
                "msg_id": 1,
                "echo": "Please echo 35"
            }
        });

        let reply = process_message(request).unwrap();

        let expected = json!({
          "src": "n1",
          "dest": "c1",
          "body": {
            "type": "echo_ok",
            "msg_id": 1,
            "in_reply_to": 1,
            "echo": "Please echo 35"
          }
        });

        assert_eq!(reply, expected);
    }

    #[test]
    fn init_request_returns_init_ok_response() {
        let request = json!({
          "src": "c1",
          "dest": "n1",
          "body": {
            "type": "init",
            "msg_id":   1,
            "node_id":  "n3",
            "node_ids": ["n1", "n2", "n3"]}
        });

        let got = process_message(request).unwrap();
        let expected = json!({
          "src": "n1",
          "dest": "c1",
          "body": {
            "type": "init_ok",
            "in_reply_to": 1}
        });

        assert_eq!(expected, got);
    }
}
