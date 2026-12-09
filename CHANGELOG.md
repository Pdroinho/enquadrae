# Histórico de versões

O desenvolvimento começou com o nome **Chat da Live**. Este histórico reúne as mudanças recuperadas do protótipo e dos instaladores locais. O código versionado no Git começa na versão 2.5.1.

## 2.7.2

- Corrige a aba Chat, que abria vazia.
- Ajusta o logo do assistente de IA no Início.
- Eventos dos alertas redesenhados: cada um mostra como a frase vai ficar e abre para editar a frase, pôr imagem e testar.
- Escolha de som redesenhada, com prévia em cada som e o seu arquivo junto dos outros.
- Título e linha de baixo editáveis em cada alerta, com {mensagem} para o que o espectador escreveu, ou escondidos.
- Assistente de IA conecta no app do ChatGPT e no app do Claude mais recente, e abre o Claude numa conversa nova.
- Status da IA mais limpo: um logo por empresa, com a bolinha verde quando conectado.
- Rodapé da barra lateral refeito.
- Corrige os controles da Janela que apareciam vazios.

## 2.7.1

- O chat e os alertas voltam para cima quando um jogo ou app tenta ficar por cima deles.
- As janelas voltam exatamente onde você deixou, mesmo bem no topo da tela, e não descem mais ao travar.
- Frase própria para cada alerta, com {quantidade} e {recompensa}.
- Som do alerta revisto: seu som aparece com nome, dá pra usar, trocar ou remover; o volume agora toca a prévia certa enquanto você arrasta.
- Ao conectar um app de IA, o Enquadraê abre o app e mostra quando ele está conectado.
- Painel mais leve: sons e imagens dos alertas não trafegam mais a cada atualização.

## 2.7.0

- Assistente de IA (opcional, desligado por padrão): o Claude, o Claude Code ou o Codex leem o chat e veem a live; trocam título e categoria; criam clipe, marcador, enquete e palpite; dão shoutout, raid e anúncio; e moderam (apagar, limpar, silenciar, banir, modos do chat, VIP e moderador). Tudo que mexe no canal pede Permitir ou Negar no Enquadraê antes.
- Na aba Alertas, os cartões não ficam mais por baixo da prévia em janelas estreitas.
- Som dos alertas: escolha entre cinco sons (Kalimba, Moeda, Sino, Bolha, Digital) ou envie o seu, com volume e botão Ouvir.
- Imagem ou GIF nos alertas: uma para todos e, se quiser, uma diferente para cada evento (follow, inscrição, presente, bits, raid e pontos).
- Contador de espectadores próprio, direto da Twitch, sem precisar do Streamlabs. O do Streamlabs continua como opção.
- Passos do Início com a logo de cada plataforma e a marca "Opcional" mais discreta.
- Rodapé mais limpo: "Feito por Pdroinho" e atalhos só com ícone para a Twitch e o X.
- Avisos de outros apps (opcional): Stream Deck, n8n ou um script mostram um card na tela de alertas, com senha e só deste computador.
- Código licenciado sob a GPL 3.0.

## 2.6.4

- A busca por versão nova não esbarra mais no limite de consultas do GitHub, então o aviso de atualização aparece sempre que houver versão nova.
- Instaladores gerados mais rápido no GitHub.

## 2.6.3

- Na configuração inicial dá para marcar os dois lugares ao mesmo tempo: na live pelo OBS e por cima do jogo.
- Os passos para ligar o OBS ficaram alinhados, com as teclas dentro da frase.
- Nova opção Começar de cima no chat, para quem deixa o chat no topo da tela.
- Sumir quando o chat parar virou uma fileira de botões, no lugar do menu suspenso.

## 2.6.2

- O app procura versão nova no GitHub ao abrir e a cada 6 horas. Com um clique em Atualizar agora, ele baixa, confere o arquivo, instala e reabre sozinho, sem mexer nas configurações. No Linux, o botão abre a página de download.

## 2.6.1

- Uso de processador parado cai de cerca de 5% para menos de 0,1%: o painel não redesenha mais a tela sem parar e dorme quando fica na bandeja.
- Memória total menor, perto de 270 MB com chat, alertas e LivePix abertos.

## 2.6.0

**Linux**
- Primeira versão para Linux, em AppImage e .deb.

**Configuração inicial**
- Primeira abertura guiada em 4 passos: conectar a conta, escolher onde aparece (OBS ou por cima do jogo), conectar o OBS e o LivePix. Cada opção mostra os limites antes da escolha.
- As janelas só aparecem depois de terminar a configuração. Dá para refazer em **Configurar do zero**.

**Contas**
- **Entrar com a Twitch**: preenche o canal e libera follows e resgates de pontos nos alertas.
- **Conectar Streamlabs**: login dentro do app, que encontra o link dos widgets sozinho. Um link só preenche chat, alertas e contador.

**Chat próprio da Twitch**
- Lê o chat só pelo nome do canal, sem widget, na tela e no OBS.
- Selos oficiais da Twitch, inclusive os de inscrito do canal (com login).
- Três temas limpos (Limpo, Caixa, Enquadraê) e aviso de primeira mensagem.
- Corrige mensagens novas que sumiam quando a janela enchia.

**Alertas próprios**
- Follows, subs, presentes, bits, raids e resgates, com texto grande contornado.
- Funciona sem login (pelo chat) e completo com login (EventSub).
- Corrige os alertas do Streamlabs que não apareciam (link `/alert-box/v3`, redirecionamentos e mídia automática).

**LivePix**
- Cartão próprio com dois passos e botão que cola o link copiado. O alerta se ajusta ao tamanho da janela sem cortar.
- Aparece na tela Início quando configurado e nunca é oferecido como fonte do OBS.

**Som**
- Uma chave só para o som dos alertas na sua tela, desligada por padrão, com explicação de por que o som pode sair duplicado na live (Áudio da área de trabalho do OBS).
- Novo som dos alertas: um toque macio e característico, que fica mais curto e baixo quando muitos alertas chegam juntos.

**OBS**
- Procura o OBS sozinho, pede senha só quando precisa e põe o chat e os alertas na cena com um clique.

**Janelas e uso diário**
- Um botão **Travar tudo** e o atalho **Ctrl + Shift + F9** para todas as janelas.
- Moldura igual no chat e nos alertas durante o ajuste. Travar não muda mais o tamanho e acontece com transição suave.
- Lembra o que estava aberto, onde e se estava travado: na próxima abertura tudo volta pronto para a live.
- Fechar o painel manda o app para a bandeja; abrir de novo não cria uma segunda cópia.
- Janelas de sobreposição sem maximizar e minimizar.
- Corrige a borda clássica do Windows que aparecia ao travar.

**Painel**
- Visual refeito: tela Início com interruptores grandes, troca de abas sem salto, logos oficiais das plataformas e nenhum emoji.
- Só a aba aberta fica carregada, o que deixa o app mais leve.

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
