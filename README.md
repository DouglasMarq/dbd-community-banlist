# DBD Community Banlist

Aplicativo desktop (Tauri 2 + Svelte 5) para manter uma **banlist pessoal** de jogadores de Dead by Daylight: quando o jogo está aberto, o app lê o lobby **por OCR da tela** e **alerta** se algum jogador da sua banlist estiver presente. Cada lobby lido fica registrado num **histórico**, para você banir no pós-jogo quem mereceu durante a partida.

![DBD Community Banlist](docs/marketing.gif)

## Stack

- **Backend:** Tauri 2 (Rust) — captura de janela, OCR nativo do Windows, Steam Web API, watcher de lobby, persistência em JSON
- **Frontend:** Svelte 5 (runes) + Vite + TypeScript — sem Virtual DOM
- **UI:** Tailwind CSS 4, bits-ui (Dialog/Switch), lucide-svelte (ícones), transições nativas do Svelte

## Como rodar

Pré-requisitos: Windows 10/11, Node 20+, pnpm, Rust stable, WebView2.

```bash
pnpm install
pnpm tauri dev
```

Build de produção:

```bash
pnpm tauri build
```

## Como funciona a detecção de lobby (OCR)

Com o DBD aberto, a cada intervalo de verificação o app:

1. Localiza a janela do DBD (pelo PID do processo) e captura a área de cliente.
2. Roda o **OCR nativo do Windows** (`Windows.Media.Ocr` — mesmo motor do PowerToys Text Extractor, nada para instalar).
3. Monta blocos de jogador: linha do **personagem** + linha do **nick** logo abaixo.
4. **Modo anônimo:** se o nick é exatamente o nome do personagem, o jogador é **ignorado por completo** (regra fixa).
5. **Próprio usuário:** detectado automaticamente via `loginusers.vdf` local da Steam (conta `MostRecent`) e excluído do lobby — sem configuração.
6. **Globinho:** detecta o ícone de globo ao lado do nome do personagem por *template matching* (NCC binário com limiar de Otsu por região + varredura de tamanhos 10–40px, `assets/globe-template.png`). Com globo = outra plataforma (Epic/Xbox/console); sem globo = Steam.
7. Compara com a banlist e emite `lobby-update` para o frontend.

### Níveis de correspondência

| Match | Quando | Alerta |
|---|---|---|
| **Exato** | SteamID igual, **ou** nome idêntico (normalizado) na mesma plataforma | banner vermelho, toast, som, janela piscando |
| **Possível** | nome semelhante (≥ 85%, Levenshtein normalizado) na mesma plataforma | banner amarelo + toast informativo |

A normalização de nomes dobra maiúsculas/minúsculas, acentos e **confusões visuais típicas de OCR** (`B/3/8`, `I/1/L`, `O/0`, `S/5`, `Z/2`, `G/6`) dos dois lados da comparação.

### Limitações (importantes)

- **SteamID via OCR é opcional e vem em duas vias:** (1) **palpite de vanity** anônimo — tenta `/id/<nick>/?xml=1` e confirma pelo nome do perfil (resolve quem tem vanity == nick, sem cookie nem key); (2) **fallback com cookie** `steamLoginSecure` — busca de usuários do steamcommunity, só aceita nome **idêntico** ao do lobby. Cache de 1h, orçamento de 2 chamadas por tick.
- A busca de usuários do steamcommunity **exige login** — por isso o cookie é necessário (buscar por nome sem sessão não funciona desde que a Steam restringiu). Já a **resolução de perfil** (SteamID/URL/vanity → nome/avatar) funciona sem login via `?xml=1`, então adicionar manualmente à banlist **não exige API key** (a key só adiciona atualização automática de nicks).
- A correspondência por nome pode gerar **falsos positivos** (nicks iguais/parecidos em pessoas diferentes) — por isso existe o nível "possível".
- O scan só funciona com a janela do DBD **visível** (não minimizada) e reconhece apenas a **tela de lobby** (em partida/menu o resultado é vazio).
- Personagens novos: a lista usada para o modo anônimo fica em `src-tauri/src/roster.rs` (sincronizada com [deadbydaylight.wiki.gg](https://deadbydaylight.wiki.gg/wiki/Survivors) — `scripts/extract-wiki-names.mjs` extrai os nomes da API MediaWiki) e pode ser estendida sem rebuild criando `characters.json` (`["Nome do Personagem", ...]`) em `%APPDATA%/com.dbdbanlist.app/`.
- **Skins lendárias** (que mudam o nome exibido, ex.: `HINAKO SHIMIZU` = skin da Cheryl Mason): os ~56 nomes vêm embutidos no roster e são **atualizados automaticamente em runtime** via API do dbd.tricky.lol (`customizations?type=outfit`, cache `legendary.json` com TTL de 24h — skins novas entram sem rebuild).

### Stats do dbd.tricky.lol

Jogadores com SteamID conhecido ganham uma linha de stats no card — bloodpoints, rank de survivor/killer e horas de jogo — via API pública do [dbd.tricky.lol](https://dbd.tricky.lol) (sem auth; cache de 1h, máx. 2 buscas por tick; jogadores fora do índice deles simplesmente não mostram stats).

### Histórico de lobbies (banir no pós-jogo)

A decisão de banir costuma nascer do comportamento **durante a partida** — mas aí a tela de lobby já não existe. Por isso cada sessão de lobby lida pelo OCR vira um registro no histórico (`history.json`):

- **Sessão** = período contínuo com jogadores no lobby; lobby vazio por mais de 2 min (partida rolou, DBD fechou) fecha a sessão e o próximo lobby abre outra.
- Cada registro guarda o **superset** dos jogadores vistos (inclusive quem deu dodge), com SteamID/avatar quando resolvidos pelos mesmos mecanismos do lobby.
- A tela **Histórico** lista as sessões recentes e permite **banir dali mesmo** (mesmo dialog do lobby); quem já está na banlist aparece marcado, inclusive bans feitos depois da partida.
- Retenção: 200 sessões ou 30 dias, o que vier primeiro. Só o provedor OCR alimenta o histórico (mock é demo).

## Configuração

Na tela **Configurações** do app:

- **Steam API key** — para nicks/avatares atualizados das entradas Steam da banlist e adição manual. Gere em <https://steamcommunity.com/dev/apikey>.
- **Cookie steamLoginSecure** (opcional) — habilita a busca de jogadores Steam por nome (resolve SteamID dos jogadores do lobby). Como obter: steamcommunity.com logado → F12 → Application → Cookies → copie o valor de `steamLoginSecure`. **Fica salvo apenas localmente** (`settings.json`) e é enviado somente ao steamcommunity.com. Se o cookie expirar/você deslogar, a busca para de funcionar silenciosamente — basta atualizar o valor.
- **OCR (leitura de tela)** — provedor de lobby principal (padrão: ligado).
- **Modo mock** — simula lobby rotativo quando o OCR está desligado (demo/teste).
- **Intervalo de verificação** — padrão 5s (OCR leva ~0,3s por scan).
- **Som de alerta**.

Dados em `%APPDATA%/com.dbdbanlist.app/` (`settings.json`, `banlist.json`, `history.json`, `characters.json` opcional).

## Uso

1. Entre num lobby de DBD — a tela **Lobby** mostra os jogadores lidos (nick + plataforma).
2. **Adicionar à banlist** direto do card do jogador (funciona para globinho e Steam), ou manualmente pela **Banlist** (Steam, via SteamID/URL/vanity com API key).
3. Banido entrou no lobby → alerta vermelho; nome parecido → alerta amarelo de "possível".
4. Acabou a partida e alguém mereceu o ban? Abra o **Histórico**, ache a sessão e bana por lá — não precisa decorar o nick.

## Estrutura

```
src/                    # frontend Svelte
  lib/api.ts            # wrappers invoke/listen do Tauri
  lib/state.svelte.ts   # estado global (runes)
  lib/components/       # Sidebar, Toasts, PlayerCard, AddBanDialog
  lib/pages/            # LobbyPage, HistoryPage, BanlistPage, SettingsPage
src-tauri/src/
  lib.rs                # comandos Tauri + watcher do lobby
  process.rs            # PID do processo do DBD (sysinfo)
  capture.rs            # janela do DBD + captura de tela (Win32 + screenshots)
  ocr.rs                # wrapper do Windows.Media.Ocr
  lobby/ocr_provider.rs # pipeline: OCR -> blocos -> anônimo -> globinho
  lobby/mock.rs         # provedor simulado
  matching.rs           # normalização + similaridade de nomes
  roster.rs             # personagens (modo anônimo)
  steam.rs              # Steam Web API (GetPlayerSummaries, ResolveVanityURL)
  banlist.rs            # CRUD + persistência da banlist
  history.rs            # histórico de sessões de lobby (banir no pós-jogo)
  tricky.rs             # stats do dbd.tricky.lol por SteamID
src-tauri/assets/globe-template.png   # template do globinho (NCC)
scripts/extract-globe.ps1             # reextrai o template da screenshot
scripts/gen-icon.mjs                  # gera app-icon.png
video/                                # vídeo de marketing (Remotion 4)
  src/Marketing.tsx                   # composição (10s, 1080p30)
  public/app-icon.png                 # cópia do ícone do app
docs/marketing.gif                    # GIF renderizado usado neste README
```

## Testes

```bash
cd src-tauri
cargo test   # 57 testes: parsing Steam, matching, roster, banlist,
             # histórico, mock e parsing de chat do lobby
pnpm build   # build do frontend
```

## Vídeo de marketing

O GIF do topo é gerado com [Remotion](https://remotion.dev) a partir de `video/`. Para regenerar:

```bash
cd video
pnpm install
npx remotion render src/index.ts Marketing out/marketing.mp4
ffmpeg -i out/marketing.mp4 -vf "fps=30,scale=1920:1080:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=128[p];[s1][p]paletteuse=dither=bayer:bayer_scale=4" ../docs/marketing.gif
```
