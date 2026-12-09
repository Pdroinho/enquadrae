# Enquadraê

Chat, alertas e LivePix para lives, no Windows e no Linux. Use as janelas transparentes por cima do jogo ou ponha o chat e os alertas na cena do OBS Studio com um clique.

## Download

Na [página de versões](https://github.com/Pdroinho/enquadrae/releases), baixe:

- **Windows:** `enquadrae-<versão>-windows-x64-setup.exe`.
- **Linux:** `enquadrae-<versão>-linux-x86_64.AppImage` (qualquer distribuição: marque como executável e abra) ou `enquadrae-<versão>-linux-amd64.deb` (Ubuntu, Debian, Mint, Pop!_OS).

O que mudou em cada versão está no [histórico](CHANGELOG.md).

## Primeiros passos

Na primeira abertura, o Enquadraê mostra uma configuração guiada em 4 passos:

1. **Conectar:** entre com a Twitch (recomendado), digite só o nome do canal ou conecte o Streamlabs. Cada opção mostra os limites antes da escolha.
2. **Onde aparece:** no OBS ou por cima do jogo. No OBS, o app encontra o OBS sozinho e põe o chat e os alertas na cena.
3. **LivePix:** cole o link do widget de Alertas, se usar.
4. **Pronto:** as janelas abrem. Arraste para o lugar e use **Travar tudo** ou **Ctrl + Shift + F9**.

O app lembra o que estava aberto, onde e se estava travado. Fechar o painel deixa o app na bandeja do sistema. O som dos alertas na sua tela vem desligado: o OBS grava todo som do PC, então o som da tela iria para a live em dobro.

Trate os links dos widgets como senhas e evite mostrá-los em prints ou commits.

## OBS Studio

Na aba **OBS Studio**, copie a URL do widget desejado. Na cena do OBS, adicione uma fonte **Navegador**, deixe **Arquivo local** desativado e cole a URL. Use as dimensões indicadas como ponto de partida. Para mutar o alerta na transmissão, ative **Controlar áudio pelo OBS** e silencie a fonte no mixer.

O OBS renderiza cada widget com o visual do serviço de origem. Opacidade, fade, posicionamento e avisos de chegada do Enquadraê se aplicam às janelas do app. A troca de URL em uma fonte do OBS é feita nas propriedades da fonte. [Documentação do OBS](https://obsproject.com/kb/browser-source)

## Assistente de IA (Claude, Codex)

Opcional e desligado por padrão. Em **Início**, no passo 4, clique em **Ligar**, autorize as permissões novas na Twitch e escolha o app de IA que você usa: o Enquadraê se cadastra sozinho nele.

Depois é só pedir. O que ele faz:

- **Ver:** ler o chat, ver a live (título, categoria, espectadores, seguidores, inscritos), seguidores recentes, resultado da enquete e do palpite.
- **Live:** trocar título e categoria, marcar um momento para a edição, criar clipe, rodar anúncio, dar e cancelar raid.
- **Interagir:** mandar mensagem, anúncio destacado, shoutout, enquete (criar e encerrar) e palpite (abrir, fechar apostas, dar o resultado ou cancelar).
- **Moderar:** apagar mensagem, limpar o chat, silenciar, banir e desbanir, modos do chat (lento, só emotes, só seguidores, só inscritos, sem repetidas), dar e tirar VIP e moderador.

Ver é livre. Tudo que mexe no canal ou em alguém abre um **Permitir / Negar** no Enquadraê antes de acontecer.

Para outros clientes MCP, o comando é `enquadrae.exe --mcp` (stdio). O Enquadraê precisa estar aberto.

Quer algo parecido fora do Enquadraê? O [stream-mcp](https://github.com/vinimvarjao/stream-mcp) também funciona bem com ele.

## Avisos de outros apps

Também opcional: em **Alertas › Extras: avisos de outros apps**. Com ele ligado, Stream Deck, n8n ou um script mostram um card na tela de alertas:

```
curl -X POST http://127.0.0.1:47895/notify -H "Authorization: Bearer SUA_SENHA" -d "{\"title\":\"Build\",\"text\":\"terminou\"}"
```

Só aceita pedidos deste computador com a senha do painel. Navegadores são sempre recusados.

## Compilar no Windows

Use Windows x64, Rust estável com MSVC, Visual Studio Build Tools com C++ para desktop, WebView2 e Node.js.

```powershell
npm ci
npm run build
cargo test --locked
npx --yes --package @tauri-apps/cli@2.13.0 tauri build --bundles nsis --ci
```

O painel usa React, Radix Tabs, Phosphor e Motion, com build local via Vite. O instalador NSIS sai em `target/release/bundle/nsis/`. A compilação local usa o WebView2 disponível no Windows. Em máquinas sem WebView2, o instalador baixa o bootstrapper oficial. O instalador distribuído sem certificado pode exibir o aviso do Windows para editores desconhecidos.

O fluxo **Instaladores** do GitHub Actions gera o instalador do Windows e os pacotes do Linux, cada um com a soma SHA-256. Ao publicar uma tag de versão, ele envia todos à página de versões. Para compilar no Linux, instale `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` e `libxdo-dev` e rode `npx tauri build --bundles deb,appimage`.

## Criador

Acompanhe [@Pdroinho na Twitch](https://www.twitch.tv/Pdroinho) e [@Pdroinho no X](https://x.com/Pdroinho).

## Licença

Copyright (C) 2026 Pdroinho

O código do Enquadraê é software livre sob a [GNU GPL 3.0 ou posterior](LICENSE). Você pode usar, estudar, modificar e redistribuir, desde que:

- mantenha este aviso de autoria e dê o crédito ao projeto original;
- distribua qualquer versão modificada também sob a GPL 3.0, com o código aberto;
- deixe claro o que você mudou.

O nome **Enquadraê** e o logo não fazem parte da licença: uma versão modificada precisa de outro nome e outro logo.
