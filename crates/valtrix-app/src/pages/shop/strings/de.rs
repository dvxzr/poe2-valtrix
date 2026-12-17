//! German (Deutsch) Shop strings. A field left out falls back to English (`..EN`).
// `..EN` stays even when every field is translated: fields added later fall back to English.
#![allow(clippy::needless_update)]

use super::{EN, St};

pub static ST: St = St {
    page_subtitle: "Was du verkauft und gekauft hast — aus dem Spiel-Log Client.txt",
    tab_history: "Handelsverlauf",
    live: "Live",
    live_tip_fmt: "{} wird gelesen — nur lesend, neue Zeilen etwa einmal pro Sekunde.",
    off: "Aus",
    not_found: "Log nicht gefunden",
    demo_chip: "Demodaten",

    // Off
    off_title: "Behalte deine Trades im Blick",
    off_text: "Valtrix kann das Text-Log des Spiels, Client.txt, lesen und daraus einen Verlauf erstellen: was du verkauft und gekauft hast, mit wem, für wie viel und wann.",
    off_point_1: "Nur Client.txt, nur lesend — kein Spielspeicher, keine anderen Dateien.",
    off_point_2: "Kein Login; das Log wird nirgendwohin gesendet.",
    off_point_3: "Einträge bleiben auf deinem PC; du kannst sie korrigieren oder löschen.",
    off_enable: "Handelsverlauf aktivieren",
    off_settings: "Einstellungen",

    // Not found / backfill / import
    nf_title: "Client.txt nicht gefunden",
    nf_text: "Meist liegt es im Spielordner: …\\Path of Exile 2\\logs\\Client.txt. Lege den Pfad in den Einstellungen fest.",
    nf_open_settings: "Pfad festlegen",
    bf_title: "Frühere Trades importieren?",
    bf_text_fmt: "Das Log umfasst bereits {}. Valtrix kann alles lesen (stückweise, im Hintergrund) und frühere Trades übernehmen — oder ab jetzt beginnen.",
    bf_import: "Verlauf importieren",
    bf_skip: "Ab jetzt beginnen",
    importing_fmt: "Log wird importiert… {}",

    // Summary
    sum_sold: "Verkauft",
    sum_bought: "Gekauft",
    sum_net: "Saldo",
    sum_trades: "Trades",
    sum_best: "Bester Verkauf",
    sum_pending_fmt: "{} offen",
    sum_count_fmt: "{} Trades",
    sum_none: "—",
    sum_rate_note_fmt: "Umgerechnet zum heutigen Kurs von poe.ninja ({}), nicht zum Kurs beim Handel. Es zählen nur abgeschlossene Trades mit Preis.",
    sum_rate_missing: "Kurse sind noch nicht geladen — Summen erscheinen, sobald Preise da sind.",

    // Filters
    f_all: "Alle",
    f_sold: "Verkauft",
    f_bought: "Gekauft",
    p_all: "Gesamt",
    p_today: "Heute",
    p_week: "7 Tage",
    p_month: "30 Tage",
    search_hint: "Gegenstand oder Spieler…",
    shown_fmt: "{} von {}",

    // List
    empty_title: "Noch keine Trades",
    empty_text: "Flüsternachrichten der Handelsseite („Hi, I would like to buy your…“) erscheinen hier, sobald sie im Spiel ankommen.",
    no_match: "Nichts passt zu den Filtern",
    st_requested: "Angefragt",
    st_completed: "Erledigt",
    st_cancelled: "Abgebrochen",
    st_not_happened: "Nicht erfolgt",
    st_unknown: "Unbestätigt",
    st_requested_tip: "Eine Flüsternachricht kam an; noch kein Handel.",
    st_completed_tip: "Ein Handelsfenster mit diesem Spieler wurde angenommen.",
    st_cancelled_tip: "Ein Handelsfenster mit diesem Spieler wurde abgebrochen.",
    st_unknown_tip: "Innerhalb von 30 Minuten war kein Handel mit diesem Spieler zu sehen. Markiere ihn selbst, falls er stattfand.",
    dir_sold: "Verkauf",
    dir_bought: "Kauf",
    merchant_item: "Über den Händler verkauft",
    merchant_sub_fmt: "{} · Gegenstand und Preis stehen nicht im Log",
    no_price: "kein Preis",
    today_rate_tip: "zum heutigen Kurs",
    today_fmt: "Heute, {}",
    yesterday_fmt: "Gestern, {}",
    edited: "bearbeitet",

    // Editor
    d_when: "Wann",
    d_league: "Liga",
    d_stash: "Truhenreiter",
    d_stash_fmt: "„{}“, Position {}",
    d_note: "Nachricht",
    d_settled: "Handelsfenster",
    d_player: "Spieler",
    e_mark_sold: "Als verkauft markieren",
    e_mark_bought: "Als gekauft markieren",
    e_not_happened: "Nicht erfolgt",
    e_item: "Gegenstand",
    e_item_hint: "Was war es?",
    e_price: "Preis",
    e_save: "Speichern",
    e_delete: "Löschen",
    e_delete_confirm: "Endgültig löschen?",
    e_edit_note: "Änderungen bleiben erhalten; das Log ändert diesen Eintrag nicht mehr.",

    // Settings card
    s_title: "Spiel-Log (Client.txt)",
    s_enable: "Spiel-Log lesen",
    s_enable_hint: "Für den Handelsverlauf (Modul Shop). Valtrix öffnet nur das Text-Log Client.txt, nur lesend: kein Spielspeicher, keine anderen Dateien, kein Login. Nichts wird gesendet. Standardmäßig aus.",
    s_path: "Pfad zu Client.txt",
    s_path_auto: "Automatisch erkennen",
    s_detect: "Suchen",
    s_auto: "Auto",
    s_found_fmt: "Gelesen wird: {}",
    s_detected_none: "Client.txt nicht gefunden — gib den Pfad manuell ein.",
    s_missing_fmt: "Datei nicht gefunden: {}",
    s_history: "Handelsverlauf",
    s_reimport: "Ganzes Log neu einlesen",
    s_reimport_hint: "Keine Duplikate; deine Änderungen und Löschungen bleiben erhalten.",
    s_clear: "Verlauf leeren",
    s_clear_confirm: "Endgültig leeren?",
    reset: "Neu beginnen",
    reset_confirm: "Sicher? Der ganze Verlauf wird gelöscht",
    reset_tip: "Löscht den gesamten Verlauf. Ab jetzt werden nur neue Trades erfasst — alte aus dem Log kommen nicht zurück.",
    s_store_fmt: "Gespeichert in {}",

    // Dates
    months: "Jan. Feb. März Apr. Mai Juni Juli Aug. Sep. Okt. Nov. Dez.",
    date_fmt: "{d}. {m}",
    stash_pos_fmt: "{}×{}",
    ..EN
};
