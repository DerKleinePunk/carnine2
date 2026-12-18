# Arc42 Architecture Documentation

This directory contains the architecture documentation of the project, structured along Arc42, plus the user guide and topic documents.

## Sections

1. [00 – Introduction](00-introduction.md)
2. [01 – Requirements and Goals](01-requirements.md)
3. [02 – Constraints](02-constraints.md)
4. [03 – Context and Scope](03-context.md)
5. [04 – Solution Strategy](04-solution-strategy.md)
6. [05 – Building Block View](05-building-block.md)
7. [06 – Runtime View](06-runtime.md)
8. [07 – Deployment View](07-deployment.md)
9. [08 – Cross-cutting Concepts](08-crosscutting.md)
10. [09 – Architecture Decisions](09-architecture-decisions.md)
11. [10 – Quality Requirements](10-quality-requirements.md)
12. [11 – Risks and Technical Debt](11-risks-debt.md)
13. [12 – Glossary](12-glossary.md)
14. [13 – References](13-references.md)
15. [14 – Figures](14-figures.md)
16. [15 – Appendices](15-appendices.md)
17. [16 – Conclusion](16-conclusion.md)

## Additional Documentation

18. [17 – Ideas & Roadmap](17-ideas-roadmap.md)
19. [18 – Future Work](18-future-work.md)
20. [19 – ivi-homescreen Evaluation](19-ivi-homescreen-evaluation.md)
21. [20 – Media Backend Plan](20-media-backend-plan.md)
22. [21 – Protobuf Event Contract](21-protobuf-event-contract.md)
23. [22 – Waveshare 1024x600 Display under Full KMS](22-waveshare-display-1024x600.md)
24. [23 – Vehicle Power Supply (Ignition, Shutdown, Watchdog)](23-power-supply.md)
25. [24 – CAN Adapter (MCP2515 on SPI0)](24-can-adapter-mcp2515.md)
26. [25 – Demo and Touch Tools](25-demo-and-touch-tools.md) – drive the Pi's UI for filming and load tests
27. [26 – Spoken Turn Announcements](26-turn-announcements.md) – offline voice (sherpa-onnx), `[voice]`, flow and measurements
28. [27 – BIGTREETECH Pi2](27-bigtreetech-pi2.md) – runs from the packages on Armbian, not tested regularly
29. [28 – Music from the Phone](28-music-from-phone.md) – Bluetooth pairing with code comparison, A2DP through the mixer, AVRCP, `[bluetooth]`
30. [29 – Deployment Notes](29-deployment-notes.md) – measurements, history and background for 07 (cameras, audio, AC-3, maps, WLAN)

## User Guide

- [Bedienungsanleitung](bedienung/README.md) – German, for developers and testers: every screen and control of the frontend

## Code

- [Backend](../src/backend/README.md)
- [Frontend](../src/frontend/README.md)