//! Portuguese, Brazil (Português (Brasil)) Shop strings. A field left out falls back to English (`..EN`).
// `..EN` stays even when every field is translated: fields added later fall back to English.
#![allow(clippy::needless_update)]

use super::{EN, St};

pub static ST: St = St {
    page_subtitle: "O que você vendeu e comprou, a partir do log do jogo Client.txt",
    tab_history: "Histórico de trocas",
    live: "Ao vivo",
    live_tip_fmt: "Lendo {}: só leitura, linhas novas cerca de uma vez por segundo.",
    off: "Desligado",
    not_found: "Log não encontrado",
    demo_chip: "Dados de demo",

    // Off
    off_title: "Acompanhe suas trocas",
    off_text: "O Valtrix pode ler o log de texto do jogo, Client.txt, e montar um histórico: o que você vendeu e comprou, com quem, por quanto e quando.",
    off_point_1: "Só o Client.txt e só leitura: nada de memória do jogo nem outros arquivos.",
    off_point_2: "Sem login; o log nunca é enviado a lugar nenhum.",
    off_point_3: "Os registros ficam no seu PC; você pode corrigi-los ou excluí-los.",
    off_enable: "Ativar histórico de trocas",
    off_settings: "Ajustes",

    // Not found / backfill / import
    nf_title: "Client.txt não encontrado",
    nf_text: "Ele costuma ficar na pasta do jogo: …\\Path of Exile 2\\logs\\Client.txt. Defina o caminho nos Ajustes.",
    nf_open_settings: "Definir caminho",
    bf_title: "Importar suas trocas anteriores?",
    bf_text_fmt: "O log já tem {} de histórico. O Valtrix pode ler tudo (em partes, em segundo plano) e recuperar trocas anteriores, ou começar a partir de agora.",
    bf_import: "Importar histórico",
    bf_skip: "Começar agora",
    importing_fmt: "Importando o log… {}",

    // Summary
    sum_sold: "Vendido",
    sum_bought: "Comprado",
    sum_net: "Saldo",
    sum_trades: "Trocas",
    sum_best: "Melhor venda",
    sum_pending_fmt: "{} pendentes",
    sum_count_fmt: "{} trocas",
    sum_none: "—",
    sum_rate_note_fmt: "Convertido pela cotação de hoje do poe.ninja ({}), não pela cotação na hora da troca. Só contam trocas concluídas com preço.",
    sum_rate_missing: "As cotações ainda não carregaram; os totais aparecem quando os preços estiverem disponíveis.",

    // Filters
    f_all: "Todas",
    f_sold: "Vendas",
    f_bought: "Compras",
    p_all: "Sempre",
    p_today: "Hoje",
    p_week: "7 dias",
    p_month: "30 dias",
    search_hint: "Item ou jogador…",
    shown_fmt: "{} de {}",

    // List
    empty_title: "Nenhuma troca ainda",
    empty_text: "Sussurros do site de trocas (\"Hi, I would like to buy your…\") aparecem aqui assim que chegam no jogo.",
    no_match: "Nada corresponde aos filtros",
    st_requested: "Solicitada",
    st_completed: "Concluída",
    st_cancelled: "Cancelada",
    st_not_happened: "Não ocorreu",
    st_unknown: "Não confirmada",
    st_requested_tip: "Chegou um sussurro; ainda não houve troca.",
    st_completed_tip: "Uma janela de troca com este jogador foi aceita.",
    st_cancelled_tip: "Uma janela de troca com este jogador foi cancelada.",
    st_unknown_tip: "Nenhuma troca com este jogador foi vista em 30 minutos. Marque você mesmo se ela aconteceu.",
    dir_sold: "Venda",
    dir_bought: "Compra",
    merchant_item: "Vendido pelo mercador",
    merchant_sub_fmt: "{} · item e preço não ficam no log",
    no_price: "sem preço",
    today_rate_tip: "pela cotação de hoje",
    today_fmt: "Hoje, {}",
    yesterday_fmt: "Ontem, {}",
    edited: "editado",

    // Editor
    d_when: "Quando",
    d_league: "Liga",
    d_stash: "Aba do baú",
    d_stash_fmt: "\"{}\", posição {}",
    d_note: "Mensagem",
    d_settled: "Janela de troca",
    d_player: "Jogador",
    e_mark_sold: "Marcar como vendido",
    e_mark_bought: "Marcar como comprado",
    e_not_happened: "Não ocorreu",
    e_item: "Item",
    e_item_hint: "O que era?",
    e_price: "Preço",
    e_save: "Salvar",
    e_delete: "Excluir",
    e_delete_confirm: "Excluir de vez?",
    e_edit_note: "As edições são mantidas; o log não altera mais este registro.",

    // Settings card
    s_title: "Log do jogo (Client.txt)",
    s_enable: "Ler o log do jogo",
    s_enable_hint: "Usado pelo histórico de trocas (módulo Loja). O Valtrix abre só o log de texto Client.txt, em modo leitura: sem memória do jogo, sem outros arquivos, sem login. Nada é enviado. Desligado por padrão.",
    s_path: "Caminho do Client.txt",
    s_path_auto: "Detectar automaticamente",
    s_detect: "Detectar",
    s_auto: "Auto",
    s_found_fmt: "Lendo: {}",
    s_detected_none: "Client.txt não encontrado; digite o caminho manualmente.",
    s_missing_fmt: "Arquivo não encontrado: {}",
    s_history: "Histórico de trocas",
    s_reimport: "Reler o log inteiro",
    s_reimport_hint: "Sem duplicatas; suas edições e exclusões são mantidas.",
    s_clear: "Limpar histórico",
    s_clear_confirm: "Limpar de vez?",
    reset: "Começar do zero",
    reset_confirm: "Certeza? Todo o histórico será apagado",
    reset_tip: "Apaga todo o histórico. Daqui em diante só trocas novas são registradas; as antigas do log não voltam.",
    s_store_fmt: "Salvo em {}",

    // Dates
    months: "jan fev mar abr mai jun jul ago set out nov dez",
    date_fmt: "{d} {m}",
    stash_pos_fmt: "{}×{}",
    ..EN
};
