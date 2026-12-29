//! ZapZap Lite Web: a ponte entre a whatsapp-rust e a página em `site/web`.
//!
//! A página recebe tudo como `tela(tipo, json)`. Nada vai para outro servidor, e
//! nada fica salvo: fechar a aba apaga a sessão deste lado.
#![recursion_limit = "512"]

mod navegador;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use serde_json::{Value, json};
use wasm_bindgen::prelude::*;
use whatsapp_rust::prelude::*;
use whatsapp_rust::transport::WHATSAPP_WEB_WS_URLS;
use whatsapp_rust::types::presence::ReceiptType;
use whatsapp_rust::wacore::store::{DevicePropsOverride, InMemoryBackend};
use whatsapp_rust::wacore_binary::JidExt as _;

/// Mensagens do histórico guardadas por conversa: a versão web é a leve.
const POR_CONVERSA: usize = 60;

#[derive(Default)]
struct Estado {
    tela: Option<js_sys::Function>,
    cliente: Option<Arc<Client>>,
    /// Id de privacidade (`@lid`) para número, só a parte do usuário.
    lids: HashMap<String, String>,
    /// Mensagens com arquivo, para baixar quando a página pedir.
    arquivos: HashMap<String, Arc<wa::Message>>,
    /// Conversas arquivadas ou trancadas no celular: aqui não aparecem.
    escondidas: HashSet<String>,
}

thread_local! {
    static ESTADO: RefCell<Estado> = RefCell::new(Estado::default());
}

fn com<T>(f: impl FnOnce(&mut Estado) -> T) -> T {
    ESTADO.with(|e| f(&mut e.borrow_mut()))
}

/// Só avisos e erros vão para o console; nunca conteúdo de mensagens.
struct Console;

impl log::Log for Console {
    fn enabled(&self, m: &log::Metadata<'_>) -> bool {
        m.level() <= log::Level::Error
    }
    fn log(&self, r: &log::Record<'_>) {
        if self.enabled(r.metadata()) {
            web_sys::console::log_1(&format!("[{}] {}", r.level(), r.target()).into());
        }
    }
    fn flush(&self) {}
}

fn avisar(tipo: &str, dados: Value) {
    if let Some(tela) = com(|e| e.tela.clone()) {
        let _ = tela.call2(&JsValue::NULL, &tipo.into(), &dados.to_string().into());
    }
}

fn cliente() -> Result<Arc<Client>, JsValue> {
    com(|e| e.cliente.clone()).ok_or_else(|| "sem conexão".into())
}

fn falha(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

fn qr_svg(codigo: &str) -> String {
    qrcode::QrCode::new(codigo)
        .map(|q| {
            q.render::<qrcode::render::svg::Color<'_>>()
                .min_dimensions(264, 264)
                .build()
        })
        .unwrap_or_default()
}

/// O id de uma conversa ou pessoa: pelo número, quando ele é conhecido.
fn id_de(jid: &Jid) -> String {
    if jid.is_lid()
        && let Some(numero) = com(|e| e.lids.get(jid.user_base()).cloned())
    {
        return format!("{numero}@s.whatsapp.net");
    }
    jid.to_non_ad_string()
}

fn aprender(a: &Jid, b: &Jid) {
    let (lid, numero) = if a.is_lid() { (a, b) } else { (b, a) };
    if lid.is_lid() && !numero.is_lid() {
        com(|e| {
            e.lids
                .insert(lid.user_base().to_owned(), numero.user_base().to_owned())
        });
    }
}

/// Procura o número de um `@lid` ainda desconhecido antes de usar o id.
async fn id_certo(jid: &Jid) -> String {
    if jid.is_lid()
        && !com(|e| e.lids.contains_key(jid.user_base()))
        && let Some(c) = com(|e| e.cliente.clone())
        && let Ok(Some(par)) = c.get_lid_pn_entry(jid).await
    {
        com(|e| {
            e.lids
                .insert(par.lid.to_string(), par.phone_number.to_string())
        });
    }
    id_de(jid)
}

/// Conversas que a versão web mostra: pessoas e grupos.
fn mostra(jid: &Jid) -> bool {
    !jid.is_status_broadcast()
        && !jid.is_newsletter()
        && (jid.is_group() || !jid.is_broadcast_list())
}

/// O que a página desenha de uma mensagem. `None`: nada para mostrar.
fn conteudo(m: &wa::Message) -> Option<Value> {
    let unica = m.view_once_message.is_set()
        || m.view_once_message_v2.is_set()
        || m.view_once_message_v2_extension.is_set();
    let b = m.get_base_message();
    let arquivo = |tipo: &str, texto: Option<&String>, unica_dele: Option<bool>| {
        if unica || unica_dele == Some(true) {
            return Some(
                json!({"tipo": "aviso", "texto": "Mídia de visualização única. Abra no celular"}),
            );
        }
        Some(json!({"tipo": tipo, "texto": texto}))
    };
    if let Some(t) = m.text_content() {
        return Some(json!({"tipo": "texto", "texto": t}));
    }
    if let Some(x) = b.image_message.as_option() {
        return arquivo("foto", x.caption.as_ref(), x.view_once);
    }
    if let Some(x) = b.video_message.as_option() {
        return arquivo("video", x.caption.as_ref(), x.view_once);
    }
    if let Some(x) = b.audio_message.as_option() {
        let mut v = arquivo("audio", None, x.view_once)?;
        v["segundos"] = json!(x.seconds);
        return Some(v);
    }
    if b.sticker_message.is_set() {
        return arquivo("figurinha", None, None);
    }
    if let Some(x) = b.document_message.as_option() {
        let mut v = arquivo("documento", x.caption.as_ref(), None)?;
        v["nome_arquivo"] = json!(x.file_name);
        return Some(v);
    }
    let outro = |t: &str| Some(json!({"tipo": "aviso", "texto": t}));
    if b.location_message.is_set() || b.live_location_message.is_set() {
        return outro("Localização. Abra no celular ou no app do Windows");
    }
    if b.contact_message.is_set() || b.contacts_array_message.is_set() {
        return outro("Contato. Abra no celular ou no app do Windows");
    }
    if b.poll_creation_message.is_set()
        || b.poll_creation_message_v2.is_set()
        || b.poll_creation_message_v3.is_set()
    {
        return outro("Enquete. Abra no celular ou no app do Windows");
    }
    None
}

/// Uma mensagem pronta para a página, com o arquivo guardado se houver.
fn pronta(
    chat: &str,
    id: &str,
    eu: bool,
    autor: &str,
    nome: Option<&str>,
    hora: i64,
    m: &Arc<wa::Message>,
) -> Option<Value> {
    let mut v = conteudo(m)?;
    if !matches!(v["tipo"].as_str(), Some("texto" | "aviso")) {
        com(|e| e.arquivos.insert(format!("{chat}|{id}"), m.clone()));
    }
    v["chat"] = json!(chat);
    v["id"] = json!(id);
    v["eu"] = json!(eu);
    v["autor"] = json!(autor);
    v["nome"] = json!(nome.filter(|n| !n.is_empty()));
    v["hora"] = json!(hora);
    Some(v)
}

/// Liga no WhatsApp e só volta quando a sessão termina.
#[wasm_bindgen]
pub async fn ligar(tela: js_sys::Function) -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|p| {
        web_sys::console::error_1(&format!("falha em {:?}", p.location()).into());
    }));
    let _ = log::set_logger(&Console).map(|()| log::set_max_level(log::LevelFilter::Error));
    let _ = whatsapp_rust::time::set_time_provider(navegador::Relogio);
    let _ = whatsapp_rust::time::set_monotonic_provider(navegador::Cronometro);
    com(|e| {
        *e = Estado {
            tela: Some(tela),
            ..Default::default()
        }
    });

    // Uma fila só, para o histórico e as mensagens entrarem na ordem.
    let (fila, eventos) = async_channel::unbounded::<Arc<Event>>();
    wasm_bindgen_futures::spawn_local(async move {
        while let Ok(evento) = eventos.recv().await {
            tratar(&evento).await;
        }
    });

    let bot = Bot::builder()
        .with_backend(InMemoryBackend::new())
        .with_transport_factory(navegador::Rede(WHATSAPP_WEB_WS_URLS[0]))
        .with_http_client(navegador::Http)
        .with_runtime(navegador::Tarefas)
        .with_version(whatsapp_rust::version::WA_WEB_VERSION)
        .with_device_props(
            DevicePropsOverride::new()
                .with_os("ZapZap Lite Web")
                .with_platform_type(wa::device_props::PlatformType::CHROME),
        )
        .on_qr_code(|codigo, tempo| {
            avisar(
                "qr",
                json!({"svg": qr_svg(&codigo), "segundos": tempo.as_secs()}),
            );
            async {}
        })
        .on_event_for(
            &[
                EventKind::Connected,
                EventKind::Disconnected,
                EventKind::PairSuccess,
                EventKind::LoggedOut,
                EventKind::StreamReplaced,
                EventKind::Messages,
                EventKind::Receipt,
                EventKind::HistorySync,
                EventKind::ContactUpdate,
            ],
            move |evento, _| {
                let _ = fila.try_send(evento);
                async {}
            },
        )
        .build()
        .await
        .map_err(falha)?;
    com(|e| e.cliente = Some(bot.client()));
    bot.run().await;
    com(|e| {
        e.cliente = None;
        e.arquivos.clear();
        e.lids.clear();
    });
    avisar("fim", json!({}));
    Ok(())
}

async fn tratar(evento: &Event) {
    match evento {
        Event::PairSuccess(_) => avisar("lido", json!({})),
        Event::Connected(_) => avisar("conectado", json!({})),
        Event::Disconnected(_) => avisar("caiu", json!({})),
        Event::LoggedOut(_) => avisar("saiu", json!({})),
        Event::StreamReplaced(_) => avisar("outra-aba", json!({})),
        Event::ContactUpdate(c) => {
            if let Some(nome) = c.action.full_name.as_ref().or(c.action.first_name.as_ref()) {
                let id = id_certo(&c.jid).await;
                avisar("contato", json!({"id": id, "nome": nome, "agenda": true}));
            }
        }
        Event::Receipt(r) => {
            let nivel = match r.r#type {
                ReceiptType::Delivered => 2,
                ReceiptType::Read | ReceiptType::Played => 3,
                // Lida por nós em outro aparelho.
                ReceiptType::ReadSelf => 0,
                _ => return,
            };
            let chat = id_certo(&r.source.chat).await;
            avisar(
                "recibo",
                json!({"chat": chat, "ids": r.message_ids, "nivel": nivel}),
            );
        }
        Event::HistorySync(h) => {
            // Só o começo e o recente; o histórico completo pesaria no navegador.
            if let Some(h) = h.get() {
                historico(h).await;
            }
        }
        Event::Messages(_) => {
            for m in evento.messages() {
                chegou(m).await;
            }
        }
        _ => {}
    }
}

async fn chegou(m: &InboundMessage) {
    let s = &m.info.source;
    if !mostra(&s.chat) {
        return;
    }
    if let Some(outro) = &s.sender_alt {
        aprender(&s.sender, outro);
    }
    if let Some(outro) = &s.recipient_alt {
        aprender(&s.chat, outro);
    }
    let chat = id_certo(&s.chat).await;
    if com(|e| e.escondidas.contains(&chat)) {
        return;
    }
    let autor = id_certo(&s.sender).await;
    let base = m.message.get_base_message();
    if let Some(r) = base.reaction_message.as_option() {
        if let Some(alvo) = r.key.as_option().and_then(|k| k.id.as_ref()) {
            avisar(
                "reacao",
                json!({"chat": chat, "id": alvo, "autor": autor, "emoji": r.text}),
            );
        }
        return;
    }
    if let Some(p) = base.protocol_message.as_option() {
        use wa::message::protocol_message::Type;
        let Some(alvo) = p.key.as_option().and_then(|k| k.id.as_ref()) else {
            return;
        };
        match p.r#type {
            Some(Type::REVOKE) => {
                com(|e| e.arquivos.remove(&format!("{chat}|{alvo}")));
                avisar("apagada", json!({"chat": chat, "id": alvo, "autor": autor}));
            }
            Some(Type::MESSAGE_EDIT) => {
                if let Some(v) = p.edited_message.as_option().and_then(conteudo) {
                    avisar(
                        "editada",
                        json!({"chat": chat, "id": alvo, "autor": autor, "texto": v["texto"]}),
                    );
                }
            }
            _ => {}
        }
        return;
    }
    let hora = m.info.timestamp.as_secs();
    if let Some(v) = pronta(
        &chat,
        &m.info.id,
        s.is_from_me,
        &autor,
        Some(&m.info.push_name),
        hora,
        &m.message,
    ) {
        avisar("mensagem", v);
    }
}

async fn historico(h: &wa::HistorySync) {
    for par in &h.phone_number_to_lid_mappings {
        if let (Some(Ok(a)), Some(Ok(b))) = (
            par.lid_jid.as_ref().map(|j| j.parse::<Jid>()),
            par.pn_jid.as_ref().map(|j| j.parse::<Jid>()),
        ) {
            aprender(&a, &b);
        }
    }
    for p in &h.pushnames {
        if let (Some(Ok(jid)), Some(nome)) = (p.id.as_ref().map(|j| j.parse::<Jid>()), &p.pushname)
        {
            avisar(
                "contato",
                json!({"id": id_certo(&jid).await, "nome": nome, "agenda": false}),
            );
        }
    }
    let mut conversas = Vec::new();
    for c in &h.conversations {
        // Arquivadas e trancadas ficam no celular e no app.
        let Ok(jid) = c.id.parse::<Jid>() else {
            continue;
        };
        if !mostra(&jid) {
            continue;
        }
        if let Some(Ok(numero)) = c.pn_jid.as_ref().map(|j| j.parse::<Jid>()) {
            aprender(&jid, &numero);
        }
        let chat = id_certo(&jid).await;
        if c.archived == Some(true) || c.locked == Some(true) {
            com(|e| e.escondidas.insert(chat));
            continue;
        }
        let mut mensagens = Vec::new();
        for item in &c.messages {
            if mensagens.len() >= POR_CONVERSA {
                break;
            }
            let Some(w) = item.message.as_option() else {
                continue;
            };
            let (Some(k), Some(m)) = (w.key.as_option(), w.message.as_option()) else {
                continue;
            };
            let Some(id) = k.id.as_deref() else { continue };
            let eu = k.from_me == Some(true);
            let autor = match k
                .participant
                .as_ref()
                .or(w.participant.as_ref())
                .map(|p| p.parse::<Jid>())
            {
                Some(Ok(p)) => id_certo(&p).await,
                _ => chat.clone(),
            };
            let hora = w.message_timestamp.unwrap_or(0) as i64;
            if let Some(mut v) = pronta(
                &chat,
                id,
                eu,
                &autor,
                w.push_name.as_deref(),
                hora,
                &Arc::new(m.clone()),
            ) {
                v["nivel"] = json!(w.status.map(|s| s as i32));
                mensagens.push(v);
            }
        }
        mensagens.reverse();
        conversas.push(json!({
            "id": chat,
            "nome": c.name.as_ref().or(c.display_name.as_ref()),
            "naoLidas": c.unread_count.unwrap_or(0),
            "fixada": c.pinned.unwrap_or(0) > 0,
            "soLer": c.read_only == Some(true),
            "hora": c.conversation_timestamp.or(c.last_msg_timestamp).unwrap_or(0),
            "mensagens": mensagens,
        }));
    }
    avisar(
        "historico",
        json!({"conversas": conversas, "progresso": h.progress}),
    );
}

/// Manda um texto e devolve o id da mensagem.
#[wasm_bindgen]
pub async fn enviar(chat: String, texto: String) -> Result<String, JsValue> {
    let jid: Jid = chat.parse().map_err(falha)?;
    let r = cliente()?
        .send_message(jid, wa::Message::text(texto))
        .await
        .map_err(falha)?;
    Ok(r.message_id.to_string())
}

/// Baixa o arquivo de uma mensagem que está na tela.
#[wasm_bindgen]
pub async fn baixar(chat: String, id: String) -> Result<js_sys::Array, JsValue> {
    let m = com(|e| e.arquivos.get(&format!("{chat}|{id}")).cloned())
        .ok_or("arquivo não encontrado")?;
    let c = cliente()?;
    let b = m.get_base_message();
    let limite = Default::default();
    let (bytes, tipo) = if let Some(x) = b.image_message.as_option() {
        (c.download(x, limite).await, x.mimetype.clone())
    } else if let Some(x) = b.video_message.as_option() {
        (c.download(x, limite).await, x.mimetype.clone())
    } else if let Some(x) = b.audio_message.as_option() {
        (c.download(x, limite).await, x.mimetype.clone())
    } else if let Some(x) = b.sticker_message.as_option() {
        (c.download(x, limite).await, x.mimetype.clone())
    } else if let Some(x) = b.document_message.as_option() {
        (c.download(x, limite).await, x.mimetype.clone())
    } else {
        return Err("sem arquivo".into());
    };
    let bytes = bytes.map_err(falha)?;
    Ok(js_sys::Array::of2(
        &js_sys::Uint8Array::from(&bytes[..]).into(),
        &tipo.unwrap_or_default().into(),
    ))
}

/// Avisa que as mensagens foram lidas, seguindo a privacidade da conta.
#[wasm_bindgen]
pub async fn ler(chat: String, autor: Option<String>, ids: Vec<String>) -> Result<(), JsValue> {
    let jid: Jid = chat.parse().map_err(falha)?;
    let autor = match autor {
        Some(a) if jid.is_group() => Some(a.parse::<Jid>().map_err(falha)?),
        _ => None,
    };
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    cliente()?
        .mark_as_read(&jid, autor.as_ref(), &ids)
        .await
        .map_err(falha)
}

/// O endereço da foto pequena de uma pessoa ou grupo, se ela aparece para nós.
#[wasm_bindgen]
pub async fn foto_de(chat: String) -> Result<Option<String>, JsValue> {
    let jid: Jid = chat.parse().map_err(falha)?;
    let alvo = if jid.is_group() {
        whatsapp_rust::ProfilePictureTarget::Group(&jid)
    } else {
        whatsapp_rust::ProfilePictureTarget::Contact(&jid)
    };
    let pedido =
        whatsapp_rust::ProfilePictureRequest::new(alvo, whatsapp_rust::ProfilePictureType::Preview);
    let achado = cliente()?
        .pictures()
        .lookup(pedido)
        .await
        .map_err(falha)?
        .into_found();
    Ok(achado.map(|f| f.url))
}

/// Sai da conta, para não deixar um aparelho sobrando no celular.
#[wasm_bindgen]
pub async fn sair() {
    if let Ok(c) = cliente() {
        let _ = c.logout().await;
    }
}
