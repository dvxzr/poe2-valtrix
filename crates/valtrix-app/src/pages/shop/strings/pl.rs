//! Polish (Polski) Shop strings. A field left out falls back to English (`..EN`).
// `..EN` stays even when every field is translated: fields added later fall back to English.
#![allow(clippy::needless_update)]

use super::{EN, St};

pub static ST: St = St {
    page_subtitle: "Co sprzedałeś i kupiłeś — według dziennika gry Client.txt",
    tab_history: "Historia transakcji",
    live: "Na żywo",
    live_tip_fmt: "Czytam {} — tylko do odczytu, nowe wiersze mniej więcej co sekundę.",
    off: "Wyłączone",
    not_found: "Nie znaleziono dziennika",
    demo_chip: "Dane demo",

    // Off
    off_title: "Śledź swoje transakcje",
    off_text: "Valtrix może czytać tekstowy dziennik gry Client.txt i tworzyć z niego historię: co sprzedałeś i kupiłeś, z kim, za ile i kiedy.",
    off_point_1: "Tylko Client.txt i tylko odczyt — bez pamięci gry i innych plików.",
    off_point_2: "Bez logowania; dziennik nigdzie nie jest wysyłany.",
    off_point_3: "Wpisy zostają na twoim komputerze; możesz je poprawiać i usuwać.",
    off_enable: "Włącz historię transakcji",
    off_settings: "Ustawienia",

    // Not found / backfill / import
    nf_title: "Nie znaleziono Client.txt",
    nf_text: "Zwykle leży w folderze gry: …\\Path of Exile 2\\logs\\Client.txt. Podaj ścieżkę w ustawieniach.",
    nf_open_settings: "Podaj ścieżkę",
    bf_title: "Zaimportować wcześniejsze transakcje?",
    bf_text_fmt: "Dziennik ma już {} historii. Valtrix może przeczytać go w całości (po kawałku, w tle) i znaleźć wcześniejsze transakcje — albo zacząć od teraz.",
    bf_import: "Importuj historię",
    bf_skip: "Zacznij od teraz",
    importing_fmt: "Import dziennika… {}",

    // Summary
    sum_sold: "Sprzedane",
    sum_bought: "Kupione",
    sum_net: "Bilans",
    sum_trades: "Transakcje",
    sum_best: "Top sprzedaży",
    sum_pending_fmt: "{} w toku",
    sum_count_fmt: "transakcji: {}",
    sum_none: "—",
    sum_rate_note_fmt: "Według dzisiejszego kursu poe.ninja ({}), a nie kursu z chwili transakcji. Liczą się tylko zakończone transakcje z ceną.",
    sum_rate_missing: "Kursy jeszcze się nie wczytały — sumy pojawią się wraz z cenami.",

    // Filters
    f_all: "Wszystkie",
    f_sold: "Sprzedaż",
    f_bought: "Zakupy",
    p_all: "Cały czas",
    p_today: "Dziś",
    p_week: "7 dni",
    p_month: "30 dni",
    search_hint: "Przedmiot lub gracz…",
    shown_fmt: "{} z {}",

    // List
    empty_title: "Na razie brak transakcji",
    empty_text: "Szepty ze strony handlu („Hi, I would like to buy your…”) pojawią się tutaj, gdy tylko dotrą do gry.",
    no_match: "Nic nie pasuje do filtrów",
    st_requested: "Zapytanie",
    st_completed: "Zawarta",
    st_cancelled: "Anulowana",
    st_not_happened: "Nie doszła",
    st_unknown: "Niepotwierdzona",
    st_requested_tip: "Przyszedł szept; transakcji jeszcze nie było.",
    st_completed_tip: "Okno handlu z tym graczem zostało zaakceptowane.",
    st_cancelled_tip: "Okno handlu z tym graczem zostało anulowane.",
    st_unknown_tip: "W ciągu 30 minut nie było widać handlu z tym graczem. Oznacz ręcznie, jeśli transakcja doszła do skutku.",
    dir_sold: "Sprzedaż",
    dir_bought: "Zakup",
    merchant_item: "Sprzedano przez kupca",
    merchant_sub_fmt: "{} · przedmiotu i ceny nie ma w dzienniku",
    no_price: "bez ceny",
    today_rate_tip: "po dzisiejszym kursie",
    today_fmt: "Dziś, {}",
    yesterday_fmt: "Wczoraj, {}",
    edited: "zmieniono",

    // Editor
    d_when: "Kiedy",
    d_league: "Liga",
    d_stash: "Zakładka skrytki",
    d_stash_fmt: "„{}”, pozycja {}",
    d_note: "Wiadomość",
    d_settled: "Okno handlu",
    d_player: "Gracz",
    e_mark_sold: "Oznacz: sprzedane",
    e_mark_bought: "Oznacz: kupione",
    e_not_happened: "Nie doszła",
    e_item: "Przedmiot",
    e_item_hint: "Co to było?",
    e_price: "Cena",
    e_save: "Zapisz",
    e_delete: "Usuń",
    e_delete_confirm: "Na pewno usunąć?",
    e_edit_note: "Zmiany zostają; dziennik nie zmienia już tego wpisu.",

    // Settings card
    s_title: "Dziennik gry (Client.txt)",
    s_enable: "Czytaj dziennik gry",
    s_enable_hint: "Potrzebne do historii transakcji (moduł Sklep). Valtrix otwiera tylko tekstowy dziennik Client.txt, tylko do odczytu: bez pamięci gry, innych plików i logowania. Nic nie jest wysyłane. Domyślnie wyłączone.",
    s_path: "Ścieżka do Client.txt",
    s_path_auto: "Wykryj automatycznie",
    s_detect: "Wykryj",
    s_auto: "Auto",
    s_found_fmt: "Odczyt: {}",
    s_detected_none: "Nie znaleziono Client.txt — podaj ścieżkę ręcznie.",
    s_missing_fmt: "Nie znaleziono pliku: {}",
    s_history: "Historia transakcji",
    s_reimport: "Wczytaj cały dziennik ponownie",
    s_reimport_hint: "Bez duplikatów; twoje zmiany i usunięcia zostaną.",
    s_clear: "Wyczyść historię",
    s_clear_confirm: "Na pewno wyczyścić?",
    reset: "Zacznij od zera",
    reset_confirm: "Na pewno? Cała historia zostanie usunięta",
    reset_tip: "Usuwa całą historię. Odtąd zapisywane są tylko nowe transakcje — stare z dziennika nie wrócą.",
    s_store_fmt: "Zapisano w {}",

    // Dates
    months: "sty lut mar kwi maj cze lip sie wrz paź lis gru",
    date_fmt: "{d} {m}",
    stash_pos_fmt: "{}×{}",
    ..EN
};
