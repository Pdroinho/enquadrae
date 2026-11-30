# Enquadraê

Chat, alertas e audiência para lives no Windows. Use as sobreposições transparentes por cima do jogo ou copie os widgets para compor uma cena no OBS Studio.

## Download e versões

Baixe o instalador x64 e consulte as notas na [página de versões](https://github.com/Pdroinho/enquadrae/releases). As mudanças anteriores também estão no [histórico](CHANGELOG.md).

## Primeiros passos

1. Execute o instalador x64 e abra **Enquadraê** pelo menu Iniciar.
2. Em **Chat**, cole a URL do Chat Box do Streamlabs. Em **Alertas**, configure a Caixa de alertas e o Contador de espectadores do Streamlabs ou cole o link de incorporação do LivePix.
3. Abra a janela desejada, arraste pela barra de título e trave a posição para liberar os cliques. **Ctrl + Shift + F9** alterna o travamento do chat.

Os links e as posições são salvos no PC. As janelas de alertas do Enquadraê são silenciadas no WebView2. O app usa as mesmas configurações da versão experimental **Chat da Live** no mesmo perfil do Windows.

O Chat Box reúne os chats das plataformas que você configurou no Streamlabs. O contador usa um widget separado. Os avisos de chegada dependem dos eventos que a fonte fornece. Trate as URLs dos widgets como credenciais e evite compartilhá-las em prints ou commits.

## OBS Studio

Na aba **OBS Studio**, copie a URL do widget desejado. Na cena do OBS, adicione uma fonte **Navegador**, deixe **Arquivo local** desativado e cole a URL. Use as dimensões indicadas como ponto de partida. Para mutar o alerta na transmissão, ative **Controlar áudio pelo OBS** e silencie a fonte no mixer.

O OBS renderiza cada widget com o visual do serviço de origem. Opacidade, fade, posicionamento e avisos de chegada do Enquadraê se aplicam às janelas do app. A troca de URL em uma fonte do OBS é feita nas propriedades da fonte. [Documentação do OBS](https://obsproject.com/kb/browser-source)

## Compilar no Windows

Use Windows x64, Rust estável com MSVC, Visual Studio Build Tools com C++ para desktop, WebView2 e Node.js.

```powershell
npm ci
npm run build
cargo test --locked
npx --yes --package @tauri-apps/cli@2.13.0 tauri build --bundles nsis --ci
```

O painel usa React, Radix Tabs, Phosphor e Motion, com build local via Vite. O instalador NSIS sai em `target/release/bundle/nsis/`. A compilação local usa o WebView2 disponível no Windows. Em máquinas sem WebView2, o instalador baixa o bootstrapper oficial. O instalador distribuído sem certificado pode exibir o aviso do Windows para editores desconhecidos.

O fluxo **Instalador Windows** também gera o instalador e a soma SHA-256 nos artefatos do GitHub Actions. Ao publicar uma tag de versão, o fluxo também envia esses arquivos ao GitHub Releases.

## Criador

Acompanhe [@Pdroinho na Twitch](https://www.twitch.tv/Pdroinho) e [@Pdroinho no X](https://x.com/Pdroinho).
