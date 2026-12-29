//! O que a whatsapp-rust precisa do navegador: tarefas, relógio, WebSocket e HTTP.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use bytes::Bytes;
use futures::future::{AbortHandle as Abort, Abortable};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{BinaryType, CloseEvent, MessageEvent, WebSocket};
use whatsapp_rust::http::{HttpClient, HttpError, HttpRequest, HttpResponse};
use whatsapp_rust::transport::{
    DisconnectReason, Transport, TransportError, TransportEvent, TransportFactory,
};
use whatsapp_rust::wacore::runtime::{AbortHandle, Runtime};
use whatsapp_rust::wacore::time::TimeProvider;

pub struct Relogio;

impl TimeProvider for Relogio {
    fn now_millis(&self) -> i64 {
        js_sys::Date::now() as i64
    }
}

pub struct Tarefas;

type Local<T> = Pin<Box<dyn Future<Output = T>>>;

impl Runtime for Tarefas {
    fn spawn(&self, future: Local<()>) -> AbortHandle {
        let (abort, registration) = Abort::new_pair();
        spawn_local(async move {
            let _ = Abortable::new(future, registration).await;
        });
        AbortHandle::new(move || abort.abort())
    }

    fn sleep(&self, duration: Duration) -> Local<()> {
        Box::pin(async move {
            // setTimeout conta até uns 24 dias; o que passa disso vai em partes.
            let mut left = duration.as_millis();
            loop {
                let part = left.min(i32::MAX as u128);
                gloo_timers::future::TimeoutFuture::new(part as u32).await;
                left -= part;
                if left == 0 {
                    break;
                }
            }
        })
    }

    fn spawn_blocking(&self, f: Box<dyn FnOnce() + 'static>) -> Local<()> {
        Box::pin(async move { f() })
    }

    fn yield_now(&self) -> Option<Local<()>> {
        Some(Box::pin(gloo_timers::future::TimeoutFuture::new(0)))
    }

    fn yield_frequency(&self) -> u32 {
        1
    }
}

fn erro(texto: impl Into<String>) -> Box<dyn std::error::Error + Send + Sync> {
    texto.into().into()
}

/// Um WebSocket aberto. Ao ser descartado, solta as funções e fecha a conexão.
struct Conexao {
    socket: WebSocket,
    _abriu: Closure<dyn FnMut()>,
    _chegou: Closure<dyn FnMut(MessageEvent)>,
    _fechou: Closure<dyn FnMut(CloseEvent)>,
}

impl Drop for Conexao {
    fn drop(&mut self) {
        self.socket.set_onopen(None);
        self.socket.set_onmessage(None);
        self.socket.set_onclose(None);
        let _ = self.socket.close();
    }
}

#[async_trait(?Send)]
impl Transport for Conexao {
    async fn send(&self, data: Bytes) -> Result<(), TransportError> {
        if self.socket.ready_state() != WebSocket::OPEN {
            return Err(erro("conexão fechada"));
        }
        self.socket
            .send_with_u8_array(&data)
            .map_err(|e| erro(format!("{e:?}")))
    }

    async fn disconnect(&self) {
        let _ = self.socket.close();
    }
}

pub struct Rede(pub &'static str);

#[async_trait(?Send)]
impl TransportFactory for Rede {
    async fn create_transport(
        &self,
    ) -> Result<(Arc<dyn Transport>, async_channel::Receiver<TransportEvent>), TransportError> {
        let socket = WebSocket::new(self.0).map_err(|e| erro(format!("{e:?}")))?;
        socket.set_binary_type(BinaryType::Arraybuffer);
        let (tx, rx) = async_channel::unbounded();
        let (pronto_tx, pronto_rx) = futures::channel::oneshot::channel::<Result<(), String>>();
        let pronto = std::rc::Rc::new(RefCell::new(Some(pronto_tx)));

        let abriu = {
            let (tx, pronto) = (tx.clone(), pronto.clone());
            Closure::<dyn FnMut()>::new(move || {
                let _ = tx.try_send(TransportEvent::Connected);
                if let Some(p) = pronto.borrow_mut().take() {
                    let _ = p.send(Ok(()));
                }
            })
        };
        let chegou = {
            let tx = tx.clone();
            Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
                if let Ok(buffer) = e.data().dyn_into::<js_sys::ArrayBuffer>() {
                    let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
                    let _ = tx.try_send(TransportEvent::DataReceived(bytes.into()));
                }
            })
        };
        let fechou = Closure::<dyn FnMut(CloseEvent)>::new(move |e: CloseEvent| {
            if let Some(p) = pronto.borrow_mut().take() {
                let _ = p.send(Err(format!("não abriu (código {})", e.code())));
            }
            let _ = tx.try_send(TransportEvent::Disconnected(
                DisconnectReason::ServerClose {
                    code: Some(e.code()),
                    reason: e.reason(),
                },
            ));
        });
        socket.set_onopen(Some(abriu.as_ref().unchecked_ref()));
        socket.set_onmessage(Some(chegou.as_ref().unchecked_ref()));
        socket.set_onclose(Some(fechou.as_ref().unchecked_ref()));
        // Criada antes de esperar: se a espera for cancelada, a conexão fecha.
        let conexao = Conexao {
            socket,
            _abriu: abriu,
            _chegou: chegou,
            _fechou: fechou,
        };
        match pronto_rx.await {
            Ok(Ok(())) =>
            {
                #[allow(clippy::arc_with_non_send_sync)]
                Ok((Arc::new(conexao), rx))
            }
            Ok(Err(e)) => Err(erro(e)),
            Err(_) => Err(erro("conexão cancelada")),
        }
    }
}

pub struct Http;

#[async_trait(?Send)]
impl HttpClient for Http {
    async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
        let falha = |e: JsValue| HttpError::from_boxed(erro(format!("{e:?}")));
        let init = web_sys::RequestInit::new();
        init.set_method(&request.method);
        let headers = web_sys::Headers::new().map_err(falha)?;
        for (nome, valor) in &request.headers {
            // O navegador cuida destes e não deixa a página mudar.
            if !["origin", "user-agent", "referer", "host", "content-length"]
                .contains(&nome.to_ascii_lowercase().as_str())
            {
                headers.set(nome, valor).map_err(falha)?;
            }
        }
        init.set_headers(&headers);
        if let Some(body) = &request.body {
            init.set_body(&js_sys::Uint8Array::from(body.as_ref()));
        }
        let janela = web_sys::window().ok_or_else(|| HttpError::from_boxed(erro("sem janela")))?;
        let resposta: web_sys::Response =
            JsFuture::from(janela.fetch_with_str_and_init(&request.url, &init))
                .await
                .map_err(falha)?
                .unchecked_into();
        let corpo = JsFuture::from(resposta.array_buffer().map_err(falha)?)
            .await
            .map_err(falha)?;
        Ok(HttpResponse::new(
            resposta.status(),
            js_sys::Uint8Array::new(&corpo).to_vec(),
        ))
    }
}

/// Conta o tempo sem se confundir quando a hora do computador muda.
pub struct Cronometro;

impl whatsapp_rust::wacore::time::MonotonicProvider for Cronometro {
    fn now_nanos(&self) -> u64 {
        let agora = web_sys::window()
            .and_then(|j| j.performance())
            .map_or(0.0, |p| p.now());
        (agora * 1_000_000.0) as u64
    }
}
