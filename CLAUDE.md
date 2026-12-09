# Enquadraê

App Tauri 2 para streamers: widgets de chat, alertas da Twitch e fontes para o OBS. Backend em Rust (`src/`), painel em React (`frontend/`), páginas servidas ao OBS em HTML puro (`ui/`). Visual descrito em `DESIGN.md`.

## Regras

- Escreva textos de interface, commits e CHANGELOG em português.
- Sem emoji na interface e nada de visual genérico: siga `DESIGN.md` (grafite, lilás, Phosphor, Bricolage/Instrument Sans).
- O app precisa continuar leve: nada de dependência nova sem necessidade, nada de polling apertado, mídia pesada fora do snapshot.
- Commit, push, tag ou lançamento só quando pedido.
- Não dê estimativas de tempo.

## Estrutura

- `src/main.rs`: estado, snapshot enviado ao painel, comandos Tauri.
- `src/look.rs`: estilo dos alertas, textos próprios, imagens e som (`set_alert_media`, `alert_media`). O snapshot leva só versões da mídia (`media: {chave: versão}`); o arquivo é buscado à parte.
- `src/alerts.rs`, `src/connect.rs`: Twitch (EventSub, login).
- `src/bridge.rs`: assistente de IA. Grava a config MCP nos apps (Claude Code, Claude desktop, Codex), recebe chamadas em `POST /mcp` e marca os clientes vistos.
- `src/mcp.rs`: servidor MCP por stdio (`enquadrae.exe --mcp`), repassa `tools/call` ao servidor local.
- Servidor local na porta 47895; páginas do OBS em `ui/`, mídia dos alertas em `/alert-media/<chave>`.
- `frontend/main.jsx` + `frontend/panel.css`: painel inteiro.

## Rodar e testar

- `npx vite build` gera `web-dist`, que o Rust embute.
- Não há CLI do Tauri: para abrir o app, `cargo build` com `ENQUADRAE_TWITCH_CLIENT_ID=tt22lti7oliactwlwh9za0u6qr5gc7` (ID público) e rode `target/debug/enquadrae.exe`. Se o visual não mudar, toque em `src/main.rs` para forçar o re-embed.
- `cargo test` deve passar.
- Apague `target/debug` ao terminar.

## Lançamento

1. Versão em `tauri.conf.json`, `package.json`, `Cargo.toml` e `package-lock.json` (2 lugares).
2. No `CHANGELOG.md`, troque `## Próxima versão` por `## X.Y.Z`.
3. `cargo test`, commit, tag anotada `vX.Y.Z`, push de main e da tag. O workflow `installers.yml` gera os instaladores.
