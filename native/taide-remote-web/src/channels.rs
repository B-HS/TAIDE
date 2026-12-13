use std::collections::{BTreeMap, VecDeque};

use serde_json::Value;
use taide_remote_wire::REMOTE_CHANNEL_PREFIX;
use taide_remote_wire::client::Delivery;

const MAX_PENDING_FRAMES: usize = 256;

/// Identifier allocated for one channel subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChannelId(u32);

impl ChannelId {
    pub fn get(self) -> u32 {
        self.0
    }
}

/// Payload received on a channel frame.
#[derive(Debug, Clone, PartialEq)]
pub enum ChannelMessage {
    Json(Value),
    Binary(Vec<u8>),
}

/// Event delivered to a channel subscriber in index order.
#[derive(Debug, Clone, PartialEq)]
pub enum ChannelEvent {
    Message { index: u32, message: ChannelMessage },
    End { index: u32 },
}

/// Allocated channel id together with the `__CHANNEL__:<id>` command argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelSubscription {
    id: ChannelId,
    argument: String,
}

impl ChannelSubscription {
    pub fn id(&self) -> ChannelId {
        self.id
    }

    pub fn argument(&self) -> &str {
        &self.argument
    }
}

struct Subscription {
    next_index: u32,
    pending: BTreeMap<u32, ChannelMessage>,
    end_index: Option<u32>,
    events: VecDeque<ChannelEvent>,
    ended: bool,
}

impl Subscription {
    fn new() -> Self {
        Self {
            next_index: 0,
            pending: BTreeMap::new(),
            end_index: None,
            events: VecDeque::new(),
            ended: false,
        }
    }

    fn push(&mut self, index: u32, message: ChannelMessage) {
        if self.ended || index < self.next_index {
            return;
        }
        if index > self.next_index {
            if !self.pending.contains_key(&index) && self.pending.len() >= MAX_PENDING_FRAMES {
                self.overflow();
                return;
            }
            self.pending.insert(index, message);
            return;
        }
        self.events
            .push_back(ChannelEvent::Message { index, message });
        self.next_index = self.next_index.saturating_add(1);
        self.drain_pending();
    }

    fn end(&mut self, index: u32) {
        if self.ended || index < self.next_index {
            return;
        }
        self.end_index = Some(index);
        self.drain_pending();
    }

    fn overflow(&mut self) {
        self.pending.clear();
        self.end_index = None;
        self.ended = true;
        self.events.push_back(ChannelEvent::End {
            index: self.next_index,
        });
    }

    fn drain_pending(&mut self) {
        while !self.ended {
            let Some(message) = self.pending.remove(&self.next_index) else {
                break;
            };
            let index = self.next_index;
            self.events
                .push_back(ChannelEvent::Message { index, message });
            self.next_index = self.next_index.saturating_add(1);
        }
        if let Some(end) = self.end_index
            && !self.ended
            && self.next_index == end
        {
            self.ended = true;
            self.events.push_back(ChannelEvent::End { index: end });
        }
    }

    fn is_finished(&self) -> bool {
        self.ended && self.events.is_empty()
    }
}

/// Subscriber-side access to the shell's channel registry.
pub trait ChannelRegistry {
    fn drain_channel(&mut self, id: ChannelId) -> Vec<ChannelEvent>;
    fn close_channel(&mut self, id: ChannelId);
}

impl ChannelRegistry for Channels {
    fn drain_channel(&mut self, id: ChannelId) -> Vec<ChannelEvent> {
        self.drain(id)
    }

    fn close_channel(&mut self, id: ChannelId) {
        let _ = self.close(id);
    }
}

/// Routes channel deliveries into ordered per-channel subscriber queues.
pub struct Channels {
    next_id: Option<u32>,
    subscriptions: BTreeMap<u32, Subscription>,
}

impl Default for Channels {
    fn default() -> Self {
        Self::new()
    }
}

impl Channels {
    pub fn new() -> Self {
        Self {
            next_id: Some(1),
            subscriptions: BTreeMap::new(),
        }
    }

    /// Allocates a new channel id and registers its subscriber queue.
    pub fn open(&mut self) -> Option<ChannelSubscription> {
        let id = self.next_id?;
        self.next_id = id.checked_add(1);
        self.subscriptions.insert(id, Subscription::new());
        Some(ChannelSubscription {
            id: ChannelId(id),
            argument: format!("{REMOTE_CHANNEL_PREFIX}{id}"),
        })
    }

    pub fn is_open(&self, id: ChannelId) -> bool {
        self.subscriptions
            .get(&id.0)
            .is_some_and(|subscription| !subscription.ended)
    }

    pub fn close(&mut self, id: ChannelId) -> bool {
        self.subscriptions.remove(&id.0).is_some()
    }

    /// Ends every subscription and drops queued channel frames.
    pub fn disconnect(&mut self) -> Vec<ChannelId> {
        let ids = self.subscriptions.keys().copied().map(ChannelId).collect();
        self.subscriptions.clear();
        ids
    }

    /// Queues a channel delivery in index order. Returns false for non-channel
    /// deliveries and for frames of unknown or already ended channels.
    pub fn dispatch(&mut self, delivery: Delivery) -> bool {
        match delivery {
            Delivery::ChannelJson {
                channel_id,
                index,
                message,
            } => self.push(channel_id, index, ChannelMessage::Json(message)),
            Delivery::ChannelBinary {
                channel_id,
                index,
                bytes,
            } => self.push(channel_id, index, ChannelMessage::Binary(bytes)),
            Delivery::ChannelEnd { channel_id, index } => {
                let Some(subscription) = self.subscriptions.get_mut(&channel_id) else {
                    return false;
                };
                if subscription.ended {
                    return false;
                }
                subscription.end(index);
                true
            }
            Delivery::Response { .. } | Delivery::Event { .. } => false,
        }
    }

    fn push(&mut self, channel_id: u32, index: u32, message: ChannelMessage) -> bool {
        let Some(subscription) = self.subscriptions.get_mut(&channel_id) else {
            return false;
        };
        if subscription.ended {
            return false;
        }
        subscription.push(index, message);
        true
    }

    pub fn take(&mut self, id: ChannelId) -> Option<ChannelEvent> {
        let (event, finished) = {
            let subscription = self.subscriptions.get_mut(&id.0)?;
            (subscription.events.pop_front(), subscription.is_finished())
        };
        if finished {
            self.subscriptions.remove(&id.0);
        }
        event
    }

    pub fn drain(&mut self, id: ChannelId) -> Vec<ChannelEvent> {
        let mut events = Vec::new();
        while let Some(event) = self.take(id) {
            events.push(event);
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use taide_remote_wire::client::Delivery;

    use super::{ChannelEvent, ChannelMessage, Channels, MAX_PENDING_FRAMES};

    fn json_frame(id: u32, index: u32, message: serde_json::Value) -> Delivery {
        Delivery::ChannelJson {
            channel_id: id,
            index,
            message,
        }
    }

    fn binary_frame(id: u32, index: u32, bytes: &[u8]) -> Delivery {
        Delivery::ChannelBinary {
            channel_id: id,
            index,
            bytes: bytes.to_vec(),
        }
    }

    fn end_frame(id: u32, index: u32) -> Delivery {
        Delivery::ChannelEnd {
            channel_id: id,
            index,
        }
    }

    #[test]
    fn 채널_id는_중복없이_할당되고_인자는_접두사와_id를_쓴다() {
        let mut channels = Channels::new();
        let first = channels.open().expect("first channel");
        let second = channels.open().expect("second channel");

        assert_eq!(first.id().get(), 1);
        assert_eq!(first.argument(), "__CHANNEL__:1");
        assert_eq!(second.id().get(), 2);
        assert_eq!(second.argument(), "__CHANNEL__:2");
    }

    #[test]
    fn 채널_frame은_index_순서대로_전달되고_앞선_index는_기다린다() {
        let mut channels = Channels::new();
        let channel = channels.open().expect("channel");
        let id = channel.id().get();

        assert!(channels.dispatch(json_frame(id, 1, json!({"second": true}))));
        assert_eq!(channels.take(channel.id()), None);

        assert!(channels.dispatch(binary_frame(id, 0, &[7, 8])));
        assert_eq!(
            channels.take(channel.id()),
            Some(ChannelEvent::Message {
                index: 0,
                message: ChannelMessage::Binary(vec![7, 8]),
            })
        );
        assert_eq!(
            channels.take(channel.id()),
            Some(ChannelEvent::Message {
                index: 1,
                message: ChannelMessage::Json(json!({"second": true})),
            })
        );
        assert_eq!(channels.take(channel.id()), None);
    }

    #[test]
    fn 채널_end는_남은_frame을_모두_전달한_뒤_구독을_끝낸다() {
        let mut channels = Channels::new();
        let channel = channels.open().expect("channel");
        let id = channel.id().get();

        assert!(channels.dispatch(json_frame(id, 0, json!({"first": true}))));
        assert!(channels.dispatch(binary_frame(id, 2, &[1])));
        assert!(channels.dispatch(end_frame(id, 3)));
        assert!(channels.is_open(channel.id()));
        assert!(channels.dispatch(json_frame(id, 1, json!({"middle": true}))));
        assert!(!channels.is_open(channel.id()));

        assert_eq!(
            channels.take(channel.id()),
            Some(ChannelEvent::Message {
                index: 0,
                message: ChannelMessage::Json(json!({"first": true})),
            })
        );
        assert_eq!(
            channels.take(channel.id()),
            Some(ChannelEvent::Message {
                index: 1,
                message: ChannelMessage::Json(json!({"middle": true})),
            })
        );
        assert_eq!(
            channels.take(channel.id()),
            Some(ChannelEvent::Message {
                index: 2,
                message: ChannelMessage::Binary(vec![1]),
            })
        );
        assert_eq!(
            channels.take(channel.id()),
            Some(ChannelEvent::End { index: 3 })
        );
        assert_eq!(channels.take(channel.id()), None);
        assert!(!channels.dispatch(json_frame(id, 3, json!({"late": true}))));
    }

    #[test]
    fn 연결이_끊기면_모든_구독과_대기_frame을_정리하고_id를_재사용하지_않는다() {
        let mut channels = Channels::new();
        let first = channels.open().expect("first channel");
        let second = channels.open().expect("second channel");

        assert!(channels.dispatch(json_frame(first.id().get(), 1, json!({"late": true}))));
        assert!(channels.dispatch(json_frame(second.id().get(), 0, json!({"first": true}))));

        assert_eq!(channels.disconnect(), vec![first.id(), second.id()]);
        assert!(!channels.is_open(first.id()));
        assert!(!channels.is_open(second.id()));
        assert_eq!(channels.take(first.id()), None);
        assert_eq!(channels.take(second.id()), None);

        let third = channels.open().expect("third channel");
        assert_eq!(third.id().get(), 3);
    }

    #[test]
    fn 앞선_index_대기가_상한을_넘으면_구독을_끝내고_대기_frame을_버린다() {
        let mut channels = Channels::new();
        let channel = channels.open().expect("channel");
        let other = channels.open().expect("other channel");
        let id = channel.id().get();
        let overflow = u32::try_from(MAX_PENDING_FRAMES).expect("pending limit fits u32") + 1;

        for index in 1..overflow {
            assert!(channels.dispatch(json_frame(id, index, json!(index))));
        }
        assert!(channels.is_open(channel.id()));
        assert!(channels.dispatch(json_frame(id, overflow, json!(overflow))));

        assert!(!channels.is_open(channel.id()));
        assert_eq!(
            channels.take(channel.id()),
            Some(ChannelEvent::End { index: 0 })
        );
        assert_eq!(channels.take(channel.id()), None);
        assert!(!channels.dispatch(json_frame(id, 0, json!(0))));
        assert!(channels.is_open(other.id()));
    }

    #[test]
    fn 구독_해제는_대기_frame을_버리고_다른_구독을_유지한다() {
        let mut channels = Channels::new();
        let first = channels.open().expect("first channel");
        let second = channels.open().expect("second channel");

        assert!(channels.dispatch(json_frame(first.id().get(), 0, json!({"first": true}))));
        assert!(channels.dispatch(json_frame(second.id().get(), 0, json!({"second": true}))));

        assert!(channels.close(first.id()));
        assert!(!channels.close(first.id()));
        assert!(!channels.is_open(first.id()));
        assert_eq!(channels.take(first.id()), None);
        assert!(channels.is_open(second.id()));
        assert_eq!(
            channels.take(second.id()),
            Some(ChannelEvent::Message {
                index: 0,
                message: ChannelMessage::Json(json!({"second": true})),
            })
        );
    }
}
