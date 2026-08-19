# opends-spec

The config schema and the driver protocol for OpenDS, declared once.

Part of the OpenDS project. OpenDS is a Rust tool for Windows. It reads a Sony pad. It maps the pad to keyboard and mouse. It presents the pad to games as an Xbox pad. It is independent from DS4Windows.

## What lives here

- `spec/opends.v1.yaml`. Every config key OpenDS reads. Consumed by `golden-configgen` to generate the config loading code.
- `src/protocol.rs`. The IOCTL codes and the wire structs shared between `opends-app` and the `opends-uhid` driver.
- `opends-protogen`. Generates the C header the driver compiles against, from the same Rust structs the app uses. The two sides can never drift.

## Build and test

This repo builds and tests on Linux.

```sh
forge build
forge test-all
```

## License

Apache License 2.0.
