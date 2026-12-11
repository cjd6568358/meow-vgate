//! Server-side inbound stack for meow-vgate (VLESS / VMess listeners).
//!
//! # Why a separate workspace
//!
//! meow-rs is a client-only kernel. Its root workspace intentionally contains
//! no listener-side proxy protocols, and its aarch64-musl minimal build is
//! already within ~175 KiB of the 8 MiB cap. This crate therefore lives in its
//! own Cargo workspace under `server/`: the root `cargo build --workspace`
//! cannot see it, and adding inbounds here never changes the client binary.
//!
//! Run all checks from `server/`, not from the repository root.
//!
//! # Target matrix
//!
//! Deployment targets are `aarch64-unknown-linux-musl` and
//! `armv7-unknown-linux-gnueabihf` (hard-float). The 8 MiB aarch64-musl cap
//! belongs to the client binary and is untouched by this workspace; the
//! single-process `server-inbound` build carries its own signed 14 MiB cap
//! (server/docs/adr/0001). Keeping this crate free of boring-sys / OpenSSL
//! means type-level cross checks need no C toolchain.
//!
//! # ADR-0001 and the missing `accept()`
//!
//! [`meow_transport::Transport`](https://docs.rs/meow-transport) exposes only
//! `connect()`. Its crate invariants explicitly forbid server-side code in
//! `src/`, and its dependency direction forbids taking on this crate. Rather
//! than weakening that contract, this crate defines its own symmetric
//! [`transport::ServerTransport`] with `accept(inner) -> stream`. The two
//! trains stay independent; any future convergence needs a new ADR signed by
//! the maintainer.
//!
//! # Behaviour baseline
//!
//! Wire behaviour is calibrated against the mihomo v1.19.34 VLESS/WS listener
//! contract. The F4610U deployment uses port 19001 (VLESS over WebSocket,
//! `ws-path: /ws`); VMess/mKCP is intentionally absent from this build.
//!
//! # Scope
//!
//! Implemented: VLESS request-header decoding, UUID authentication,
//! response framing, a WebSocket accept layer with exact-path validation and
//! Xray/v2ray 0-RTT early data, and an accept loop that hands authenticated
//! streams to a session handler. This crate stays tunnel-free so it can be
//! checked with pure Rust dependencies only.

pub mod config;
pub mod error;
pub mod listener;
pub mod stream;
pub mod transport;
pub mod vless;

pub use error::{Result, ServerError};
pub use stream::{DynStream, ServerStream};
