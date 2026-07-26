import { app } from "./state.svelte";

export type Locale = "pt" | "en";

const pt = {
  "common.cancel": "Cancelar",
  "common.copy": "Copiar",
  "common.external": "Externo",
  "common.noSteamId": "sem SteamID",
  "common.unknownPlayer": "Jogador desconhecido",

  "nav.lobby": "Lobby",
  "nav.history": "Histórico",
  "nav.banlist": "Banlist",
  "nav.settings": "Configurações",
  "sidebar.dbdOpen": "DBD aberto",
  "sidebar.dbdClosed": "DBD fechado",
  "sidebar.provider": "Provedor",
  "sidebar.bannedInLobby": (n: number) =>
    `${n} banido${n > 1 ? "s" : ""} no lobby!`,
  "sidebar.possibleBanned": (n: number) =>
    `${n} possíve${n > 1 ? "is" : "l"} banido${n > 1 ? "s" : ""}`,

  "lobby.title": "Lobby atual",
  "lobby.lastCheck": "Última verificação:",
  "lobby.dbdRunning": "DBD em execução",
  "lobby.dbdNotDetected": "DBD não detectado",
  "lobby.bannedAlert": (n: number) =>
    `Atenção: ${n} jogador${n > 1 ? "es" : ""} da sua banlist ${n > 1 ? "estão" : "está"} no lobby!`,
  "lobby.possibleAlert": (n: number) =>
    `${n} possíve${n > 1 ? "is" : "l"} banido${n > 1 ? "s" : ""} (nome parecido)`,
  "lobby.possibleConfirm": "confirme antes de agir.",
  "lobby.openDbd": "Abra o Dead by Daylight para verificar o lobby.",
  "lobby.noProvider": "Nenhum provedor de lobby ativo.",
  "lobby.noProviderHint":
    "Ative o OCR ou o modo mock nas Configurações para verificar o lobby.",
  "lobby.readFailed": "Falha na leitura do lobby",
  "lobby.waiting": "Aguardando jogadores no lobby...",
  "lobby.waitingHint":
    "(o scan OCR reconhece apenas a tela de lobby — em partida/menu o resultado é vazio)",

  "history.title": "Histórico",
  "history.subtitle":
    "Jogadores vistos nos últimos lobbies — banimentos podem ser feitos aqui, no pós-jogo.",
  "history.clear": "Limpar histórico",
  "history.confirmClear": "Confirmar limpeza?",
  "history.loading": "Carregando histórico...",
  "history.empty": "Nenhum lobby registrado ainda.",
  "history.emptyHint":
    "Com o OCR ligado, os jogadores de cada lobby ficam guardados aqui por 30 dias — mesmo quem saiu antes da partida começar.",
  "history.playerCount": (n: number) => `${n} jogador${n > 1 ? "es" : ""}`,
  "history.bannedCount": (n: number) => `${n} banido${n > 1 ? "s" : ""}`,

  "banlist.count": (n: number) =>
    `${n} jogador${n === 1 ? "" : "es"} na lista`,
  "banlist.add": "Adicionar",
  "banlist.searchPlaceholder": "Buscar por nome, SteamID ou nota...",
  "banlist.empty":
    "Banlist vazia. Adicione jogadores pelo lobby ou manualmente.",
  "banlist.noResults": "Nenhum resultado para a busca.",
  "banlist.notePlaceholder": "Nota...",
  "banlist.saveNote": "Salvar nota",
  "banlist.editNote": "Editar nota",
  "banlist.addNote": "adicionar nota...",
  "banlist.confirmRemove": "Clique de novo para confirmar",
  "banlist.remove": "Remover",

  "addBan.title": "Adicionar à banlist",
  "addBan.inputLabel": "SteamID64, URL do perfil ou vanity (requer API key)",
  "addBan.inputPlaceholder": "76561198... ou steamcommunity.com/id/...",
  "addBan.search": "Buscar",
  "addBan.platformHint":
    "Jogadores de outras plataformas (globinho) só podem ser banidos a partir do lobby, pelo nome.",
  "addBan.noteLabel": "Nota (opcional)",
  "addBan.notePlaceholder": "Ex.: facecamper, tóxico no chat...",
  "addBan.ban": "Banir",

  "player.otherPlatform": "Outra plataforma (Epic/Xbox/console)",
  "player.inBanlist": "Na banlist",
  "player.possibleBanned": "Possível banido (nome parecido)",

  "settings.title": "Configurações",
  "settings.subtitle": "Steam API, provedor de lobby e alertas",
  "settings.language": "Idioma",
  "settings.languageHelp":
    "Idioma da interface. Automático segue o idioma do sistema.",
  "settings.languageAuto": "Automático",
  "settings.steamApi": "Steam Web API",
  "settings.steamApiHelp":
    "Usada para buscar nick/avatar atualizados das entradas Steam da banlist e para adicionar manualmente por SteamID/URL.",
  "settings.steamApiKeyGen": "Gere sua chave em",
  "settings.cookieLabel":
    "Cookie steamLoginSecure (opcional — fallback da resolução de SteamID)",
  "settings.cookieHelp1":
    "O app primeiro tenta resolver o SteamID pelo palpite de vanity (anônimo, sem cookie). Se falhar, usa este cookie na busca de usuários do steamcommunity. Como obter: steamcommunity.com logado → F12 → Application → Cookies → copie o valor de",
  "settings.cookieHelp2":
    ". Fica salvo só localmente e é enviado apenas ao steamcommunity.com.",
  "settings.lobbyProvider": "Provedor de lobby",
  "settings.ocr": "OCR (leitura de tela)",
  "settings.ocrHelp": "Lê os nomes do lobby com o OCR nativo do Windows",
  "settings.mock": "Modo mock (simulado)",
  "settings.mockHelp":
    "Simula um lobby rotativo (usado quando o OCR está desligado)",
  "settings.ocrInfo":
    "O scan roda só com o DBD aberto e visível (não minimizado). Jogadores em modo anônimo (nome igual ao do personagem) são ignorados. A correspondência é por nome — SteamID só existe para entradas adicionadas manualmente.",
  "settings.monitoring": "Monitoramento",
  "settings.pollInterval":
    "Intervalo de verificação do lobby/OCR (segundos, mín. 2)",
  "settings.alertSound": "Som de alerta",
  "settings.alertSoundHelp": "Toca quando um banido é detectado no lobby",
  "settings.updates": "Atualizações",
  "settings.updatesHelp": "O app verifica automaticamente a cada 1 hora",
  "settings.currentVersion": "versão atual:",
  "settings.checkNow": "Verificar agora",
  "settings.checking": "Verificando...",
  "settings.save": "Salvar",

  "update.title": "Atualização disponível",
  "update.available1": "A versão",
  "update.available2":
    "está disponível. Deseja instalar agora? O app será reiniciado.",
  "update.downloading": (p: number) => `Baixando... ${p}%`,
  "update.installing": "Instalando...",
  "update.notNow": "Agora não",
  "update.now": "Atualizar agora",

  "toast.bannedInLobby": (names: string) => `Banido no lobby: ${names}`,
  "toast.possibleInLobby": (names: string) =>
    `Possível banido no lobby (nome parecido): ${names}`,
  "toast.loadFailed": (e: unknown) => `Falha ao carregar dados: ${fmtError(e)}`,
  "toast.settingsSaved": "Configurações salvas",
  "toast.settingsLoadFailed": (e: unknown) =>
    `Falha ao carregar configurações: ${fmtError(e)}`,
  "toast.historyCleared": "Histórico limpo",
  "toast.historyLoadFailed": (e: unknown) =>
    `Falha ao carregar histórico: ${fmtError(e)}`,
  "toast.historyClearFailed": (e: unknown) =>
    `Falha ao limpar histórico: ${fmtError(e)}`,
  "toast.removed": "Removido da banlist",
  "toast.banned": (name: string) => `${name} banido`,
  "toast.copied": "Copiado",
  "toast.copyFailed": "Falha ao copiar",
  "toast.latestVersion": "Você já está na versão mais recente",
  "toast.updateCheckFailed": (e: unknown) =>
    `Falha ao verificar atualizações: ${fmtError(e)}`,
  "toast.updateInstallFailed": (e: unknown) =>
    `Falha ao instalar atualização: ${fmtError(e)}`,

  "err.settings_save": "Falha ao salvar configurações",
  "err.banlist_save": "Falha ao salvar a banlist",
  "err.history_save": "Falha ao salvar o histórico",
  "err.banlist_duplicate": "Jogador já está na banlist",
  "err.banlist_not_found": "Jogador não encontrado na banlist",
  "err.ocr_task": "Falha na tarefa de OCR",
  "err.input_empty": "Entrada vazia",
  "err.bad_profile_url": "URL de perfil inválida",
  "err.unknown_steam_url": "URL da Steam não reconhecida",
  "err.bad_steamid64": "SteamID64 deve ter 17 dígitos e começar com 7656",
  "err.bad_input_format":
    "Formato inválido. Use SteamID64, URL do perfil ou vanity.",
  "err.steam_request": "Falha na requisição à Steam",
  "err.steam_response": "Resposta inválida da Steam",
  "err.steam_api": "Erro da Steam",
  "err.profile_not_found": "Perfil não encontrado",
  "err.request": "Falha na requisição",
  "err.response_read": "Falha ao ler resposta",
  "err.search_request": "Falha na busca do steamcommunity",
  "err.search_status": "steamcommunity respondeu",
  "err.window_not_found":
    "Janela do DBD não encontrada (o jogo está minimizado?)",
  "err.window_rect": "Falha ao obter dimensões da janela do DBD",
  "err.window_too_small": "Janela do DBD pequena demais",
  "err.window_minimized": "Janela do DBD minimizada",
  "err.window_offscreen": "Janela do DBD fora de qualquer tela",
  "err.capture_offscreen": "Recorte da janela fora da tela",
  "err.list_screens": "Falha ao listar telas",
  "err.capture": "Falha na captura de tela",
  "err.capture_timeout": "Timeout na captura (janela sem frames)",
  "err.ocr_unavailable": "OCR indisponível",
  "err.ocr_start": "Falha ao iniciar OCR",
  "err.ocr_failed": "Falha no OCR",
  "err.bitmap": "Falha ao processar imagem capturada",
  "err.template": "Template do globo inválido",
};

const en: typeof pt = {
  "common.cancel": "Cancel",
  "common.copy": "Copy",
  "common.external": "External",
  "common.noSteamId": "no SteamID",
  "common.unknownPlayer": "Unknown player",

  "nav.lobby": "Lobby",
  "nav.history": "History",
  "nav.banlist": "Banlist",
  "nav.settings": "Settings",
  "sidebar.dbdOpen": "DBD open",
  "sidebar.dbdClosed": "DBD closed",
  "sidebar.provider": "Provider",
  "sidebar.bannedInLobby": (n) =>
    `${n} banned player${n > 1 ? "s" : ""} in the lobby!`,
  "sidebar.possibleBanned": (n) =>
    `${n} possible banned player${n > 1 ? "s" : ""}`,

  "lobby.title": "Current lobby",
  "lobby.lastCheck": "Last checked:",
  "lobby.dbdRunning": "DBD running",
  "lobby.dbdNotDetected": "DBD not detected",
  "lobby.bannedAlert": (n) =>
    `Warning: ${n} player${n > 1 ? "s" : ""} from your banlist ${n > 1 ? "are" : "is"} in the lobby!`,
  "lobby.possibleAlert": (n) =>
    `${n} possible banned player${n > 1 ? "s" : ""} (similar name)`,
  "lobby.possibleConfirm": "confirm before acting.",
  "lobby.openDbd": "Open Dead by Daylight to check the lobby.",
  "lobby.noProvider": "No lobby provider active.",
  "lobby.noProviderHint":
    "Enable OCR or mock mode in Settings to check the lobby.",
  "lobby.readFailed": "Failed to read the lobby",
  "lobby.waiting": "Waiting for players in the lobby...",
  "lobby.waitingHint":
    "(the OCR scan only recognizes the lobby screen — in a match or menu the result is empty)",

  "history.title": "History",
  "history.subtitle":
    "Players seen in recent lobbies — bans can be made here, after the match.",
  "history.clear": "Clear history",
  "history.confirmClear": "Confirm clear?",
  "history.loading": "Loading history...",
  "history.empty": "No lobbies recorded yet.",
  "history.emptyHint":
    "With OCR on, players from each lobby are kept here for 30 days — even those who left before the match started.",
  "history.playerCount": (n) => `${n} player${n > 1 ? "s" : ""}`,
  "history.bannedCount": (n) => `${n} banned`,

  "banlist.count": (n) => `${n} player${n === 1 ? "" : "s"} in the list`,
  "banlist.add": "Add",
  "banlist.searchPlaceholder": "Search by name, SteamID or note...",
  "banlist.empty": "Banlist is empty. Add players from the lobby or manually.",
  "banlist.noResults": "No results for this search.",
  "banlist.notePlaceholder": "Note...",
  "banlist.saveNote": "Save note",
  "banlist.editNote": "Edit note",
  "banlist.addNote": "add note...",
  "banlist.confirmRemove": "Click again to confirm",
  "banlist.remove": "Remove",

  "addBan.title": "Add to banlist",
  "addBan.inputLabel": "SteamID64, profile URL or vanity (requires API key)",
  "addBan.inputPlaceholder": "76561198... or steamcommunity.com/id/...",
  "addBan.search": "Search",
  "addBan.platformHint":
    "Players from other platforms (globe icon) can only be banned from the lobby, by name.",
  "addBan.noteLabel": "Note (optional)",
  "addBan.notePlaceholder": "E.g.: facecamper, toxic in chat...",
  "addBan.ban": "Ban",

  "player.otherPlatform": "Other platform (Epic/Xbox/console)",
  "player.inBanlist": "In the banlist",
  "player.possibleBanned": "Possible banned player (similar name)",

  "settings.title": "Settings",
  "settings.subtitle": "Steam API, lobby provider and alerts",
  "settings.language": "Language",
  "settings.languageHelp":
    "Interface language. Automatic follows the system language.",
  "settings.languageAuto": "Automatic",
  "settings.steamApi": "Steam Web API",
  "settings.steamApiHelp":
    "Used to fetch up-to-date nick/avatar for the Steam entries in the banlist and to add manually by SteamID/URL.",
  "settings.steamApiKeyGen": "Generate your key at",
  "settings.cookieLabel":
    "steamLoginSecure cookie (optional — SteamID resolution fallback)",
  "settings.cookieHelp1":
    "The app first tries to resolve the SteamID via vanity guess (anonymous, no cookie). If that fails, it uses this cookie in the steamcommunity user search. How to get it: log in at steamcommunity.com → F12 → Application → Cookies → copy the value of",
  "settings.cookieHelp2":
    ". It is stored only locally and sent only to steamcommunity.com.",
  "settings.lobbyProvider": "Lobby provider",
  "settings.ocr": "OCR (screen reading)",
  "settings.ocrHelp": "Reads lobby names with the Windows native OCR",
  "settings.mock": "Mock mode (simulated)",
  "settings.mockHelp": "Simulates a rotating lobby (used when OCR is off)",
  "settings.ocrInfo":
    "The scan runs only while DBD is open and visible (not minimized). Players in anonymous mode (name equal to the character's) are ignored. Matching is by name — SteamID only exists for manually added entries.",
  "settings.monitoring": "Monitoring",
  "settings.pollInterval": "Lobby/OCR check interval (seconds, min. 2)",
  "settings.alertSound": "Alert sound",
  "settings.alertSoundHelp": "Plays when a banned player is detected in the lobby",
  "settings.updates": "Updates",
  "settings.updatesHelp": "The app checks automatically every 1 hour",
  "settings.currentVersion": "current version:",
  "settings.checkNow": "Check now",
  "settings.checking": "Checking...",
  "settings.save": "Save",

  "update.title": "Update available",
  "update.available1": "Version",
  "update.available2": "is available. Install now? The app will restart.",
  "update.downloading": (p) => `Downloading... ${p}%`,
  "update.installing": "Installing...",
  "update.notNow": "Not now",
  "update.now": "Update now",

  "toast.bannedInLobby": (names) => `Banned player in the lobby: ${names}`,
  "toast.possibleInLobby": (names) =>
    `Possible banned in the lobby (similar name): ${names}`,
  "toast.loadFailed": (e) => `Failed to load data: ${fmtError(e)}`,
  "toast.settingsSaved": "Settings saved",
  "toast.settingsLoadFailed": (e) => `Failed to load settings: ${fmtError(e)}`,
  "toast.historyCleared": "History cleared",
  "toast.historyLoadFailed": (e) => `Failed to load history: ${fmtError(e)}`,
  "toast.historyClearFailed": (e) => `Failed to clear history: ${fmtError(e)}`,
  "toast.removed": "Removed from banlist",
  "toast.banned": (name) => `${name} banned`,
  "toast.copied": "Copied",
  "toast.copyFailed": "Failed to copy",
  "toast.latestVersion": "You are already on the latest version",
  "toast.updateCheckFailed": (e) => `Failed to check for updates: ${fmtError(e)}`,
  "toast.updateInstallFailed": (e) => `Failed to install update: ${fmtError(e)}`,

  "err.settings_save": "Failed to save settings",
  "err.banlist_save": "Failed to save the banlist",
  "err.history_save": "Failed to save history",
  "err.banlist_duplicate": "Player is already in the banlist",
  "err.banlist_not_found": "Player not found in the banlist",
  "err.ocr_task": "OCR task failed",
  "err.input_empty": "Empty input",
  "err.bad_profile_url": "Invalid profile URL",
  "err.unknown_steam_url": "Unrecognized Steam URL",
  "err.bad_steamid64": "SteamID64 must have 17 digits and start with 7656",
  "err.bad_input_format": "Invalid format. Use SteamID64, profile URL or vanity.",
  "err.steam_request": "Steam request failed",
  "err.steam_response": "Invalid response from Steam",
  "err.steam_api": "Steam error",
  "err.profile_not_found": "Profile not found",
  "err.request": "Request failed",
  "err.response_read": "Failed to read response",
  "err.search_request": "steamcommunity search failed",
  "err.search_status": "steamcommunity responded",
  "err.window_not_found": "DBD window not found (is the game minimized?)",
  "err.window_rect": "Failed to get the DBD window dimensions",
  "err.window_too_small": "DBD window too small",
  "err.window_minimized": "DBD window is minimized",
  "err.window_offscreen": "DBD window is outside every screen",
  "err.capture_offscreen": "Window crop is off-screen",
  "err.list_screens": "Failed to list screens",
  "err.capture": "Screen capture failed",
  "err.capture_timeout": "Capture timed out (window produced no frames)",
  "err.ocr_unavailable": "OCR unavailable",
  "err.ocr_start": "Failed to start OCR",
  "err.ocr_failed": "OCR failed",
  "err.bitmap": "Failed to process captured image",
  "err.template": "Invalid globe template",
};

export type MessageKey = keyof typeof pt;

const dicts: Record<Locale, typeof pt> = { pt, en };

export function currentLocale(): Locale {
  const lang = app.settings.language;
  if (lang === "pt" || lang === "en") return lang;
  return navigator.language?.toLowerCase().startsWith("pt") ? "pt" : "en";
}

export function t<K extends MessageKey>(key: K): (typeof pt)[K] {
  return dicts[currentLocale()][key];
}

export function dateLocale(): string {
  return currentLocale() === "pt" ? "pt-BR" : "en-US";
}

const ERR_RE = /^err\.([a-z_]+)(?:\|([\s\S]*))?$/;

export function fmtError(e: unknown): string {
  const raw = String(e);
  const m = ERR_RE.exec(raw);
  if (!m) return raw;
  const base = dicts[currentLocale()][`err.${m[1]}` as MessageKey];
  if (typeof base !== "string") return raw;
  const detail = m[2]?.trim();
  return detail ? `${base}: ${detail}` : base;
}
