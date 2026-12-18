# 03 Context and Scope

The CarPC system runs as a standalone unit inside the vehicle. Its primary actors include:

* **Driver/Passenger** – interacts with the touchscreen UI for navigation, media, and settings.
* **Vehicle** – switches the system on and off through the ignition (via the power supply AuPrV1_1); can report the reverse gear in a CAN message (#137); further sensor data via the CAN bus is planned, not implemented.
* **GPS mouse** – provides position and time over NMEA.
* **Phone** – plays its music into the car PC over Bluetooth (A2DP, AVRCP) after pairing by code comparison; its hotspot can give the device a network (docs/28).
* **Reversing camera** – a USB grabber or USB camera, shown while the reverse gear is in (V4L2, read by the frontend).
* **IO board and fans** – relays over I²C (MCP23017), case fans and display backlight over PWM, switched by the backend.
* **Vehicle power supply** – AuPrV1_1 or the motherboard on a serial line; it watches the backend's sign of life and the ignition (docs/23).
* **MQTT broker** (optional, #134) – a broker in the car's LAN with home automation devices behind it (lights, pumps, awnings); the backend switches them as controls and can announce its own controls there (ADR-040). The backend connects to it, it opens no port of its own for this.
* **External services** – none are needed while driving: maps (MBTiles) and routing (Valhalla) run on the device. From 0.25.0 the device can check GitHub for a signed release and install it on request, over Wi‑Fi or a phone's hotspot (#148, ADR-027); streaming sources are possible later. The one optional exception today: traffic messages for German motorways from the Autobahn GmbH API (no account), off until the user turns it on; the frontend then fetches them through local_map every 5 minutes while a route is active (#179).

Scope of this documentation is limited to the software architecture; hardware details (mounts, wiring) are out of scope. It also focuses on the on‑device components; companion mobile apps or cloud backend are not covered.

The system consists of two main blocks:

* **Flutter frontend** – UI layer running in a Linux window with access to touchscreen input.
* **Rust backend** – headless service handling business logic, media playback, navigation with spoken announcements, Bluetooth, the switches, data storage, updates and the power supply link (on the CAN bus only the reverse gear so far).

Interaction between the two uses gRPC over a local socket (Unix domain socket or TCP loopback) to enable strongly‑typed messages and better performance.

## Security Boundary (LAN-only Remote Access)

The primary control path remains on-device: Flutter frontend to Rust backend over local IPC.
Future remote control access is explicitly limited to the local network (LAN) and is not intended to be reachable from the public internet.

```mermaid
flowchart LR
	UI[Flutter Frontend on Device] -->|gRPC over UDS/loopback| BE[Rust Backend]
	APP[Companion App in LAN] -->|Authenticated gRPC/HTTPS| BE
	WAN[(Public Internet)] -. blocked by policy/firewall .-> BE
```

### Boundary Rules

1. Backend control interfaces must not be exposed directly to WAN/public internet.
2. Remote access is allowed only from trusted LAN segments (or VPN terminating into LAN).
3. All LAN-exposed control endpoints require authentication and authorization.
4. On-device frontend-backend communication uses local IPC with strict socket permissions.
5. OTA and external API communication are outbound-initiated by the device; inbound internet control is out of scope.
6. The MQTT broker (ADR-040) is outbound too, but with `publish_controls` it is a control path from the LAN: whoever may publish on the control topics switches the car's relays. The broker's access control takes the place of rule 3; there is no TLS yet.
