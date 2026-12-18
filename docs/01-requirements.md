# 01 Requirements and Goals

**Functional requirements**

As built (0.24.0, and `feature/backend` for 0.25.0):

* Offline map, place search and routing, navigation with spoken turn
  announcements and lane hints; traffic messages for German motorways from
  the internet, off until the user turns them on.
* Music from local storage and USB sticks with library, playlists and queue;
  music from the phone over Bluetooth (A2DP, AVRCP).
* Reversing camera, shown by itself when the reverse gear is in (GPIO input
  or a CAN message).
* Switches and sliders for the car's devices: relays of the IO board, case
  fans, display backlight, devices at an MQTT broker.
* Power supply in the car: on and off with the ignition, a clean shutdown,
  battery protection (known gap: #372).
* Settings for the driver and an expert page behind the exit password for
  the installation values.
* Updates from signed GitHub releases, on request only (backend built,
  page in the settings #20).

Planned:

* Vehicle telemetry (speed, RPM, temperatures) from the CAN bus, once the
  car's adapter is known.
* Traffic messages offline over DAB+ (TPEG, #344); video playback; voice
  control (ADR-024).

**Non‑functional requirements**

* **Performance**: UI should remain responsive with <50 ms input latency.
* **Reliability**: System must recover gracefully from power loss and network outages.
* **Resource constraints**: Run on Raspberry Pi 4 with limited memory/CPU.
* **Security**: Protect local data and restrict access to diagnostics APIs.

**Architectural goals**

* Separate frontend and backend concerns with a clear IPC boundary.
* Use technologies that facilitate cross‑platform testing and future mobile ports.
* Keep the backend lightweight with minimal dependencies to ease deployment.
