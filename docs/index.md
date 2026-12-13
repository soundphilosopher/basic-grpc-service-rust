# Basic gRPC Service (Rust)

A learning project: a TLS gRPC server in Rust ([tonic](https://docs.rs/tonic)) whose
responses are wrapped in [CloudEvents](https://cloudevents.io/) (protobuf format).

| RPC | Kind | What it does |
|-----|------|--------------|
| `Hello` | unary | Returns a greeting inside a CloudEvent |
| `Talk` | bidirectional stream | A small chatbot answering each message |
| `Background` | server stream | Starts N workers, streams progress until complete |

## Toolchain

Everything is pinned in `mise.toml`:

```bash
mise install        # rust, protoc, buf, grpcurl, mkcert, jq, protoc-gen-doc, mkdocs
mise run setup      # + local TLS certs + first build
mise run run        # start the server on 127.0.0.1:50443
mise tasks          # list all tasks
```

| Tool | Role |
|------|------|
| rust + protoc | `build.rs` compiles `proto/` into `src/sdk/` via tonic-prost-build |
| buf | lint, format and breaking-change checks; generates the API reference |
| mkcert | local CA + `certs/local.{crt,key}` |
| grpcurl + jq | manual calls and the e2e suite |
| mkdocs | this site |
