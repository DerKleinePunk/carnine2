//! The connection to the MQTT broker of `[mqtt]` (#134). It carries the
//! controls with chip "mqtt": sends what they are set to, subscribes to
//! their state topics after every connect and tells the [`ControlHub`]
//! whether the broker is there. With `publish_controls` it also announces
//! our own controls (Home Assistant discovery, `crate::mqtt_discovery`),
//! keeps their state at the broker and takes commands for them, which go
//! through the hub like a touch on the page. It reconnects on its own,
//! waiting longer after every failed attempt (up to half a minute).
//!
//! Plain MQTT 3.1.1 over TCP, no TLS: the broker stands in the car's LAN.
//! Free topics for other pages (schaltli) can come onto this connection
//! later; today only the controls use it.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rumqttc::{
    AsyncClient, Event, EventLoop, LastWill, MqttOptions, Packet, Publish, QoS, SubscribeFilter,
};
use tokio::sync::broadcast;
use tracing::{debug, info, warn};

use crate::config::{broker_address, MqttConfig};
use crate::controls::{ControlHub, MqttLink, SetError};
use crate::mqtt_discovery::{self as discovery, Announcer};
use crate::mqtt_foreign;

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

/// Our announced controls on one connection: the names, the client to
/// send with and whether the broker is there. Sending happens under
/// `connected`, so what goes out last is what the hub holds last.
struct Announcing {
    announcer: Announcer,
    client: AsyncClient,
    connected: Mutex<bool>,
}

impl Announcing {
    fn lock(&self) -> std::sync::MutexGuard<'_, bool> {
        self.connected
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn publish_retained(&self, topic: String, payload: impl Into<Vec<u8>>) {
        if let Err(error) = self
            .client
            .try_publish(topic, QoS::AtLeastOnce, true, payload.into())
        {
            debug!(error = %error, "mqtt: queueing an announcement failed");
        }
    }

    /// The topics our commands arrive on.
    fn command_topics(&self, hub: &ControlHub) -> Vec<String> {
        hub.controls()
            .iter()
            .filter(|control| discovery::announced(control))
            .map(|control| self.announcer.command_topic(&control.id))
            .collect()
    }

    /// After a connect: every announced control with its discovery config,
    /// state and availability, then the device online.
    fn connected(&self, hub: &ControlHub) {
        let mut connected = self.lock();
        *connected = true;
        let states = hub.states();
        let mut count = 0;
        for control in hub.controls() {
            if !discovery::announced(&control) {
                if !control.hidden && !discovery::usable_id(&control.id) {
                    warn!(id = %control.id, "mqtt: control not announced, its id needs a-z, 0-9, _ or - only");
                }
                continue;
            }
            self.publish_retained(
                self.announcer.config_topic(&control),
                self.announcer.config_payload(&control),
            );
            if let Some(state) = states.iter().find(|state| state.id == control.id) {
                self.publish_state(state);
            }
            count += 1;
        }
        self.publish_retained(self.announcer.device_availability(), discovery::ONLINE);
        info!(controls = count, "mqtt: own controls announced");
    }

    fn disconnected(&self) {
        *self.lock() = false;
    }

    fn publish_state(&self, state: &crate::controls::ControlState) {
        self.publish_retained(
            self.announcer.state_topic(&state.id),
            discovery::state_payload(state.value),
        );
        self.publish_retained(
            self.announcer.availability_topic(&state.id),
            discovery::availability_payload(state.available),
        );
    }

    /// A control changed (or `None`: maybe several, the change list fell
    /// behind): what the hub holds now goes out, if the broker is there.
    fn changed(&self, hub: &ControlHub, id: Option<&str>) {
        let connected = self.lock();
        if !*connected {
            return;
        }
        let controls = hub.controls();
        for state in hub.states() {
            if id.is_some_and(|id| id != state.id) {
                continue;
            }
            if controls
                .iter()
                .any(|control| control.id == state.id && discovery::announced(control))
            {
                self.publish_state(&state);
            }
        }
    }

    /// A message on one of our command topics, or `false` if it is not one.
    /// Retained commands are not followed: they would switch at every start.
    fn command(&self, hub: &ControlHub, message: &Publish) -> bool {
        let controls = hub.controls();
        let Some(control) = self.announcer.command_for(&message.topic, &controls) else {
            return false;
        };
        let id = control.id.clone();
        if message.retain {
            warn!(id = %control.id, "mqtt: retained command ignored");
            return true;
        }
        let Some(value) = discovery::command_value(control.kind, &message.payload) else {
            warn!(
                id = %control.id,
                payload = %String::from_utf8_lossy(&message.payload),
                "mqtt: command not understood"
            );
            return true;
        };
        match hub.set(&control.id, value) {
            Ok(_) => info!(id = %control.id, ?value, "control set over mqtt"),
            Err(error) => {
                let reason = match error {
                    SetError::NotFound => "not found".to_owned(),
                    SetError::InvalidValue(reason) | SetError::Unavailable(reason) => reason,
                };
                warn!(id = %control.id, ?value, reason, "mqtt: command refused");
                // Show again what holds, in case the sender assumed it.
                self.changed(hub, Some(&id));
            }
        }
        true
    }
}

/// The running connection: [`Mqtt::go_offline`] says goodbye before exit.
pub struct Mqtt {
    client: AsyncClient,
    announcing: Option<Arc<Announcing>>,
    stopping: Arc<AtomicBool>,
    /// The connection and the change forwarder; only tests stop them.
    #[cfg_attr(not(test), allow(dead_code))]
    tasks: Vec<tokio::task::JoinHandle<()>>,
}

impl Mqtt {
    /// Stops the connection at once, without a goodbye (tests).
    #[cfg(test)]
    pub fn abort(&self) {
        for task in &self.tasks {
            task.abort();
        }
    }

    /// Marks the device offline at the broker (if it announces controls)
    /// and closes the connection; it does not come back after this.
    pub fn go_offline(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        if let Some(announcing) = &self.announcing {
            announcing.disconnected();
            announcing.publish_retained(
                announcing.announcer.device_availability(),
                discovery::OFFLINE,
            );
        }
        if let Err(error) = self.client.try_disconnect() {
            debug!(error = %error, "mqtt: queueing the disconnect failed");
        }
    }
}

/// Connects to the broker of `config` for the mqtt controls of `hub` and,
/// with `publish_controls`, to announce our own; keeps the connection.
/// Nothing to do (and `None`) when neither is wanted or no broker is set;
/// the latter leaves the mqtt controls unavailable.
pub fn start(config: &MqttConfig, hub: Arc<ControlHub>, retry: Retry) -> Option<Mqtt> {
    if !hub.uses_mqtt() && !config.publish_controls {
        if config.broker.is_some() {
            info!("mqtt: a broker is set but nothing uses it, not connecting");
        }
        return None;
    }
    let Some(broker) = config.broker.as_deref() else {
        warn!("mqtt: controls with chip \"mqtt\" or publish_controls but no [mqtt] broker; nothing connects");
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
    let announcer = config
        .publish_controls
        .then(|| Announcer::new(config, &id, env!("CARNINE_VERSION")));
    if let Some(announcer) = &announcer {
        options.set_last_will(LastWill::new(
            announcer.device_availability(),
            discovery::OFFLINE,
            QoS::AtLeastOnce,
            true,
        ));
    }
    let (client, eventloop) = AsyncClient::new(options, REQUEST_CAPACITY);
    hub.attach_mqtt(Arc::new(BrokerLink(client.clone())));
    let announcing = announcer.map(|announcer| {
        Arc::new(Announcing {
            announcer,
            client: client.clone(),
            connected: Mutex::new(false),
        })
    });
    let mut tasks = Vec::new();
    if let Some(announcing) = &announcing {
        tasks.push(tokio::spawn(forward_changes(
            hub.subscribe(),
            Arc::clone(&hub),
            Arc::clone(announcing),
        )));
    }
    let stopping = Arc::new(AtomicBool::new(false));
    // Controls with discovery_id read the discovery configs (#134 A).
    let discovery_prefix = hub.wants_discovery().then(|| {
        config
            .discovery_prefix
            .clone()
            .unwrap_or_else(|| "homeassistant".to_owned())
    });
    let label = format!("{host}:{port}");
    info!(broker = %label, client_id = %id, announce = announcing.is_some(), "mqtt: connecting");
    tasks.push(tokio::spawn(run(
        client.clone(),
        eventloop,
        hub,
        announcing.clone(),
        discovery_prefix,
        Arc::clone(&stopping),
        label,
        retry,
    )));
    Some(Mqtt {
        client,
        announcing,
        stopping,
        tasks,
    })
}

/// Hands every change of the hub to the broker while it is connected.
async fn forward_changes(
    mut changes: broadcast::Receiver<crate::controls::ControlState>,
    hub: Arc<ControlHub>,
    announcing: Arc<Announcing>,
) {
    loop {
        let id = match changes.recv().await {
            Ok(state) => Some(state.id),
            Err(broadcast::error::RecvError::Lagged(_)) => None,
            Err(broadcast::error::RecvError::Closed) => break,
        };
        let announcing = Arc::clone(&announcing);
        with_hub(&hub, move |hub| announcing.changed(hub, id.as_deref())).await;
    }
}

/// Runs a call into the hub off the async threads (it may write the
/// database) and waits for it, so the messages keep their order.
async fn with_hub(hub: &Arc<ControlHub>, call: impl FnOnce(&ControlHub) + Send + 'static) {
    let hub = Arc::clone(hub);
    let _ = tokio::task::spawn_blocking(move || call(&hub)).await;
}

// Everything one connection needs; a struct for it would only be unpacked here.
#[allow(clippy::too_many_arguments)]
async fn run(
    client: AsyncClient,
    mut eventloop: EventLoop,
    hub: Arc<ControlHub>,
    announcing: Option<Arc<Announcing>>,
    discovery_prefix: Option<String>,
    stopping: Arc<AtomicBool>,
    broker: String,
    retry: Retry,
) {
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
                // Again on every connect: discovered devices add topics.
                let mut topics = hub.mqtt_state_topics();
                if let Some(announcing) = &announcing {
                    topics.extend(announcing.command_topics(&hub));
                }
                if let Some(prefix) = &discovery_prefix {
                    topics.extend(mqtt_foreign::config_filters(prefix));
                }
                if !topics.is_empty() {
                    let filters = topics
                        .iter()
                        .map(|topic| SubscribeFilter::new(topic.clone(), QoS::AtLeastOnce));
                    if let Err(error) = client.try_subscribe_many(filters) {
                        warn!(error = %error, "mqtt: subscribing to the state topics failed");
                    }
                }
                with_hub(&hub, |hub| hub.mqtt_connected(true)).await;
                if let Some(announcing) = &announcing {
                    let announcing = Arc::clone(announcing);
                    with_hub(&hub, move |hub| announcing.connected(hub)).await;
                }
            }
            Ok(Event::Incoming(Packet::Publish(message)))
                if discovery_prefix.as_deref().is_some_and(|prefix| {
                    mqtt_foreign::config_topic(prefix, &message.topic).is_some()
                }) =>
            {
                let prefix = discovery_prefix.clone().unwrap_or_default();
                let new_topics = tokio::task::spawn_blocking({
                    let hub = Arc::clone(&hub);
                    move || {
                        let (component, object) =
                            mqtt_foreign::config_topic(&prefix, &message.topic)
                                .expect("checked above");
                        hub.mqtt_discovery_config(
                            &message.topic,
                            component,
                            object,
                            &message.payload,
                        )
                    }
                })
                .await
                .unwrap_or_default();
                if !new_topics.is_empty() {
                    let filters = new_topics
                        .into_iter()
                        .map(|topic| SubscribeFilter::new(topic, QoS::AtLeastOnce));
                    if let Err(error) = client.try_subscribe_many(filters) {
                        warn!(error = %error, "mqtt: subscribing to a discovered device failed");
                    }
                }
            }
            Ok(Event::Incoming(Packet::Publish(message))) => {
                debug!(topic = %message.topic, "mqtt: message");
                let announcing = announcing.clone();
                with_hub(&hub, move |hub| {
                    let command = announcing
                        .as_ref()
                        .is_some_and(|announcing| announcing.command(hub, &message));
                    if !command {
                        hub.mqtt_message(&message.topic, &message.payload)
                    }
                })
                .await;
            }
            Ok(_) => {}
            Err(error) => {
                if let Some(announcing) = &announcing {
                    announcing.disconnected();
                }
                if stopping.load(Ordering::SeqCst) {
                    info!(%broker, "mqtt: disconnected");
                    break;
                }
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
