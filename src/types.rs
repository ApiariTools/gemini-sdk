//! Protocol types for the Gemini CLI exec --json JSONL output.

use serde::{Deserialize, Serialize};

/// A single JSONL event read from gemini exec --json stdout.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Event {
    #[serde(rename = "thread.started")]
    ThreadStarted { thread_id: String },

    #[serde(rename = "turn.started")]
    TurnStarted,

    #[serde(rename = "turn.completed")]
    TurnCompleted {
        #[serde(default)]
        usage: Option<Usage>,
    },

    #[serde(rename = "turn.failed")]
    TurnFailed {
        #[serde(default)]
        usage: Option<Usage>,
        #[serde(default)]
        error: Option<ThreadError>,
    },

    #[serde(rename = "item.started")]
    ItemStarted { item: Item },

    #[serde(rename = "item.updated")]
    ItemUpdated { item: Item },

    #[serde(rename = "item.completed")]
    ItemCompleted { item: Item },

    #[serde(rename = "token_count")]
    TokenCount {
        #[serde(default)]
        input_tokens: u64,
        #[serde(default)]
        cached_input_tokens: u64,
        #[serde(default)]
        output_tokens: u64,
    },

    #[serde(rename = "error")]
    Error {
        #[serde(default)]
        message: Option<String>,
    },

    #[serde(other)]
    Unknown,
}

/// An item within a gemini execution turn.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Item {
    AgentMessage {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        text: Option<String>,
    },

    Reasoning {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        text: Option<String>,
    },

    CommandExecution {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        command: Option<String>,
        #[serde(default)]
        aggregated_output: Option<String>,
        #[serde(default)]
        exit_code: Option<i32>,
        #[serde(default)]
        status: Option<String>,
    },

    FileChange {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        changes: Vec<FileUpdateChange>,
        #[serde(default)]
        status: Option<String>,
    },

    ToolCall {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        tool: Option<String>,
        #[serde(default)]
        status: Option<String>,
    },

    WebSearch {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        query: Option<String>,
    },

    TodoList {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        items: Vec<TodoItem>,
    },

    Error {
        #[serde(default)]
        id: Option<String>,
        #[serde(default)]
        message: Option<String>,
    },

    #[serde(other)]
    Unknown,
}

/// Token usage statistics.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub cached_input_tokens: u64,
    #[serde(default)]
    pub total_tokens: u64,
}

/// Error information from a failed turn.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreadError {
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
}

/// A single file change.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileUpdateChange {
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default)]
    pub old_content: Option<String>,
    #[serde(default)]
    pub new_content: Option<String>,
}

/// A single todo item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub completed: bool,
}

impl Event {
    pub fn is_thread_started(&self) -> bool {
        matches!(self, Event::ThreadStarted { .. })
    }

    pub fn is_turn_completed(&self) -> bool {
        matches!(self, Event::TurnCompleted { .. })
    }

    pub fn is_turn_failed(&self) -> bool {
        matches!(self, Event::TurnFailed { .. })
    }

    pub fn is_error(&self) -> bool {
        matches!(self, Event::Error { .. })
    }

    pub fn is_item_completed(&self) -> bool {
        matches!(self, Event::ItemCompleted { .. })
    }

    pub fn item(&self) -> Option<&Item> {
        match self {
            Event::ItemStarted { item }
            | Event::ItemUpdated { item }
            | Event::ItemCompleted { item } => Some(item),
            _ => None,
        }
    }
}

impl Item {
    pub fn id(&self) -> Option<&str> {
        match self {
            Item::AgentMessage { id, .. }
            | Item::Reasoning { id, .. }
            | Item::CommandExecution { id, .. }
            | Item::FileChange { id, .. }
            | Item::ToolCall { id, .. }
            | Item::WebSearch { id, .. }
            | Item::TodoList { id, .. }
            | Item::Error { id, .. } => id.as_deref(),
            Item::Unknown => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Item::AgentMessage { text, .. } | Item::Reasoning { text, .. } => text.as_deref(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize_thread_started() {
        let json = r#"{"type":"thread.started","thread_id":"t123"}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        assert!(event.is_thread_started());
    }

    #[test]
    fn test_deserialize_turn_started() {
        let json = r#"{"type":"turn.started"}"#;
        let _: Event = serde_json::from_str(json).unwrap();
    }

    #[test]
    fn test_deserialize_turn_completed() {
        let json = r#"{"type":"turn.completed","usage":{"input_tokens":100,"output_tokens":50}}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        assert!(event.is_turn_completed());
    }

    #[test]
    fn test_deserialize_turn_failed() {
        let json = r#"{"type":"turn.failed","error":{"message":"err"}}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        assert!(event.is_turn_failed());
    }

    #[test]
    fn test_deserialize_item_started() {
        let json = r#"{"type":"item.started","item":{"type":"agent_message","text":"hi"}}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        assert!(event.item().is_some());
    }

    #[test]
    fn test_deserialize_item_completed() {
        let json =
            r#"{"type":"item.completed","item":{"type":"agent_message","id":"m1","text":"hello"}}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        assert!(event.is_item_completed());
        if let Some(item) = event.item() {
            assert_eq!(item.id(), Some("m1"));
            assert_eq!(item.text(), Some("hello"));
        }
    }

    #[test]
    fn test_deserialize_token_count() {
        let json = r#"{"type":"token_count","input_tokens":200,"output_tokens":100}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        match event {
            Event::TokenCount {
                input_tokens,
                output_tokens,
                ..
            } => {
                assert_eq!(input_tokens, 200);
                assert_eq!(output_tokens, 100);
            }
            _ => panic!("wrong event type"),
        }
    }

    #[test]
    fn test_deserialize_error() {
        let json = r#"{"type":"error","message":"something broke"}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        assert!(event.is_error());
    }

    #[test]
    fn test_deserialize_unknown() {
        let json = r#"{"type":"future.event"}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        assert!(matches!(event, Event::Unknown));
    }

    #[test]
    fn test_item_command_execution() {
        let json = r#"{"type":"item.completed","item":{"type":"command_execution","command":"ls","exit_code":0}}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        match event {
            Event::ItemCompleted {
                item:
                    Item::CommandExecution {
                        command, exit_code, ..
                    },
            } => {
                assert_eq!(command.as_deref(), Some("ls"));
                assert_eq!(exit_code, Some(0));
            }
            _ => panic!("wrong item type"),
        }
    }

    #[test]
    fn test_item_file_change() {
        let json = r#"{"type":"item.completed","item":{"type":"file_change","changes":[{"file_path":"a.txt"}]}}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        match event {
            Event::ItemCompleted {
                item: Item::FileChange { changes, .. },
            } => {
                assert_eq!(changes.len(), 1);
            }
            _ => panic!("wrong item type"),
        }
    }

    #[test]
    fn test_item_tool_call() {
        let json = r#"{"type":"item.completed","item":{"type":"tool_call","tool":"bash"}}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        assert!(event.is_item_completed());
    }

    #[test]
    fn test_item_reasoning() {
        let json = r#"{"type":"item.started","item":{"type":"reasoning","text":"thinking"}}"#;
        let event: Event = serde_json::from_str(json).unwrap();
        if let Some(item) = event.item() {
            assert_eq!(item.text(), Some("thinking"));
        }
    }
}
