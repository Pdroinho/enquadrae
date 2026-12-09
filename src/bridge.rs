//! The AI assistant bridge. Claude, Codex and other MCP clients start `enquadrae --mcp`
//! (see `mcp.rs`), which forwards each tool call here with the bridge password. The app
//! does the work with the person's own Twitch login, and anything that changes the
//! channel waits for "Permitir" in the panel. Off by default.

use super::{
    connect::twitch_auth, ensure_sender, notify, persist, publish, show_panel, snapshot,
    Runtime, Snapshot,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Mutex,
    },
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, Url, WebviewWindow};

/// How long a request waits for the person to answer before it counts as "Negar".
const ASK_SECS: u64 = 90;
const CHAT_KEEP: usize = 200;

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AiSettings {
    pub enabled: bool,
    pub token: String,
    /// AI apps set up from the panel: claude | claude-code | codex.
    pub clients: Vec<String>,
}

/// Our id for an MCP client name (Claude sends "claude-ai", Codex "codex-mcp-client"...).
fn client_id(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    if name.contains("claude") && name.contains("code") {
        Some("claude-code")
    } else if name.contains("claude") {
        Some("claude")
    } else if name.contains("chatgpt") {
        Some("chatgpt")
    } else if name.contains("codex") || name.contains("openai") {
        Some("codex")
    } else {
        None
    }
}

/// AI apps that started the Enquadraê tools since the app opened.
pub fn seen(app: &AppHandle) -> Vec<String> {
    app.state::<Runtime>().bridge.seen.lock().expect("seen lock").clone()
}

#[derive(Debug, PartialEq)]
struct ChatLine {
    id: String,
    login: String,
    name: String,
    text: String,
}

#[derive(Default)]
pub struct Bridge {
    chat: Mutex<VecDeque<ChatLine>>,
    reading: AtomicBool,
    asks: Mutex<HashMap<u64, mpsc::Sender<bool>>>,
    next: AtomicU64,
    seen: Mutex<Vec<String>>,
}

/// `POST /mcp` from the `--mcp` process.
pub fn receive(app: &AppHandle, body: &str, header: impl Fn(&str) -> Option<String>) -> String {
    if header("origin").is_some() {
        return notify::error("403 Forbidden", "Pedidos de navegador não são aceitos.");
    }
    let (enabled, token) = {
        let runtime = app.state::<Runtime>();
        let settings = runtime.settings.lock().expect("settings lock");
        (settings.ai.enabled, settings.ai.token.clone())
    };
    if !enabled || token.is_empty() {
        return notify::error(
            "403 Forbidden",
            "O assistente de IA está desligado. Ligue em Início, no Enquadraê.",
        );
    }
    let given = header("authorization")
        .and_then(|value| value.strip_prefix("Bearer ").map(|t| t.trim().to_owned()))
        .unwrap_or_default();
    if !notify::same(&given, &token) {
        return notify::error("401 Unauthorized", "Senha do assistente errada. Conecte de novo.");
    }
    let Ok(call) = serde_json::from_str::<Value>(body) else {
        return notify::error("400 Bad Request", "Pedido inválido.");
    };
    let hello = call["hello"].as_str();
    if let Some(client) = hello.or(call["client"].as_str()).filter(|client| !client.is_empty()) {
        let id = client_id(client).unwrap_or("other").to_owned();
        let fresh = {
            let runtime = app.state::<Runtime>();
            let mut seen = runtime.bridge.seen.lock().expect("seen lock");
            let fresh = !seen.contains(&id);
            if fresh {
                seen.push(id);
            }
            fresh
        };
        if fresh {
            publish(app);
        }
    }
    if hello.is_some() {
        return notify::reply("200 OK", "{}");
    }
    let name = call["name"].as_str().unwrap_or_default();
    let empty = json!({});
    let args = if call["arguments"].is_object() { &call["arguments"] } else { &empty };
    let (text, error) = match run(app, name, args) {
        Ok(text) => (text, false),
        Err(text) => (text, true),
    };
    notify::reply("200 OK", &json!({ "text": text, "error": error }).to_string())
}

fn text_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args[key].as_str().map(str::trim).filter(|value| !value.is_empty())
}

fn user_arg(args: &Value) -> Result<String, String> {
    text_arg(args, "user")
        .map(|user| user.trim_start_matches('@'))
        .and_then(super::twitch_channel)
        .ok_or_else(|| "Informe um nome de usuário da Twitch válido.".to_owned())
}

fn run(app: &AppHandle, name: &str, args: &Value) -> Result<String, String> {
    match name {
        "show_notice" => {
            let title = notify::clean(text_arg(args, "title").unwrap_or_default(), 40);
            let text = notify::clean(text_arg(args, "text").unwrap_or_default(), 160);
            if title.is_empty() && text.is_empty() {
                return Err("Escreva um título ou um texto.".into());
            }
            notify::push(app, title, text)?;
            Ok("Aviso enviado para a tela de alertas.".into())
        }
        "read_chat" => {
            start_chat(app);
            let limit = args["limit"].as_u64().unwrap_or(30).clamp(1, 100) as usize;
            let bridge = &app.state::<Runtime>().bridge;
            let chat = bridge.chat.lock().expect("chat lock");
            if chat.is_empty() {
                return Ok("Nenhuma mensagem ainda. O Enquadraê lê o chat desde que o assistente foi ligado.".into());
            }
            let lines: Vec<String> = chat
                .iter()
                .skip(chat.len().saturating_sub(limit))
                .map(|line| format!("{}: {}", line.name, line.text))
                .collect();
            Ok(lines.join("\n"))
        }
        _ => run_twitch(app, name, args),
    }
}

fn run_twitch(app: &AppHandle, name: &str, args: &Value) -> Result<String, String> {
    let twitch = Twitch::new(app)?;
    let me = twitch.me.clone();
    match name {
        "get_stream" => {
            let channel = twitch.get(&format!("channels?broadcaster_id={me}"))?;
            let channel = &channel["data"][0];
            let stream = twitch.get(&format!("streams?user_id={me}"))?;
            let stream = &stream["data"][0];
            let live = if stream.is_object() {
                format!(
                    "Ao vivo com {} espectadores desde {}.",
                    stream["viewer_count"],
                    stream["started_at"].as_str().unwrap_or("?")
                )
            } else {
                "Fora do ar agora.".to_owned()
            };
            let followers = twitch
                .get(&format!("channels/followers?broadcaster_id={me}&first=1"))
                .map(|reply| reply["total"].to_string())
                .unwrap_or_else(|_| "?".into());
            let subs = twitch
                .get(&format!("subscriptions?broadcaster_id={me}&first=1"))
                .map(|reply| reply["total"].to_string())
                .unwrap_or_else(|_| "?".into());
            Ok(format!(
                "Título: {}\nCategoria: {}\nSeguidores: {followers}\nInscritos: {subs}\n{live}",
                channel["title"].as_str().unwrap_or("?"),
                channel["game_name"].as_str().unwrap_or("?")
            ))
        }
        "search_category" => {
            let query = text_arg(args, "query").ok_or("Diga o que procurar.")?;
            let found = twitch.get(&with_query("search/categories", &[("query", query), ("first", "8")]))?;
            let names: Vec<&str> = found["data"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| item["name"].as_str())
                .collect();
            Ok(if names.is_empty() { "Nada encontrado.".into() } else { names.join("\n") })
        }
        "set_title" => {
            let title = notify::clean(text_arg(args, "title").ok_or("Diga o novo título.")?, 140);
            ask(app, format!("Trocar o título da live para \"{title}\"?"))?;
            twitch.send("PATCH", &format!("channels?broadcaster_id={me}"), json!({ "title": title }))?;
            Ok(format!("Título trocado para \"{title}\"."))
        }
        "set_category" => {
            let query = text_arg(args, "name").ok_or("Diga a categoria.")?;
            let found = twitch.get(&with_query("search/categories", &[("query", query), ("first", "1")]))?;
            let (Some(id), Some(game)) = (found["data"][0]["id"].as_str(), found["data"][0]["name"].as_str()) else {
                return Err(format!("Não achei a categoria \"{query}\"."));
            };
            ask(app, format!("Trocar a categoria da live para {game}?"))?;
            twitch.send("PATCH", &format!("channels?broadcaster_id={me}"), json!({ "game_id": id }))?;
            Ok(format!("Categoria trocada para {game}."))
        }
        "send_chat" => {
            let message = notify::clean(text_arg(args, "message").ok_or("Escreva a mensagem.")?, 450);
            ask(app, format!("Mandar no chat, com a sua conta: \"{message}\"?"))?;
            twitch.send("POST", "chat/messages", json!({ "broadcaster_id": me, "sender_id": me, "message": message }))?;
            Ok("Mensagem enviada.".into())
        }
        "announce" => {
            let message = notify::clean(text_arg(args, "message").ok_or("Escreva o anúncio.")?, 450);
            ask(app, format!("Fazer um anúncio no chat: \"{message}\"?"))?;
            twitch.send(
                "POST",
                &format!("chat/announcements?broadcaster_id={me}&moderator_id={me}"),
                json!({ "message": message }),
            )?;
            Ok("Anúncio feito.".into())
        }
        "create_poll" => {
            let title = notify::clean(text_arg(args, "title").ok_or("Diga a pergunta.")?, 60);
            let choices: Vec<String> = args["choices"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|choice| notify::clean(choice, 25))
                .filter(|choice| !choice.is_empty())
                .collect();
            if !(2..=5).contains(&choices.len()) {
                return Err("Uma enquete precisa de 2 a 5 opções.".into());
            }
            let seconds = args["seconds"].as_u64().unwrap_or(120).clamp(15, 1800);
            ask(app, format!("Criar a enquete \"{title}\" ({}) por {seconds} s?", choices.join(" / ")))?;
            twitch.send(
                "POST",
                "polls",
                json!({
                    "broadcaster_id": me,
                    "title": title,
                    "choices": choices.iter().map(|choice| json!({ "title": choice })).collect::<Vec<_>>(),
                    "duration": seconds,
                }),
            )?;
            Ok("Enquete criada.".into())
        }
        "create_clip" => {
            let made = twitch.send("POST", &format!("clips?broadcaster_id={me}"), json!({}))?;
            let id = made["data"][0]["id"].as_str().ok_or("A Twitch não devolveu o clipe.")?;
            Ok(format!("Clipe criado: https://clips.twitch.tv/{id}"))
        }
        "shoutout" => {
            let (id, shown) = twitch.user(&user_arg(args)?)?;
            ask(app, format!("Dar shoutout para @{shown}?"))?;
            twitch.send(
                "POST",
                &format!("chat/shoutouts?from_broadcaster_id={me}&to_broadcaster_id={id}&moderator_id={me}"),
                json!({}),
            )?;
            Ok(format!("Shoutout para @{shown} feito."))
        }
        "timeout_user" | "ban_user" => {
            let (id, shown) = twitch.user(&user_arg(args)?)?;
            let reason = notify::clean(text_arg(args, "reason").unwrap_or_default(), 200);
            let mut data = json!({ "user_id": id, "reason": reason });
            let question = if name == "timeout_user" {
                let seconds = args["seconds"].as_u64().unwrap_or(600).clamp(1, 1_209_600);
                data["duration"] = json!(seconds);
                format!("Silenciar @{shown} por {}?", duration(seconds))
            } else {
                format!("Banir @{shown} do canal de vez?")
            };
            let question = if reason.is_empty() { question } else { format!("{question} Motivo: {reason}") };
            ask(app, question)?;
            twitch.send(
                "POST",
                &format!("moderation/bans?broadcaster_id={me}&moderator_id={me}"),
                json!({ "data": data }),
            )?;
            Ok(if name == "timeout_user" { format!("@{shown} silenciado.") } else { format!("@{shown} banido.") })
        }
        "recent_followers" => {
            let found = twitch.get(&format!("channels/followers?broadcaster_id={me}&first=10"))?;
            let names: Vec<&str> = found["data"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| item["user_name"].as_str())
                .collect();
            Ok(format!("Total: {}\nMais recentes: {}", found["total"], names.join(", ")))
        }
        "unban_user" => {
            let (id, shown) = twitch.user(&user_arg(args)?)?;
            ask(app, format!("Desbanir (ou tirar o silêncio de) @{shown}?"))?;
            twitch.delete(&format!("moderation/bans?broadcaster_id={me}&moderator_id={me}&user_id={id}"))?;
            Ok(format!("@{shown} liberado."))
        }
        "delete_message" => {
            let login = user_arg(args)?;
            let contains = text_arg(args, "contains").map(str::to_lowercase);
            let found = {
                let bridge = &app.state::<Runtime>().bridge;
                let chat = bridge.chat.lock().expect("chat lock");
                chat.iter()
                    .rev()
                    .find(|line| {
                        line.login == login
                            && !line.id.is_empty()
                            && contains.as_ref().is_none_or(|part| line.text.to_lowercase().contains(part))
                    })
                    .map(|line| (line.id.clone(), line.name.clone(), line.text.clone()))
            };
            let (id, shown, text) = found.ok_or(format!("Não achei mensagem recente de @{login} no chat."))?;
            ask(app, format!("Apagar a mensagem de @{shown}: \"{text}\"?"))?;
            twitch.delete(&format!("moderation/chat?broadcaster_id={me}&moderator_id={me}&message_id={id}"))?;
            Ok("Mensagem apagada.".into())
        }
        "clear_chat" => {
            ask(app, "Limpar o chat inteiro?".into())?;
            twitch.delete(&format!("moderation/chat?broadcaster_id={me}&moderator_id={me}"))?;
            Ok("Chat limpo.".into())
        }
        "chat_mode" => {
            let on = args["on"].as_bool().unwrap_or(true);
            let mode = text_arg(args, "mode").unwrap_or_default();
            let seconds = args["seconds"].as_u64();
            let (label, body) = match mode {
                "slow" => {
                    let wait = seconds.unwrap_or(30).clamp(3, 120);
                    (format!("modo lento ({wait} s)"), if on { json!({ "slow_mode": true, "slow_mode_wait_time": wait }) } else { json!({ "slow_mode": false }) })
                }
                "emotes" => ("só emotes".to_owned(), json!({ "emote_mode": on })),
                "followers" => {
                    let minutes = seconds.map_or(0, |s| s / 60).min(129_600);
                    (format!("só seguidores{}", if minutes > 0 { format!(" há {minutes} min") } else { String::new() }),
                        if on { json!({ "follower_mode": true, "follower_mode_duration": minutes }) } else { json!({ "follower_mode": false }) })
                }
                "subscribers" => ("só inscritos".to_owned(), json!({ "subscriber_mode": on })),
                "unique" => ("sem mensagens repetidas".to_owned(), json!({ "unique_chat_mode": on })),
                _ => return Err("Modo inválido. Use slow, emotes, followers, subscribers ou unique.".into()),
            };
            ask(app, format!("{} {label} no chat?", if on { "Ligar" } else { "Desligar" }))?;
            twitch.send("PATCH", &format!("chat/settings?broadcaster_id={me}&moderator_id={me}"), body)?;
            Ok(format!("{label}: {}.", if on { "ligado" } else { "desligado" }))
        }
        "poll_status" => {
            let found = twitch.get(&format!("polls?broadcaster_id={me}&first=1"))?;
            let poll = &found["data"][0];
            if !poll.is_object() {
                return Ok("Nenhuma enquete ainda.".into());
            }
            let choices: Vec<String> = poll["choices"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|choice| format!("{}: {} votos", choice["title"].as_str().unwrap_or("?"), choice["votes"]))
                .collect();
            Ok(format!("{} ({})\n{}", poll["title"].as_str().unwrap_or("?"), status(poll["status"].as_str()), choices.join("\n")))
        }
        "end_poll" => {
            let found = twitch.get(&format!("polls?broadcaster_id={me}&first=1"))?;
            let poll = &found["data"][0];
            let id = poll["id"].as_str().filter(|_| poll["status"] == "ACTIVE").ok_or("Não tem enquete rolando.")?;
            ask(app, format!("Encerrar a enquete \"{}\" agora?", poll["title"].as_str().unwrap_or("?")))?;
            twitch.send("PATCH", "polls", json!({ "broadcaster_id": me, "id": id, "status": "TERMINATED" }))?;
            Ok("Enquete encerrada. O resultado aparece na live.".into())
        }
        "create_prediction" => {
            let title = notify::clean(text_arg(args, "title").ok_or("Diga a pergunta.")?, 45);
            let outcomes: Vec<String> = args["outcomes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|outcome| notify::clean(outcome, 25))
                .filter(|outcome| !outcome.is_empty())
                .collect();
            if !(2..=10).contains(&outcomes.len()) {
                return Err("Um palpite precisa de 2 a 10 opções.".into());
            }
            let seconds = args["seconds"].as_u64().unwrap_or(120).clamp(30, 1800);
            ask(app, format!("Abrir o palpite \"{title}\" ({}) por {seconds} s?", outcomes.join(" / ")))?;
            twitch.send(
                "POST",
                "predictions",
                json!({
                    "broadcaster_id": me,
                    "title": title,
                    "outcomes": outcomes.iter().map(|outcome| json!({ "title": outcome })).collect::<Vec<_>>(),
                    "prediction_window": seconds,
                }),
            )?;
            Ok("Palpite aberto.".into())
        }
        "prediction_status" => {
            let found = twitch.get(&format!("predictions?broadcaster_id={me}&first=1"))?;
            let prediction = &found["data"][0];
            if !prediction.is_object() {
                return Ok("Nenhum palpite ainda.".into());
            }
            let outcomes: Vec<String> = prediction["outcomes"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|outcome| format!("{}: {} pessoas, {} pontos", outcome["title"].as_str().unwrap_or("?"), outcome["users"], outcome["channel_points"]))
                .collect();
            Ok(format!("{} ({})\n{}", prediction["title"].as_str().unwrap_or("?"), status(prediction["status"].as_str()), outcomes.join("\n")))
        }
        "finish_prediction" => {
            let found = twitch.get(&format!("predictions?broadcaster_id={me}&first=1"))?;
            let prediction = &found["data"][0];
            let id = prediction["id"]
                .as_str()
                .filter(|_| matches!(prediction["status"].as_str(), Some("ACTIVE" | "LOCKED")))
                .ok_or("Não tem palpite aberto.")?;
            let title = prediction["title"].as_str().unwrap_or("?");
            let action = text_arg(args, "action").unwrap_or_default();
            let (question, body) = match action {
                "lock" => (format!("Fechar as apostas do palpite \"{title}\"?"), json!({ "status": "LOCKED" })),
                "cancel" => (format!("Cancelar o palpite \"{title}\" e devolver os pontos?"), json!({ "status": "CANCELED" })),
                "resolve" => {
                    let winner = text_arg(args, "winner").ok_or("Diga qual opção ganhou.")?.to_lowercase();
                    let outcome = prediction["outcomes"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .find(|outcome| outcome["title"].as_str().is_some_and(|t| t.to_lowercase() == winner))
                        .ok_or("Essa opção não existe no palpite.")?;
                    (
                        format!("Dar a vitória para \"{}\" no palpite \"{title}\"?", outcome["title"].as_str().unwrap_or("?")),
                        json!({ "status": "RESOLVED", "winning_outcome_id": outcome["id"] }),
                    )
                }
                _ => return Err("Use action lock, resolve ou cancel.".into()),
            };
            ask(app, question)?;
            let mut body = body;
            body["broadcaster_id"] = json!(me);
            body["id"] = json!(id);
            twitch.send("PATCH", "predictions", body)?;
            Ok("Feito.".into())
        }
        "start_raid" => {
            let (id, shown) = twitch.user(&user_arg(args)?)?;
            ask(app, format!("Dar raid em @{shown}?"))?;
            twitch.send("POST", &format!("raids?from_broadcaster_id={me}&to_broadcaster_id={id}"), json!({}))?;
            Ok(format!("Raid para @{shown} começou. Ela sai em até 90 s, ou clique em Raid agora na Twitch."))
        }
        "cancel_raid" => {
            ask(app, "Cancelar a raid?".into())?;
            twitch.delete(&format!("raids?broadcaster_id={me}"))?;
            Ok("Raid cancelada.".into())
        }
        "add_marker" => {
            let description = notify::clean(text_arg(args, "description").unwrap_or_default(), 140);
            twitch.send("POST", "streams/markers", json!({ "user_id": me, "description": description }))?;
            Ok("Momento marcado. Ele aparece no gerenciador de vídeos da Twitch.".into())
        }
        "set_vip" | "set_moderator" => {
            let (id, shown) = twitch.user(&user_arg(args)?)?;
            let give = args["give"].as_bool().unwrap_or(true);
            let (role, path) = if name == "set_vip" { ("VIP", "channels/vips") } else { ("moderador", "moderation/moderators") };
            ask(app, format!("{} {role} {} @{shown}?", if give { "Dar" } else { "Tirar" }, if give { "para" } else { "de" }))?;
            let path = format!("{path}?broadcaster_id={me}&user_id={id}");
            if give { twitch.send("POST", &path, json!({}))?; } else { twitch.delete(&path)?; }
            Ok(format!("{role} {} @{shown}.", if give { "dado para" } else { "tirado de" }))
        }
        "run_ad" => {
            let seconds = args["seconds"].as_u64().unwrap_or(60).clamp(30, 180) / 30 * 30;
            ask(app, format!("Rodar um intervalo de anúncios de {seconds} s agora?"))?;
            twitch.send("POST", "channels/commercial", json!({ "broadcaster_id": me, "length": seconds }))?;
            Ok(format!("Anúncio de {seconds} s rodando."))
        }
        _ => Err(format!("Ferramenta desconhecida: {name}")),
    }
}

fn status(value: Option<&str>) -> &'static str {
    match value {
        Some("ACTIVE") => "rolando",
        Some("LOCKED") => "apostas fechadas",
        Some("RESOLVED") | Some("COMPLETED") => "terminado",
        Some("TERMINATED") => "encerrado antes",
        Some("CANCELED") | Some("ARCHIVED") => "cancelado",
        _ => "?",
    }
}

fn duration(seconds: u64) -> String {
    match seconds {
        s if s < 120 => format!("{s} s"),
        s if s < 7200 => format!("{} min", s / 60),
        s if s < 172_800 => format!("{} h", s / 3600),
        s => format!("{} dias", s / 86_400),
    }
}

fn with_query(path: &str, pairs: &[(&str, &str)]) -> String {
    let mut url = Url::parse("https://api.twitch.tv/").expect("base URL");
    url.query_pairs_mut().extend_pairs(pairs);
    format!("{path}?{}", url.query().unwrap_or_default())
}

struct Twitch {
    client: String,
    token: String,
    me: String,
}

impl Twitch {
    fn new(app: &AppHandle) -> Result<Self, String> {
        let (client, token, me, _) =
            twitch_auth(app).ok_or("Entre com a Twitch no Enquadraê primeiro.")?;
        Ok(Self { client, token, me })
    }

    fn get(&self, path: &str) -> Result<Value, String> {
        self.call("GET", path, None)
    }

    fn delete(&self, path: &str) -> Result<Value, String> {
        self.call("DELETE", path, None)
    }

    fn send(&self, method: &str, path: &str, body: Value) -> Result<Value, String> {
        self.call(method, path, Some(body))
    }

    fn call(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let request = ureq::request(method, &format!("https://api.twitch.tv/helix/{path}"))
            .set("Client-Id", &self.client)
            .set("Authorization", &format!("Bearer {}", self.token))
            .timeout(Duration::from_secs(15));
        let result = match body {
            Some(body) => request.send_json(body),
            None => request.call(),
        };
        match result {
            Ok(reply) => Ok(serde_json::from_str(&reply.into_string().unwrap_or_default())
                .unwrap_or(Value::Null)),
            Err(ureq::Error::Status(401, _)) => {
                Err("O login da Twitch expirou. Entre de novo no Enquadraê.".into())
            }
            Err(ureq::Error::Status(code, reply)) => {
                let message = reply
                    .into_json::<Value>()
                    .ok()
                    .and_then(|value| value["message"].as_str().map(str::to_owned))
                    .unwrap_or_default();
                if code == 403 || message.contains("scope") {
                    return Err("Falta permissão na Twitch. No Enquadraê, em Início, clique em Dar permissões e autorize.".into());
                }
                Err(format!("A Twitch recusou ({code}). {message}"))
            }
            Err(_) => Err("Não consegui falar com a Twitch. Confira a internet.".into()),
        }
    }

    fn user(&self, login: &str) -> Result<(String, String), String> {
        let found = self.get(&with_query("users", &[("login", login)]))?;
        let user = &found["data"][0];
        match (user["id"].as_str(), user["display_name"].as_str()) {
            (Some(id), Some(name)) => Ok((id.to_owned(), name.to_owned())),
            _ => Err(format!("Não achei @{login} na Twitch.")),
        }
    }
}

/// Shows the question in the panel and waits for Permitir or Negar.
fn ask(app: &AppHandle, question: String) -> Result<(), String> {
    let bridge = &app.state::<Runtime>().bridge;
    let id = bridge.next.fetch_add(1, Ordering::Relaxed);
    let (answer, wait) = mpsc::channel();
    bridge.asks.lock().expect("asks lock").insert(id, answer);
    show_panel(app);
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.emit("ai-ask", json!({ "id": id, "text": question }));
    }
    let allowed = wait.recv_timeout(Duration::from_secs(ASK_SECS)).unwrap_or(false);
    bridge.asks.lock().expect("asks lock").remove(&id);
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.emit("ai-ask-done", id);
    }
    if allowed {
        Ok(())
    } else {
        Err("O streamer não permitiu (ou não respondeu a tempo). Não faça de novo sem ele pedir.".into())
    }
}

#[tauri::command]
pub fn ai_answer(window: WebviewWindow, id: u64, allow: bool) -> Result<(), String> {
    ensure_sender(&window)?;
    let bridge = &window.app_handle().state::<Runtime>().bridge;
    if let Some(answer) = bridge.asks.lock().expect("asks lock").remove(&id) {
        let _ = answer.send(allow);
    }
    Ok(())
}

/// Keeps the latest chat lines of the signed-in channel, read anonymously over IRC.
pub fn start_chat(app: &AppHandle) {
    if app.state::<Runtime>().bridge.reading.swap(true, Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || loop {
        let channel = {
            let runtime = app.state::<Runtime>();
            let settings = runtime.settings.lock().expect("settings lock");
            settings.ai.enabled.then(|| settings.twitch.clone()).flatten()
        };
        if let Some(channel) = channel {
            let _ = read_irc(&app, &channel);
        }
        std::thread::sleep(Duration::from_secs(5));
    });
}

fn read_irc(app: &AppHandle, channel: &str) -> std::io::Result<()> {
    let mut stream = TcpStream::connect("irc.chat.twitch.tv:6667")?;
    stream.set_read_timeout(Some(Duration::from_secs(400)))?;
    let nick = 10_000 + uuid::Uuid::new_v4().as_u128() % 80_000;
    write!(
        stream,
        "CAP REQ :twitch.tv/tags\r\nPASS SCHMOOPIIE\r\nNICK justinfan{nick}\r\nJOIN #{channel}\r\n"
    )?;
    let reader = BufReader::new(stream.try_clone()?);
    for line in reader.lines() {
        let line = line?;
        if let Some(rest) = line.strip_prefix("PING") {
            stream.write_all(format!("PONG{rest}\r\n").as_bytes())?;
            continue;
        }
        let still = {
            let runtime = app.state::<Runtime>();
            let settings = runtime.settings.lock().expect("settings lock");
            settings.ai.enabled && settings.twitch.as_deref() == Some(channel)
        };
        if !still {
            return Ok(());
        }
        if let Some(message) = parse_privmsg(&line) {
            let bridge = &app.state::<Runtime>().bridge;
            let mut chat = bridge.chat.lock().expect("chat lock");
            chat.push_back(message);
            if chat.len() > CHAT_KEEP {
                chat.pop_front();
            }
        }
    }
    Ok(())
}

fn parse_privmsg(line: &str) -> Option<ChatLine> {
    let (tags, rest) = match line.strip_prefix('@') {
        Some(tagged) => tagged.split_once(' ')?,
        None => ("", line),
    };
    let rest = rest.strip_prefix(':')?;
    let (prefix, rest) = rest.split_once(' ')?;
    let rest = rest.strip_prefix("PRIVMSG ")?;
    let (_, text) = rest.split_once(" :")?;
    let nick = prefix.split('!').next()?;
    let tag = |key: &str| {
        tags.split(';')
            .find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
            .filter(|value| !value.is_empty())
    };
    Some(ChatLine {
        id: tag("id").unwrap_or_default().to_owned(),
        login: nick.to_ascii_lowercase(),
        name: tag("display-name").unwrap_or(nick).to_owned(),
        text: notify::clean(text, 500),
    })
}

#[tauri::command]
pub fn ai_enable(window: WebviewWindow, on: bool) -> Result<Snapshot, String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        settings.ai.enabled = on;
        if settings.ai.token.is_empty() {
            settings.ai.token = notify::new_token();
        }
        persist(app, &settings)?;
    }
    if on {
        start_chat(app);
    }
    publish(app);
    Ok(snapshot(app))
}

fn home() -> Result<PathBuf, String> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .ok_or_else(|| "Não achei a sua pasta de usuário.".into())
}

fn claude_desktop_configs() -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    #[cfg(windows)]
    {
        if let Some(roaming) = std::env::var_os("APPDATA") {
            found.push(PathBuf::from(roaming).join("Claude").join("claude_desktop_config.json"));
        }
        // The Microsoft Store build keeps its files inside its package folder.
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let local = PathBuf::from(local);
            // Newer builds keep their settings in %LOCALAPPDATA%\Claude-Data\<package>.
            for entry in fs::read_dir(local.join("Claude-Data")).into_iter().flatten().flatten() {
                let path = entry.path().join("claude_desktop_config.json");
                if entry.path().is_dir() && entry.file_name().to_string_lossy().starts_with("claude_") {
                    found.push(path);
                }
            }
            let packages = local.join("Packages");
            for entry in fs::read_dir(packages).into_iter().flatten().flatten() {
                if entry.file_name().to_string_lossy().starts_with("Claude_") {
                    let path = entry.path().join("LocalCache").join("Roaming").join("Claude");
                    if path.is_dir() {
                        found.push(path.join("claude_desktop_config.json"));
                    }
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .map_or_else(|| home().map(|home| home.join(".config")), Ok)?;
        found.push(config.join("Claude").join("claude_desktop_config.json"));
    }
    Ok(found)
}

/// Adds the Enquadraê server to a JSON client config, keeping everything else.
fn add_to_json(path: &PathBuf, exe: &str) -> Result<(), String> {
    let unreadable = || format!("Não consegui ler {}. Nada foi mudado.", path.display());
    let mut root = match fs::read_to_string(path) {
        Ok(text) if !text.trim().is_empty() => {
            serde_json::from_str::<Value>(&text).map_err(|_| unreadable())?
        }
        Ok(_) => json!({}),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => json!({}),
        Err(_) => return Err(unreadable()),
    };
    let servers = root
        .as_object_mut()
        .ok_or_else(unreadable)?
        .entry("mcpServers")
        .or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or_else(unreadable)?;
    servers.insert("enquadrae".into(), json!({ "command": exe, "args": ["--mcp"] }));
    if path.exists() {
        let _ = fs::copy(path, path.with_extension("json.enquadrae-backup"));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let text = serde_json::to_string_pretty(&root).map_err(|error| error.to_string())?;
    fs::write(path, text).map_err(|_| format!("Não consegui salvar {}.", path.display()))
}

fn add_to_codex(exe: &str) -> Result<(), String> {
    if exe.contains('\'') {
        return Err("O caminho do Enquadraê tem um caractere que o Codex não aceita.".into());
    }
    let path = home()?.join(".codex").join("config.toml");
    let current = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(_) => return Err(format!("Não consegui ler {}.", path.display())),
    };
    // Drop an older entry so the command always points at this install.
    let mut kept = Vec::new();
    let mut skipping = false;
    for line in current.lines() {
        let header = line.trim_start().starts_with('[');
        if header {
            skipping = line.trim() == "[mcp_servers.enquadrae]";
        }
        if !skipping {
            kept.push(line);
        }
    }
    let mut current = kept.join("\n");
    while current.ends_with("\n\n") {
        current.pop();
    }
    if !current.is_empty() {
        current.push('\n');
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let separator = if current.is_empty() || current.ends_with('\n') { "" } else { "\n" };
    let block = format!("{separator}\n[mcp_servers.enquadrae]\ncommand = '{exe}'\nargs = [\"--mcp\"]\n");
    fs::write(&path, current + &block).map_err(|_| format!("Não consegui salvar {}.", path.display()))
}

#[tauri::command]
pub fn ai_connect(window: WebviewWindow, client: String) -> Result<String, String> {
    ensure_sender(&window)?;
    let exe = std::env::current_exe()
        .map_err(|_| "Não achei o Enquadraê instalado.".to_owned())?
        .to_string_lossy()
        .into_owned();
    let message = match client.as_str() {
        "claude" => {
            for path in claude_desktop_configs()? {
                add_to_json(&path, &exe)?;
            }
            if open::that_detached("claude://claude.ai/new").is_ok() {
                "Abrindo o Claude. Se ele já estava aberto, feche por completo (inclusive na bandeja) e abra de novo."
            } else {
                "Pronto. Feche o Claude por completo (inclusive na bandeja) e abra de novo."
            }
        }
        "claude-code" => {
            add_to_json(&home()?.join(".claude.json"), &exe)?;
            if open_terminal("claude") {
                "Abri o Claude Code num terminal. Peça algo como \"o que o chat está falando?\"."
            } else {
                "Pronto. Abra uma nova sessão do Claude Code."
            }
        }
        "chatgpt" => {
            // The ChatGPT desktop app runs Codex locally and reads the same config.
            add_to_codex(&exe)?;
            if open::that_detached(r"shell:AppsFolder\OpenAI.Codex_2p2nqsd0c76g0!App").is_ok() {
                "Abrindo o ChatGPT. Se ele já estava aberto, feche e abra de novo, e converse pela aba do Codex."
            } else {
                "Pronto. Abra o app do ChatGPT e converse pela aba do Codex."
            }
        }
        "codex" => {
            add_to_codex(&exe)?;
            if open_terminal("codex") {
                "Abri o Codex num terminal. Peça algo como \"o que o chat está falando?\"."
            } else {
                "Pronto. Abra o Codex de novo."
            }
        }
        _ => return Err("Cliente desconhecido.".into()),
    };
    let app = window.app_handle();
    {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        if !settings.ai.clients.contains(&client) {
            settings.ai.clients.push(client);
            persist(app, &settings)?;
        }
    }
    publish(app);
    Ok(message.into())
}

/// Opens a new terminal window running an AI command line app, if it is installed.
fn open_terminal(program: &str) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let installed = std::process::Command::new("where")
            .arg(program)
            .creation_flags(0x0800_0000)
            .output()
            .is_ok_and(|out| out.status.success());
        installed
            && std::process::Command::new("cmd")
                .args(["/c", "start", "", "cmd", "/k", program])
                .creation_flags(0x0800_0000)
                .spawn()
                .is_ok()
    }
    #[cfg(not(windows))]
    {
        let _ = program;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_chat_lines() {
        assert_eq!(
            parse_privmsg("@badge-info=;display-name=Gabs;id=m1;color= :gabs!gabs@gabs.tmi.twitch.tv PRIVMSG #canal :oi :) live"),
            Some(ChatLine { id: "m1".into(), login: "gabs".into(), name: "Gabs".into(), text: "oi :) live".into() })
        );
        assert_eq!(
            parse_privmsg(":mari!mari@x PRIVMSG #canal :salve"),
            Some(ChatLine { id: String::new(), login: "mari".into(), name: "mari".into(), text: "salve".into() })
        );
        assert_eq!(parse_privmsg(":tmi.twitch.tv 001 justinfan1 :Welcome"), None);
    }

    #[test]
    fn builds_queries_and_durations() {
        assert_eq!(with_query("users", &[("login", "a b&c")]), "users?login=a+b%26c");
        assert_eq!(duration(600), "10 min");
        assert_eq!(duration(30), "30 s");
    }
}

/// The app's own viewer counter: live state and viewers, cached so the overlay and OBS
/// share one Twitch request every 20 seconds.
pub fn viewers_json(app: &AppHandle) -> String {
    static CACHE: Mutex<Option<(std::time::Instant, String)>> = Mutex::new(None);
    let mut cache = CACHE.lock().expect("viewers cache");
    if let Some((when, body)) = cache.as_ref() {
        if when.elapsed() < Duration::from_secs(20) {
            return body.clone();
        }
    }
    let body = Twitch::new(app)
        .and_then(|twitch| twitch.get(&format!("streams?user_id={}", twitch.me)))
        .map(|reply| {
            let stream = &reply["data"][0];
            json!({ "live": stream.is_object(), "viewers": stream["viewer_count"].as_u64().unwrap_or(0) })
        })
        .unwrap_or_else(|error| json!({ "live": false, "viewers": 0, "error": error }))
        .to_string();
    *cache = Some((std::time::Instant::now(), body.clone()));
    body
}
