# Histórico de versões

O desenvolvimento começou com o nome **Chat da Live**. Este histórico reúne as mudanças recuperadas do protótipo e dos instaladores locais. O código versionado no Git começa na versão 2.5.1.

## 2.5.1

- Nova marca lilás no painel, no executável e no instalador.
- Ícones Phosphor no painel, com variações duotone na navegação.
- Cartões de alertas passam para uma coluna em janelas estreitas.

## 2.5.0

- Painel reconstruído em React com Vite, Radix Tabs e Motion.
- Navegação lateral entre Chat, Alertas e OBS Studio, com prévia do chat e controles de configuração no painel.
- Mantém as configurações existentes do app e o núcleo em Rust com Tauri.

## 2.4.0

- Nome **Enquadraê** e instalador NSIS para Windows x64.
- Aba OBS Studio com cópia das URLs do chat, dos alertas e do contador para uso como fontes Navegador.

## Builds experimentais em Rust

- Sobreposição transparente do Chat Box do Streamlabs para multistream, com bloqueio de posição e passagem de cliques para o jogo.
- Indicadores de plataforma, emotes, emojis e selos conforme os dados do widget.
- Alertas do Streamlabs e LivePix em janelas silenciadas, contador do Streamlabs e avisos de chegada quando o widget fornece o evento.
- Ocultação gradual das mensagens antigas, salvamento automático dos links e posições e links para @Pdroinho.

## 1.0.0 — Chat da Live

- Protótipo em Electron com interface em português, sobreposição do chat e ajustes de largura, altura, opacidade e posição.
