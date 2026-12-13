# Testing with grpcurl

The server exposes gRPC reflection, so grpcurl needs no `.proto` files.
TLS is verified against the mkcert CA (`GRPCURL_FLAGS` in `mise.toml`).

## Single RPCs

Start the server in one terminal (`mise run run`), then:

```bash
mise run grpc:list              # services + describe BasicService
mise run grpc:hello Alice       # unary
mise run grpc:talk              # bidirectional stream
mise run grpc:background 5      # server stream with 5 workers
```

## End-to-end

```bash
mise run test:e2e    # builds, starts its own server, asserts every RPC, stops it
mise run test        # cargo test + e2e
```

`scripts/e2e.sh` checks reflection, the CloudEvent envelope of `Hello`, one answer per
`Talk` message, and the `Background` stream (`STATE_PROCESS` → … → `STATE_COMPLETE`).
