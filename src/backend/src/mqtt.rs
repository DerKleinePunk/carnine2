//! The connection to the MQTT broker of `[mqtt]` (#134). It carries the
//! controls with chip "mqtt": sends what they are set to, subscribes to
//! their state topics after every connect and tells the [`ControlHub`]
//! whether the broker is there. It reconnects on its own, waiting longer
//! after every failed attempt (up to half a minute).
//!
//! Plain MQTT 3.1.1 over TCP, no TLS: the broker stands in the car's LAN.
//! Free topics for other pages (schaltli) can come onto this connection
//! later; today only the controls use it.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use rumqttc::{AsyncClient, Event, EventLoop, MqttOptions, Packet, QoS, SubscribeFilter};
use tracing::{debug, info, warn};

use crate::config::{broker_address, MqttConfig};
use crate::controls::{ControlHub, MqttLink};

const DEFAULT_KEEP_ALIVE: Duration = Duration::from_secs(30);
/// Requests waiting for the connection; a full queue refuses a set.
const REQUEST_CAPACITY: usize = 32;
/// Largest packet either way; state reports are short.
const MAX_PACKET: usize = 64 * 1024;

/// How long to wait between connection attempts.
#[derive(Debug, Clone, Copy)]
pub struct Retry {
    pub first: Duration,
    pub longest: Duration,
}

impl Default for Retry {
    fn default() -> Self {
        Self {
            first: Duration::from_secs(1),
            longest: Duration::from_secs(30),
        }
    }
}

/// The client id: `[mqtt] client_id`, or "carnine-<hostname>".
pub fn client_id(config: &MqttConfig) -> String {
    config.client_id.clone().unwrap_or_else(|| {
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname")
            .map(|name| name.trim().to_owned())
            .unwrap_or_default();
        if host.is_empty() {
            "carnine".to_owned()
        } else {
            format!("carnine-{host}")
        }
    })
}

/// Sends through rumqttc's request queue, without waiting.
struct BrokerLink(AsyncClient);

impl MqttLink for BrokerLink {
    fn publish(&self, topic: &str, payload: &str) -> io::Result<()> {
        self.0
            .try_publish(topic, QoS::AtLeastOnce, false, payload.as_bytes().to_vec())
            .map_err(|error| io::Error::other(error.to_string()))
    }
}

/// Connects the mqtt controls of `hub` to the broker of `config` and keeps
/// the connection. Nothing to do (and `None`) when no control uses mqtt or
/// no broker is set; the latter leaves those controls unavailable.
pub fn start(
    config: &MqttConfig,
    hub: Arc<ControlHub>,
    retry: Retry,
) -> Option<tokio::task::JoinHandle<()>> {
    if !hub.uses_mqtt() {
        if config.broker.is_some() {
            info!("mqtt: a broker is set but no control uses it, not connecting");
        }
        return None;
    }
    let Some(broker) = config.broker.as_deref() else {
        warn!("mqtt: controls with chip \"mqtt\" but no [mqtt] broker; they stay unavailable");
        return None;
    };
    let (host, port) = match broker_address(broker) {
        Ok(address) => address,
        Err(reason) => {
            warn!(broker, reason = %reason, "mqtt: the broker cannot be used");
            return None;
        }
    };
    let id = client_id(config);
    let mut options = MqttOptions::new(id.clone(), host.clone(), port);
    options
        .set_keep_alive(
            config
                .keep_alive_seconds
                .map(Duration::from_secs)
                .unwrap_or(DEFAULT_KEEP_ALIVE),
        )
        .set_clean_session(true)
        .set_max_packet_size(MAX_PACKET, MAX_PACKET);
    if let Some(username) = &config.username {
        options.set_credentials(username, config.password.clone().unwrap_or_default());
    }
    let (client, eventloop) = AsyncClient::new(options, REQUEST_CAPACITY);
    hub.attach_mqtt(Arc::new(BrokerLink(client.clone())));
    let label = format!("{host}:{port}");
    info!(broker = %label, client_id = %id, "mqtt: connecting");
    Some(tokio::spawn(run(client, eventloop, hub, label, retry)))
}

/// Runs a call into the hub off the async threads (it may write the
/// database) and waits for it, so the messages keep their order.
async fn with_hub(hub: &Arc<ControlHub>, call: impl FnOnce(&ControlHub) + Send + 'static) {
    let hub = Arc::clone(hub);
    let _ = tokio::task::spawn_blocking(move || call(&hub)).await;
}

async fn run(
    client: AsyncClient,
    mut eventloop: EventLoop,
    hub: Arc<ControlHub>,
    broker: String,
    retry: Retry,
) {
    let topics = hub.mqtt_state_topics();
    let mut delay = retry.first;
    let mut connected = false;
    let mut told = false;
    loop {
        match eventloop.poll().await {
            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                info!(%broker, "mqtt: broker connected");
                delay = retry.first;
                told = false;
                connected = true;
                if !topics.is_empty() {
                    let filters = topics
                        .iter()
                        .map(|topic| SubscribeFilter::new(topic.clone(), QoS::AtLeastOnce));
                    if let Err(error) = client.try_subscribe_many(filters) {
                        warn!(error = %error, "mqtt: subscribing to the state topics failed");
                    }
                }
                with_hub(&hub, |hub| hub.mqtt_connected(true)).await;
            }
            Ok(Event::Incoming(Packet::Publish(message))) => {
                debug!(topic = %message.topic, "mqtt: message");
                with_hub(&hub, move |hub| {
                    hub.mqtt_message(&message.topic, &message.payload)
                })
                .await;
            }
            Ok(_) => {}
            Err(error) => {
                if connected {
                    connected = false;
                    warn!(%broker, error = %error, "mqtt: broker connection lost");
                    with_hub(&hub, |hub| hub.mqtt_connected(false)).await;
                } else if !told {
                    told = true;
                    warn!(%broker, error = %error, "mqtt: broker not reachable, trying again");
                } else {
                    debug!(%broker, error = %error, "mqtt: broker still not reachable");
                }
                tokio::time::sleep(delay).await;
                delay = (delay * 2).min(retry.longest);
            }
        }
    }
}

#[cfg(test)]
#[path = "mqtt_tests.rs"]
mod tests;
