# Mist

Mist is a research project of [Veil](https://github.com/tg11-org/Veil). It asks whether padding and other changes to encrypted traffic can make traffic analysis harder, at a reasonable cost.

> **Status: 0.1.0, research only. Mist does not hide, pad or protect any traffic.**

This repository contains:

- the [research roadmap](docs/roadmap.md)
- the `PacketTransform` interface in [src/lib.rs](src/lib.rs), which an experiment would implement
- `veil-mist status` and `veil-mist version`, so that `veilctl` can find the component

It deliberately contains no obfuscation and no cryptography.

## License

[Mozilla Public License 2.0](LICENSE)
