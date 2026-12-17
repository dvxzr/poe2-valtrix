//! Spanish (Español) Shop strings. A field left out falls back to English (`..EN`).
// `..EN` stays even when every field is translated: fields added later fall back to English.
#![allow(clippy::needless_update)]

use super::{EN, St};

pub static ST: St = St {
    page_subtitle: "Lo que vendiste y compraste, según el registro del juego Client.txt",
    tab_history: "Historial de comercio",
    live: "En vivo",
    live_tip_fmt: "Leyendo {}: solo lectura, líneas nuevas aprox. una vez por segundo.",
    off: "Desactivado",
    not_found: "Registro no encontrado",
    demo_chip: "Datos de demo",

    // Off
    off_title: "Sigue tus intercambios",
    off_text: "Valtrix puede leer el registro de texto del juego, Client.txt, y crear un historial: qué vendiste y compraste, con quién, por cuánto y cuándo.",
    off_point_1: "Solo Client.txt y solo lectura: ni memoria del juego ni otros archivos.",
    off_point_2: "Sin iniciar sesión; el registro no se envía a ningún sitio.",
    off_point_3: "Las entradas se quedan en tu PC; puedes corregirlas o borrarlas.",
    off_enable: "Activar historial de comercio",
    off_settings: "Ajustes",

    // Not found / backfill / import
    nf_title: "Client.txt no encontrado",
    nf_text: "Suele estar en la carpeta del juego: …\\Path of Exile 2\\logs\\Client.txt. Indica la ruta en Ajustes.",
    nf_open_settings: "Indicar ruta",
    bf_title: "¿Importar tus intercambios anteriores?",
    bf_text_fmt: "El registro ya tiene {} de historial. Valtrix puede leerlo entero (por partes, en segundo plano) y recuperar intercambios anteriores, o empezar desde ahora.",
    bf_import: "Importar historial",
    bf_skip: "Empezar desde ahora",
    importing_fmt: "Importando el registro… {}",

    // Summary
    sum_sold: "Vendido",
    sum_bought: "Comprado",
    sum_net: "Balance",
    sum_trades: "Intercambios",
    sum_best: "Mejor venta",
    sum_pending_fmt: "{} pendientes",
    sum_count_fmt: "{} intercambios",
    sum_none: "—",
    sum_rate_note_fmt: "Convertido al tipo de poe.ninja de hoy ({}), no al del momento del intercambio. Solo cuentan los intercambios completados con precio.",
    sum_rate_missing: "Los tipos de cambio aún no se han cargado; los totales aparecerán con los precios.",

    // Filters
    f_all: "Todo",
    f_sold: "Ventas",
    f_bought: "Compras",
    p_all: "Siempre",
    p_today: "Hoy",
    p_week: "7 días",
    p_month: "30 días",
    search_hint: "Objeto o jugador…",
    shown_fmt: "{} de {}",

    // List
    empty_title: "Aún no hay intercambios",
    empty_text: "Los susurros del sitio de comercio («Hi, I would like to buy your…») aparecen aquí en cuanto llegan al juego.",
    no_match: "Nada coincide con los filtros",
    st_requested: "Solicitado",
    st_completed: "Completado",
    st_cancelled: "Cancelado",
    st_not_happened: "No ocurrió",
    st_unknown: "Sin confirmar",
    st_requested_tip: "Llegó un susurro; aún no hay intercambio.",
    st_completed_tip: "Se aceptó una ventana de comercio con este jugador.",
    st_cancelled_tip: "Se canceló una ventana de comercio con este jugador.",
    st_unknown_tip: "No se vio ningún intercambio con este jugador en 30 minutos. Márcalo tú si ocurrió.",
    dir_sold: "Venta",
    dir_bought: "Compra",
    merchant_item: "Vendido a través del mercader",
    merchant_sub_fmt: "{} · el objeto y el precio no están en el registro",
    no_price: "sin precio",
    today_rate_tip: "al tipo de hoy",
    today_fmt: "Hoy, {}",
    yesterday_fmt: "Ayer, {}",
    edited: "editado",

    // Editor
    d_when: "Cuándo",
    d_league: "Liga",
    d_stash: "Pestaña del alijo",
    d_stash_fmt: "«{}», posición {}",
    d_note: "Mensaje",
    d_settled: "Ventana de comercio",
    d_player: "Jugador",
    e_mark_sold: "Marcar como vendido",
    e_mark_bought: "Marcar como comprado",
    e_not_happened: "No ocurrió",
    e_item: "Objeto",
    e_item_hint: "¿Qué era?",
    e_price: "Precio",
    e_save: "Guardar",
    e_delete: "Eliminar",
    e_delete_confirm: "¿Eliminar definitivamente?",
    e_edit_note: "Los cambios se conservan; el registro ya no modifica esta entrada.",

    // Settings card
    s_title: "Registro del juego (Client.txt)",
    s_enable: "Leer el registro del juego",
    s_enable_hint: "Lo usa el historial de comercio (módulo Tienda). Valtrix solo abre el registro de texto Client.txt, en solo lectura: ni memoria del juego, ni otros archivos, ni inicio de sesión. No se envía nada. Desactivado por defecto.",
    s_path: "Ruta de Client.txt",
    s_path_auto: "Detección automática",
    s_detect: "Detectar",
    s_auto: "Auto",
    s_found_fmt: "Leyendo: {}",
    s_detected_none: "Client.txt no encontrado; escribe la ruta a mano.",
    s_missing_fmt: "Archivo no encontrado: {}",
    s_history: "Historial de comercio",
    s_reimport: "Releer todo el registro",
    s_reimport_hint: "Sin duplicados; tus cambios y borrados se conservan.",
    s_clear: "Borrar historial",
    s_clear_confirm: "¿Borrar definitivamente?",
    reset: "Empezar de cero",
    reset_confirm: "¿Seguro? Se borrará todo el historial",
    reset_tip: "Borra todo el historial. A partir de ahora solo se registran intercambios nuevos; los antiguos del registro no volverán.",
    s_store_fmt: "Guardado en {}",

    // Dates
    months: "ene feb mar abr may jun jul ago sept oct nov dic",
    date_fmt: "{d} {m}",
    stash_pos_fmt: "{}×{}",
    ..EN
};
