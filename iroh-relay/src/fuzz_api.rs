//! Entry points for the fuzz harnesses in `fuzz/`. Compiled only under `--cfg fuzzing`.
//!
//! Every function drives a parser the client runs on bytes from a relay it dialed, so a
//! hostile relay controls the input.

use std::{
    collections::VecDeque,
    pin::Pin,
    task::{Context, Poll, Waker},
};

use bytes::Bytes;
use iroh_base::SecretKey;
use n0_error::AnyError;
use n0_future::{Sink, Stream};

use crate::{
    ExportKeyingMaterial, KeyCache,
    http::ProtocolVersion,
    protos::{handshake, relay::RelayToClientMsg},
};

/// Decodes one relay-to-client frame, as the client does for each websocket binary message.
pub fn relay_to_client(data: &[u8], version: ProtocolVersion) {
    let cache = KeyCache::new(16);
    let _ = RelayToClientMsg::from_bytes(Bytes::copy_from_slice(data), &cache, version);
}

/// Decodes a frame and exercises what the client does with decoded datagrams.
pub fn relay_to_client_datagrams(data: &[u8], version: ProtocolVersion, take: &[u8]) {
    let cache = KeyCache::new(16);
    if let Ok(RelayToClientMsg::Datagrams {
        mut datagrams, ..
    }) = RelayToClientMsg::from_bytes(Bytes::copy_from_slice(data), &cache, version)
    {
        for t in take.iter().take(64) {
            let t = (*t as usize) % 40;
            let part = datagrams.take_segments(t);
            if part.contents.is_empty() && datagrams.contents.is_empty() {
                break;
            }
        }
    }
}

struct MockIo {
    incoming: VecDeque<Bytes>,
}

impl Stream for MockIo {
    type Item = Result<Bytes, AnyError>;
    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Poll::Ready(self.incoming.pop_front().map(Ok))
    }
}

impl Sink<Bytes> for MockIo {
    type Error = AnyError;
    fn poll_ready(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }
    fn start_send(self: Pin<&mut Self>, _item: Bytes) -> Result<(), Self::Error> {
        Ok(())
    }
    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }
    fn poll_close(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }
}

impl ExportKeyingMaterial for MockIo {
    fn export_keying_material<T: AsMut<[u8]>>(
        &self,
        mut output: T,
        _label: &[u8],
        _context: Option<&[u8]>,
    ) -> Option<T> {
        output.as_mut().fill(7);
        Some(output)
    }
}

/// Runs the client side of the relay handshake against the given server frames.
pub fn handshake_client(frames: Vec<Vec<u8>>, relay_url: Option<&str>) {
    let mut io = MockIo {
        incoming: frames.into_iter().map(Bytes::from).collect(),
    };
    let key = SecretKey::from_bytes(&[3u8; 32]);
    let mut fut = Box::pin(handshake::clientside(&mut io, &key, relay_url));
    let mut cx = Context::from_waker(Waker::noop());
    // The mock never returns Pending, so one poll completes the handshake.
    let _ = fut.as_mut().poll(&mut cx);
}
