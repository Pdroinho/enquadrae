//! `enquadrae --mcp`: a Model Context Protocol server over stdio for Claude, Codex and
//! other AI clients. It holds no Twitch login: each tool call goes to the open
//! Enquadraê, which asks the person before changing anything.

use serde_json::{json, Value};
use std::{
    io::{BufRead, Write},
    path::PathBuf,
    time::Duration,
};

const IDENTIFIER: &str = "br.chatdalive.desktop";

fn tools() -> Value {
    let none = json!({ "type": "object", "properties": {} });
    let text = |name: &str, about: &str| json!({ "type": "object", "properties": { name: { "type": "string", "description": about } }, "required": [name] });
    let user = |extra: Value| {
        let mut schema = json!({ "type": "object", "properties": { "user": { "type": "string", "description": "Nome de usuário na Twitch, sem @." }, "reason": { "type": "string", "description": "Motivo (opcional)." } }, "required": ["user"] });
        if let Value::Object(more) = extra {
            schema["properties"].as_object_mut().expect("properties").extend(more);
        }
        schema
    };
    json!([
        { "name": "read_chat", "description": "Lê as mensagens mais recentes do chat da live do streamer.",
          "inputSchema": { "type": "object", "properties": { "limit": { "type": "integer", "minimum": 1, "maximum": 100, "description": "Quantas mensagens (padrão 30)." } } } },
        { "name": "get_stream", "description": "Mostra título, categoria, seguidores, inscritos e se a live está no ar, com espectadores.", "inputSchema": none },
        { "name": "search_category", "description": "Procura categorias (jogos) da Twitch pelo nome.", "inputSchema": text("query", "O que procurar.") },
        { "name": "show_notice", "description": "Mostra um aviso curto na tela de alertas da live. Não precisa de permissão.",
          "inputSchema": { "type": "object", "properties": { "title": { "type": "string", "description": "Até 40 caracteres." }, "text": { "type": "string", "description": "Até 160 caracteres." } } } },
        { "name": "set_title", "description": "Troca o título da live. O streamer confirma no Enquadraê.", "inputSchema": text("title", "Novo título, até 140 caracteres.") },
        { "name": "set_category", "description": "Troca a categoria (jogo) da live. O streamer confirma.", "inputSchema": text("name", "Nome da categoria.") },
        { "name": "send_chat", "description": "Manda uma mensagem no chat com a conta do streamer. O streamer confirma.", "inputSchema": text("message", "A mensagem.") },
        { "name": "announce", "description": "Faz um anúncio destacado no chat. O streamer confirma.", "inputSchema": text("message", "O anúncio.") },
        { "name": "create_poll", "description": "Cria uma enquete na live. O streamer confirma.",
          "inputSchema": { "type": "object", "properties": {
              "title": { "type": "string", "description": "A pergunta, até 60 caracteres." },
              "choices": { "type": "array", "items": { "type": "string" }, "minItems": 2, "maxItems": 5, "description": "De 2 a 5 opções, até 25 caracteres cada." },
              "seconds": { "type": "integer", "minimum": 15, "maximum": 1800, "description": "Duração (padrão 120)." } },
            "required": ["title", "choices"] } },
        { "name": "create_clip", "description": "Cria um clipe dos últimos segundos da live.", "inputSchema": none },
        { "name": "shoutout", "description": "Dá um shoutout oficial da Twitch para outro canal. O streamer confirma.",
          "inputSchema": { "type": "object", "properties": { "user": { "type": "string", "description": "Canal, sem @." } }, "required": ["user"] } },
        { "name": "timeout_user", "description": "Silencia alguém no chat por um tempo. O streamer confirma.",
          "inputSchema": user(json!({ "seconds": { "type": "integer", "minimum": 1, "maximum": 1209600, "description": "Duração em segundos (padrão 600)." } })) },
        { "name": "ban_user", "description": "Bane alguém do canal. O streamer confirma.", "inputSchema": user(json!({})) },
        { "name": "unban_user", "description": "Desbane ou tira o silêncio de alguém. O streamer confirma.", "inputSchema": user(json!({})) },
        { "name": "delete_message", "description": "Apaga a mensagem mais recente de alguém no chat (ou a que contém um trecho). O streamer confirma.",
          "inputSchema": { "type": "object", "properties": { "user": { "type": "string", "description": "Quem mandou, sem @." }, "contains": { "type": "string", "description": "Trecho da mensagem (opcional)." } }, "required": ["user"] } },
        { "name": "clear_chat", "description": "Limpa o chat inteiro. O streamer confirma.", "inputSchema": none },
        { "name": "chat_mode", "description": "Liga ou desliga um modo do chat. O streamer confirma.",
          "inputSchema": { "type": "object", "properties": {
              "mode": { "type": "string", "enum": ["slow", "emotes", "followers", "subscribers", "unique"], "description": "slow: lento; emotes: só emotes; followers: só seguidores; subscribers: só inscritos; unique: sem mensagens repetidas." },
              "on": { "type": "boolean", "description": "Ligar (true) ou desligar (false)." },
              "seconds": { "type": "integer", "description": "slow: espera entre mensagens (3 a 120). followers: há quanto tempo precisa seguir, em segundos." } },
            "required": ["mode", "on"] } },
        { "name": "poll_status", "description": "Mostra a enquete mais recente e os votos.", "inputSchema": none },
        { "name": "end_poll", "description": "Encerra a enquete que está rolando. O streamer confirma.", "inputSchema": none },
        { "name": "create_prediction", "description": "Abre um palpite (aposta com pontos do canal). O streamer confirma.",
          "inputSchema": { "type": "object", "properties": {
              "title": { "type": "string", "description": "A pergunta, até 45 caracteres." },
              "outcomes": { "type": "array", "items": { "type": "string" }, "minItems": 2, "maxItems": 10, "description": "De 2 a 10 opções, até 25 caracteres cada." },
              "seconds": { "type": "integer", "minimum": 30, "maximum": 1800, "description": "Tempo para apostar (padrão 120)." } },
            "required": ["title", "outcomes"] } },
        { "name": "prediction_status", "description": "Mostra o palpite mais recente, com pessoas e pontos em cada opção.", "inputSchema": none },
        { "name": "finish_prediction", "description": "Fecha as apostas (lock), dá o resultado (resolve) ou cancela (cancel) o palpite aberto. O streamer confirma.",
          "inputSchema": { "type": "object", "properties": {
              "action": { "type": "string", "enum": ["lock", "resolve", "cancel"] },
              "winner": { "type": "string", "description": "Para resolve: o nome exato da opção vencedora." } },
            "required": ["action"] } },
        { "name": "start_raid", "description": "Começa uma raid para outro canal. O streamer confirma.",
          "inputSchema": { "type": "object", "properties": { "user": { "type": "string", "description": "Canal, sem @." } }, "required": ["user"] } },
        { "name": "cancel_raid", "description": "Cancela a raid que está esperando. O streamer confirma.", "inputSchema": none },
        { "name": "add_marker", "description": "Marca o momento atual da live para achar depois na edição.", "inputSchema": { "type": "object", "properties": { "description": { "type": "string", "description": "Nota curta (opcional)." } } } },
        { "name": "recent_followers", "description": "Total de seguidores e os 10 mais recentes.", "inputSchema": none },
        { "name": "set_vip", "description": "Dá ou tira VIP de alguém. O streamer confirma.",
          "inputSchema": { "type": "object", "properties": { "user": { "type": "string", "description": "Sem @." }, "give": { "type": "boolean", "description": "true dá, false tira." } }, "required": ["user", "give"] } },
        { "name": "set_moderator", "description": "Dá ou tira moderador de alguém. O streamer confirma.",
          "inputSchema": { "type": "object", "properties": { "user": { "type": "string", "description": "Sem @." }, "give": { "type": "boolean", "description": "true dá, false tira." } }, "required": ["user", "give"] } },
        { "name": "run_ad", "description": "Roda um intervalo de anúncios agora. O streamer confirma.",
          "inputSchema": { "type": "object", "properties": { "seconds": { "type": "integer", "enum": [30, 60, 90, 120, 150, 180] } } } },
    ])
}

fn settings_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?;
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
    Some(base.join(IDENTIFIER).join("settings.json"))
}

fn token() -> Option<String> {
    let bytes = std::fs::read(settings_path()?).ok()?;
    let settings: Value = serde_json::from_slice(&bytes).ok()?;
    settings["ai"]["token"].as_str().filter(|token| !token.is_empty()).map(str::to_owned)
}

fn call(params: &Value) -> Value {
    let (text, error) = forward(params);
    json!({ "content": [{ "type": "text", "text": text }], "isError": error })
}

fn forward(params: &Value) -> (String, bool) {
    let Some(token) = token() else {
        return ("Ligue o assistente de IA no Enquadraê (em Início) e tente de novo.".into(), true);
    };
    let client = CLIENT.get().map(String::as_str).unwrap_or_default();
    let body = json!({ "name": params["name"], "arguments": params["arguments"], "client": client }).to_string();
    let reply = ureq::post(&format!("http://127.0.0.1:{}/mcp", super::LOCAL_PORT))
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", "application/json")
        .timeout(Duration::from_secs(150))
        .send_string(&body);
    match reply {
        Ok(reply) => match reply.into_json::<Value>() {
            Ok(value) => (
                value["text"].as_str().unwrap_or_default().to_owned(),
                value["error"].as_bool().unwrap_or(true),
            ),
            Err(_) => ("Resposta estranha do Enquadraê.".into(), true),
        },
        Err(ureq::Error::Status(_, reply)) => (
            reply
                .into_json::<Value>()
                .ok()
                .and_then(|value| value["error"].as_str().map(str::to_owned))
                .unwrap_or_else(|| "O Enquadraê recusou o pedido.".into()),
            true,
        ),
        Err(_) => ("O Enquadraê está fechado. Abra o app e tente de novo.".into(), true),
    }
}

/// Tells the app which AI app just started us, so the panel can show it connected.
static CLIENT: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn hello(client: &str) {
    let _ = CLIENT.set(client.to_owned());
    let Some(token) = token() else { return };
    let body = json!({ "hello": client }).to_string();
    let _ = ureq::post(&format!("http://127.0.0.1:{}/mcp", super::LOCAL_PORT))
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", "application/json")
        .timeout(Duration::from_secs(3))
        .send_string(&body);
}

pub fn run() {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            let reply = json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "Parse error" } });
            let _ = writeln!(out, "{reply}");
            let _ = out.flush();
            continue;
        };
        // Notifications (no id) need no answer.
        let Some(id) = message.get("id").cloned() else { continue };
        let result = match message["method"].as_str().unwrap_or_default() {
            "initialize" => Ok({
                hello(message["params"]["clientInfo"]["name"].as_str().unwrap_or_default());
                json!({
                "protocolVersion": message["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "enquadrae", "version": env!("CARGO_PKG_VERSION") },
                "instructions": "Ferramentas da live do streamer pelo Enquadraê. Ações que mudam o canal pedem confirmação na tela dele; se ele negar, não insista.",
                })
            }),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": tools() })),
            // Desktop apps ask for these too; an empty list keeps them from logging errors.
            "resources/list" => Ok(json!({ "resources": [] })),
            "resources/templates/list" => Ok(json!({ "resourceTemplates": [] })),
            "prompts/list" => Ok(json!({ "prompts": [] })),
            "tools/call" => Ok(call(&message["params"])),
            _ => Err(json!({ "code": -32601, "message": "Method not found" })),
        };
        let reply = match result {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err(error) => json!({ "jsonrpc": "2.0", "id": id, "error": error }),
        };
        let _ = writeln!(out, "{reply}");
        let _ = out.flush();
    }
}
