use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

static NODE_ID: OnceLock<String> = OnceLock::new();

#[derive(Debug, Serialize, Deserialize)]
pub struct Message {
    src: String,
    dest: String,
    body: MessageBody,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageBody {
    Init {
        r#type: String,
        msg_id: u32,
        node_id: String,
        node_ids: Vec<String>,
    },
    InitOK {
        r#type: String,
        in_reply_to: u32,
    },
    Echo {
        r#type: String,
        msg_id: u32,
        echo: String,
        in_reply_to: Option<u32>,
    },
}

pub fn process_message(message: serde_json::Value) -> Result<Value, String> {
    let message = Message::deserialize(message).expect("failed to deserialize message");

    match message.body {
        MessageBody::Echo { msg_id, echo, .. } => {
            let response = Message {
                src: message.dest,
                dest: message.src,
                body: MessageBody::Echo {
                    r#type: "echo_ok".to_string(),
                    msg_id,
                    echo,
                    in_reply_to: Some(msg_id),
                },
            };

            Ok(serde_json::to_value(response).expect("failed to serialize echo response"))
        }
        MessageBody::Init {
            msg_id, node_id, ..
        } => {
            NODE_ID.set(node_id).unwrap();
            let init_ok = Message {
                src: message.dest,
                dest: message.src,
                body: MessageBody::InitOK {
                    r#type: "init_ok".to_string(),
                    in_reply_to: msg_id,
                },
            };
            Ok(serde_json::to_value(init_ok).expect("failed to parse init ok"))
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
            "type":     "init",
            "msg_id":   1,
            "node_id":  "n3",
            "node_ids": ["n1", "n2", "n3"]}
        });

        let got = process_message(request).unwrap();
        let expected = json!({
          "src": "n1",
          "dest": "c1",
          "body": {
            "type":     "init_ok",
            "in_reply_to": 1}
        });

        assert_eq!(expected, got);
    }
}
