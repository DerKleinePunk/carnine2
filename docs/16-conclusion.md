# 16 Conclusion

The documented architecture defines a clear split between a Flutter frontend and a Rust backend, connected via gRPC as typed IPC. This structure supports fast UI iteration, high-performance backend processing, and a modular path for future growth on Raspberry Pi 4 hardware.

The project has a strong architecture baseline across solution strategy, runtime behavior, deployment planning, quality goals, and risk management. UI/UX governance is explicitly anchored in Stitch and linked to the implementation workflow.

The system runs on the target hardware: Debian packages and SD-card images are built with scripts (`build_pi.sh`, `deploy_pi.sh`, the debos recipe), CI checks lint, tests and an arm64 build on every pull request and reports test coverage (backend 89.6 %, frontend 90.4 % of lines, 2026-12-18 at 4882437), and the API contract lives in `src/proto/carnine.proto`. Since then music from the phone (0.24.0), switches over MQTT and updates on request (both in `feature/backend` for 0.25.0) have been built. Open priorities are (December 2026):
- The motherboard as power supply in the car, and the device tests that go with it (docs/23)
- CAN telemetry, once the car's adapter is known (docs/24)
- The page for updates in the settings (#20) and the first signed release over GitHub
- Automated tests on the device (today the device checks are done by hand)

## Next Documentation Steps

1. Add missing planned diagrams from the figures catalog.
2. Keep ADRs updated whenever architecture-significant changes are made.
3. Expand API contract details as proto files stabilize.
4. Revisit quality targets after first on-device performance measurements.
5. Keep risk/debt tables synchronized with roadmap and implementation milestones.
