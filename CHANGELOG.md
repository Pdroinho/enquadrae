# Histórico de versões

O desenvolvimento começou com o nome **Chat da Live**. Este histórico reúne as mudanças recuperadas do protótipo e dos instaladores locais. O código versionado no Git começa na versão 2.5.1.

## 2.5.2

- Atualiza o ícone dos atalhos do Windows, incluindo o menu Iniciar e a barra de tarefas.
- Adiciona a publicação do instalador x64 com SHA-256 no GitHub Releases.

## 2.5.1

- Nova marca lilás no painel, no executável e no instalador.
- Ícones Phosphor no painel, com variações duotone na navegação.
- Cartões de alertas passam para uma coluna em janelas estreitas.

## 2.5.0

- Painel reconstruído em React com Vite, Radix Tabs e Motion.
- Navegação lateral entre Chat, Alertas e OBS Studio, com prévia do chat e controles de configuração no painel.
- Mantém as configurações existentes do app e o núcleo em Rust com Tauri.

## 2.4.0

- Nome **Enquadraê**, identidade em grafite e menta e instalador NSIS para Windows x64.
- Aba OBS Studio com cópia das URLs do chat, dos alertas e do contador para uso como fontes Navegador.

## 2.3.1 — Chat da Live

- Salva links válidos assim que são colados.
- Salva e restaura a posição de cada janela separadamente.

## 2.3.0 — Chat da Live

- Alertas do Streamlabs e do LivePix em janelas silenciadas, com um widget separado para a contagem de espectadores.
- Mensagens antigas somem gradualmente após um período ajustável de inatividade, inicialmente de 25 segundos.
- Opção de avisar quando uma pessoa envia sua primeira mensagem da sessão.
- Links para @Pdroinho na Twitch e no X.

## 2.2.0 — Chat da Live (build intermediária)

- Base para janelas separadas de alertas e audiência, com integração ao WebView2.

## 2.1.0 — Chat da Live

- Remove a moldura nativa ao travar a sobreposição e libera os cliques para o jogo.
- Atualiza o painel com ícones, tipografia Bricolage Grotesque e prévia das mensagens.
- Mostra logos das plataformas e preserva os selos, emojis e emotes fornecidos pelo widget.

## 2.0.1 — Chat da Live

- Corrige a aceitação das URLs do Chat Box que incluem /v1/.
- Abre a página de configuração da Caixa de chat diretamente no Streamlabs.
- Refina a interface com Segoe UI, controles compactos e prévia sob demanda.

## 2.0.0 — Chat da Live

- Migra o app de Electron para Rust e Tauri, com WebView2 no Windows.
- Sobreposição transparente para o Chat Box do Streamlabs, com ajuste de dimensões, opacidade e posição.

## 1.0.0 — Chat da Live

- Protótipo em Electron com interface em português, sobreposição do chat e ajustes de largura, altura, opacidade e posição.
