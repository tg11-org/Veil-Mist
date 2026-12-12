# Research roadmap

Mist may one day make encrypted tunnel traffic harder to analyze. Each step needs a result before the next one starts, and stopping is an acceptable result.

## 1. Define the adversary

Decide which observer Mist is meant to resist. Candidates are a local network that classifies protocols, an ISP that fingerprints websites by packet sizes and timing, and an observer of both tunnel ends. The last one is very hard to resist, and may be out of scope.

## 2. Measure

Build an offline laboratory in network namespaces, with generated traffic only. Reproduce published website fingerprinting attacks against plain WireGuard traffic, to have a baseline.

## 3. Evaluate known defenses

Compare existing work before designing anything:

- Constant-rate sending and adaptive padding from the traffic analysis literature
- Padding in DNS (RFC 7830 and RFC 8467)
- MASQUE, which carries IP traffic over HTTP/3 (RFC 9298 and RFC 9484)
- Pluggable transports from the Tor project

For each, report the attack accuracy that remains, and the cost in bandwidth, latency and battery.

## 4. Prototype

Only if step 3 finds a defense that is worth its cost. A prototype implements `PacketTransform`, stays off by default, and is labeled experimental.

## 5. Review

Independent review comes before any release that claims a benefit.

## Rules

- Mist never replaces the tunnel's encryption, and contains no cryptography of its own.
- If a transform fails, packets are dropped. They are never sent without it.
- Every claim comes with a measurement and the observer it applies to.
- Mist is not described as making anyone anonymous or undetectable.
