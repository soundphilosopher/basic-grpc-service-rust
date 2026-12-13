# 🚀 Basic gRPC Service in Rust

[![Rust](https://img.shields.io/badge/Rust-1.85+-orange.svg)](https://www.rust-lang.org/)
[![Tonic](https://img.shields.io/badge/Tonic-0.14.0-blue.svg)](https://github.com/hyperium/tonic)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![CI](https://github.com/soundphilosopher/basic-grpc-service-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/soundphilosopher/basic-grpc-service-rust/actions/workflows/ci.yml)
[![gRPC](https://img.shields.io/badge/gRPC-Ready-ff69b4.svg)](https://grpc.io/)
[![TLS](https://img.shields.io/badge/TLS-Enabled-success.svg)](https://en.wikipedia.org/wiki/Transport_Layer_Security)

> *"Because who doesn't love a blazingly fast 🦀 Rust service that speaks gRPC fluently?"*

A lightning-fast, production-ready gRPC service built with Rust that showcases the power of async programming, type safety, and the incredible Tonic framework. This service demonstrates three different gRPC communication patterns: unary calls, bidirectional streaming, and server-side streaming with background processing!

## ✨ Features

- 🔥 **Blazingly Fast**: Built with Rust and Tokio for maximum performance
- 🛡️ **Type Safe**: Leverages Prost for bulletproof Protocol Buffer serialization
- 🔐 **TLS Secured**: Local certificate support with mkcert integration
- 🌊 **Streaming Support**: Bidirectional and server-side streaming capabilities
- 📡 **gRPC Reflection**: Built-in reflection support for easy service discovery
- 🎯 **Cloud Events**: CloudEvents integration for event-driven architecture
- 🔄 **Background Processing**: Async background task processing with real-time updates
- 📝 **Auto-Generated Code**: Seamless Protocol Buffer code generation

## 🛠️ Tech Stack

- **Runtime**: [Tokio](https://tokio.rs/) - The asynchronous runtime for Rust
- **gRPC Framework**: [Tonic](https://github.com/hyperium/tonic) - A native gRPC client & server
- **Serialization**: [Prost](https://github.com/tokio-rs/prost) - Protocol Buffer implementation
- **TLS**: [Rustls](https://github.com/rustls/rustls) with Ring crypto provider
- **Code Generation**: [tonic-prost-build](https://docs.rs/tonic-prost-build) - Build-time code generation
- **Certificates**: [mkcert](https://github.com/FiloSottile/mkcert) - Local certificate authority
- **Events**: [CloudEvents](https://cloudevents.io/) protobuf format as the response envelope
- **Toolchain**: [mise](https://mise.jdx.dev/) - pins every tool and runs all tasks
- **Protobuf tooling**: [buf](https://buf.build/) - lint, format, breaking-change checks, docs generation
- **Testing**: [grpcurl](https://github.com/fullstorydev/grpcurl) + [jq](https://jqlang.org/) - manual calls and e2e suite
- **Docs**: [MkDocs Material](https://squidfunk.github.io/mkdocs-material/) + [protoc-gen-doc](https://github.com/pseudomuto/protoc-gen-doc)

## 📋 Prerequisites

The only thing you need is [mise](https://mise.jdx.dev/getting-started.html). It installs
everything else at the versions pinned in `mise.toml`:

| Tool | Why |
|------|-----|
| rust (stable, edition 2024 → >= 1.85) + rustfmt, clippy | Build and lint the service |
| protoc | Used by `tonic-prost-build` in `build.rs` |
| buf | Lint/format/breaking checks, API doc generation |
| mkcert | Local CA + TLS certificate for `127.0.0.1` |
| grpcurl, jq | Manual calls and the e2e suite |
| protoc-gen-doc, mkdocs (+ material) | Documentation site |

## ⚡ Quick Start with mise

All tools (rust, protoc, buf, grpcurl, mkcert, jq, protoc-gen-doc, mkdocs) are pinned in `mise.toml`:

```bash
mise install              # install the toolchain
mise run setup            # + TLS certs + first build
mise run run              # start the server on 127.0.0.1:50443
mise run grpc:hello Bob   # call an RPC (also grpc:list, grpc:talk, grpc:background 5)
mise run test             # cargo test + grpcurl end-to-end suite (scripts/e2e.sh)
mise run docs:serve       # API docs (buf + protoc-gen-doc) via mkdocs
mise tasks                # everything else (proto:lint, proto:breaking, check, ...)
```

Task overview:

| Task | Description |
|------|-------------|
| `setup` | Install tools, create TLS certs, build once |
| `certs` | Install the mkcert CA, create `certs/local.{crt,key}` (`FORCE=1` to regenerate) |
| `build` / `run` | Build (regenerates `src/sdk/`), run the server |
| `check` | `cargo fmt --check` + `cargo clippy` + `buf lint` |
| `proto:lint` / `proto:format` / `proto:breaking` | buf checks for `proto/` |
| `grpc:list` / `grpc:hello` / `grpc:talk` / `grpc:background` | Single grpcurl calls (server must be running) |
| `test:unit` / `test:e2e` / `test` | cargo test, grpcurl e2e suite, both |
| `docs:generate` / `docs:serve` / `docs:build` | API reference + mkdocs site |

## 🚀 Quick Start (manual)

### 1. Clone & Setup
```bash
git clone https://github.com/your-username/basic-grpc-service-rust.git
cd basic-grpc-service-rust
```

### 2. Generate Local Certificates
```bash
# Create local CA
mkcert -install

# Generate certificates
mkcert -cert-file certs/local.crt -key-file certs/local.key localhost 127.0.0.1 ::1
```

### 3. Build & Run
```bash
# Build the project (this will auto-generate gRPC code)
cargo build

# Run the server
cargo run
```

🎉 Your gRPC server is now running on `https://127.0.0.1:50443`!

## 🎮 API Playground

### Service Overview

Our `BasicService` provides three exciting endpoints:

#### 1. 👋 Hello (Unary RPC)
A simple greeting service that returns a CloudEvent-wrapped response.

**Proto Definition:**
```protobuf
rpc Hello(HelloRequest) returns (HelloResponse);
```

#### 2. 💬 Talk (Bidirectional Streaming)
Real-time conversation with the service - send messages and get instant responses!

**Proto Definition:**
```protobuf
rpc Talk(stream TalkRequest) returns (stream TalkResponse);
```

#### 3. ⚡ Background (Server Streaming)
Kick off multiple background processes and watch them complete in real-time.

**Proto Definition:**
```protobuf
rpc Background(BackgroundRequest) returns (stream BackgroundResponse);
```

### Testing with grpcurl

The server exposes gRPC reflection, so grpcurl needs no `.proto` files. TLS is verified
against the local mkcert CA (`$GRPCURL_FLAGS` in `mise.toml`).

With the server running (`mise run run`), in a second terminal:

```bash
mise run grpc:list            # list services + describe BasicService
mise run grpc:hello Alice     # unary
mise run grpc:talk            # bidirectional stream (3 messages)
mise run grpc:background 5    # server stream with 5 background workers
```

Or call grpcurl directly:

```bash
CA="-cacert $(mkcert -CAROOT)/rootCA.pem"

grpcurl $CA -d '{"message": "World"}' 127.0.0.1:50443 basic.v1.BasicService/Hello

cat <<EOM | grpcurl $CA -d @ 127.0.0.1:50443 basic.v1.BasicService/Talk
{"message": "Hello"}
{"message": "How are you?"}
{"message": "Goodbye"}
EOM

grpcurl $CA -d '{"processes": 5}' 127.0.0.1:50443 basic.v1.BasicService/Background
```

### End-to-end tests

```bash
mise run test:e2e   # build, start a server, assert every RPC, stop it
mise run test       # cargo test + e2e
```

`scripts/e2e.sh` asserts with jq:

- **Reflection**: `BasicService` and its `Hello`, `Talk`, `Background` methods are listed
- **Hello**: greeting text and CloudEvent envelope (`specVersion`, `type`, UUID `id`)
- **Talk**: one non-empty answer per message sent
- **Background**: `STATE_PROCESS` → one update per worker → `STATE_COMPLETE` with all results
- **Errors**: unknown request fields are rejected

## 🏗️ Project Structure

```
basic-grpc-service-rust/
├── 📁 proto/                       # Protocol Buffer definitions
│   ├── basic/v1/basic.proto        # Service definition
│   ├── basic/service/v1/           # Message definitions
│   └── io/cloudevents/v1/          # Vendored CloudEvents spec
├── 📁 src/
│   ├── 📁 sdk/                     # 🤖 Auto-generated gRPC code
│   ├── 📁 talk/                    # Conversation logic (responder, globals, types)
│   ├── main.rs                     # 🚀 Server entrypoint
│   ├── lib.rs                      # Library exports
│   └── utils.rs                    # Utility functions
├── 📁 certs/                       # 🔐 TLS certs, generated by `mise run certs` (gitignored)
├── 📁 docs/                        # 📚 MkDocs pages (docs/api is generated)
├── 📁 scripts/e2e.sh               # 🧪 grpcurl end-to-end suite
├── build.rs                        # 🔧 Build-time code generation
├── buf.yaml / buf.gen.yaml         # buf lint/breaking config + doc generation
├── mkdocs.yml                      # Docs site config
├── mise.toml                       # 🧰 Toolchain + tasks
└── Cargo.toml                      # 📦 Dependencies
```

## 🔧 Build Process

The magic happens in `build.rs`! During compilation:

1. **Proto Compilation**: `tonic-prost-build` reads all `.proto` files
2. **Code Generation**: Generates Rust types and gRPC service traits
3. **Output**: Generated code lands in `src/sdk/` directory
4. **Descriptor**: Creates a binary descriptor for gRPC reflection

```rust
tonic_prost_build::configure()
    .build_server(true)
    .out_dir("src/sdk")
    .file_descriptor_set_path("src/sdk/descriptor.bin")
    .compile_protos(&["proto/basic/v1/basic.proto"], &["proto"])?;
```

## 🛡️ Security Features

- **TLS 1.3**: Modern encryption with Rustls and Ring crypto provider
- **Certificate Validation**: Local certificate authority with mkcert
- **Type Safety**: Compile-time guarantees with Rust's type system
- **Memory Safety**: No buffer overflows or memory leaks

## 🧪 Development

### Workflow

```bash
mise run check          # rustfmt + clippy (warning-free) + buf lint
mise run proto:breaking # did a proto change break the API vs. main?
mise run test           # unit + e2e
mise run docs:serve     # preview docs at http://127.0.0.1:8000
```

### Adding New Services

1. Define your service in a `.proto` file under `proto/` (`mise run proto:lint`)
2. Update `build.rs` to include your new proto file
3. Implement the generated service trait
4. Register the service in `main.rs`
5. Add grpcurl assertions to `scripts/e2e.sh`

### Code Generation

The build process automatically generates:
- Message types (structs with serialization)
- Service traits (async functions you implement)
- Client stubs (for testing and client development)
- gRPC reflection metadata

## 📊 Performance

Built for speed with:
- **Zero-copy deserialization** with Prost
- **Async I/O** with Tokio's multi-threaded runtime
- **Connection pooling** and HTTP/2 multiplexing via Tonic
- **Efficient streaming** with backpressure handling

## 🤝 Contributing

We welcome contributions! Here's how you can help:

1. 🍴 Fork the repository
2. 🌿 Create your feature branch (`git checkout -b feature/amazing-feature`)
3. 💾 Commit your changes (`git commit -m 'Add amazing feature'`)
4. 📤 Push to the branch (`git push origin feature/amazing-feature`)
5. 🔄 Open a Pull Request

## 📝 ToDo's

- [x] Implement basic gRPC services
- [x] Implement util functions
- [x] Add comprehensive README
- [x] Add LICENSE file
- [x] Add unit tests (talk responder)
- [x] Add integration tests (grpcurl e2e suite)
- [x] Add mise toolchain + tasks
- [x] Add buf lint + MkDocs documentation
- [ ] Add Docker support
- [ ] Add health check endpoint
- [ ] Add metrics and observability
- [ ] Add client examples in multiple languages

## 📚 Learn More

- [Tonic Documentation](https://docs.rs/tonic/)
- [Prost Documentation](https://docs.rs/prost/)
- [gRPC Documentation](https://grpc.io/docs/)
- [Protocol Buffers](https://developers.google.com/protocol-buffers)
- [Tokio Guide](https://tokio.rs/tokio/tutorial)

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

<div align="center">

**Made with ❤️ and 🦀 by developers who believe in the power of type-safe, high-performance systems**

[⭐ Star this repo](https://github.com/your-username/basic-grpc-service-rust) if you found it helpful!

</div>
```
