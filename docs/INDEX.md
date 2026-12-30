# Veil documentation

[Repository overview](../README.md) · [Latest documented pre-release](https://github.com/wxkesh07/Veil/releases/tag/v0.1.7)

## Start here

| Guide | Purpose |
| --- | --- |
| [Demonstration](DEMO.md) | Run the desktop or CLI workflow |
| [Private chats](CHAT.md) | Pair devices and exchange messages and files |
| [Built-in LAN verification](BUILT_IN_LAN.md) | Run Host/Join checks and export reports |
| [PowerShell LAN kit](LAN_VERIFICATION.md) | Additional scripted verification procedure |

## Internet connectivity

| Guide | Purpose |
| --- | --- |
| [Metered](METERED.md) | Configure managed Realtime and Open Relay |
| [Cloudflare](CLOUDFLARE.md) | Deploy Worker signaling and TURN credentials |
| [Self-hosted AWS](INTERNET.md) | Deploy HTTPS signaling and coturn |

## Engineering and research

| Document | Purpose |
| --- | --- |
| [Architecture](ARCHITECTURE.md) | Components, connection flow and trust boundaries |
| [Protocol](PROTOCOL.md) | Handshake, records and key derivation |
| [Cryptography](CRYPTOGRAPHY.md) | Algorithm choices and references |
| [Threat model](THREAT_MODEL.md) | Attacker capabilities and assumptions |
| [Abstract](ABSTRACT.md) | Academic project overview |
| [Test plan](TEST_PLAN.md) | Verification strategy |
| [Evaluation](EVALUATION.md) | Benchmarks and methodology |
| [Roadmap](ROADMAP.md) | Development direction |

## Evidence and limits

- [Test results](../reports/TEST_RESULTS.md) record observed checks.
- [Release gates](../reports/RELEASE_GATE.md) track mandatory evidence.
- [Limitations](LIMITATIONS.md) describe experimental security boundaries.
- [Security policy](../SECURITY.md) explains responsible reporting.

Physical LAN and live internet relay checks remain pending. Veil has no independent cryptographic audit or FIPS module validation.
