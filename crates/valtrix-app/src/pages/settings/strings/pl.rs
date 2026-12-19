//! Polish settings strings. A field left out falls back to English (`..EN`).
// `..EN` stays even when every field is translated: fields added later fall back to English.
#![allow(clippy::needless_update)]

use super::{EN, Ss};

pub static SS: Ss = Ss {
    tab_general: "Ogólne",
    tab_hotkeys: "Skróty",
    tab_data: "Dane i sieć",
    hk_game: "W grze",
    hk_app: "W oknie Valtrix",
    hk_expedition: "Ceny nagród Ekspedycji",
    hk_craft: "Asystent craftingu",
    hk_undo: "Crafting: cofnij",
    hk_redo: "Crafting: ponów",
    hk_hint: "Esc anuluje nagrywanie. Wyłączony skrót pozostaje dla gry.",
    hk_conflict_fmt: "{} jest już używany: {}",
    look_title: "Wygląd nakładki",
    style_minimal: "Minimalny",
    style_game: "Z gry",
    tip_detailed: "Wszystko o przedmiocie, wycena, filtry, oferty i wyjaśnienie ceny.",
    tip_compact: "Jeden wiersz ceny i oferty; modyfikatory zwinięte.",
    tip_minimal: "Jak Exiled Exchange 2: modyfikatory od razu do edycji, niżej cena i oferty.",
    tip_game: "Przedmiot jak w grze: kliknij modyfikator, by go szukać. Same oferty, bez wyceny.",
    estimate_off: "Nie jest pokazywana w wyglądzie „Z gry”.",
    preview_show: "Pokaż przykład",
    preview_hide: "Ukryj przykład",
    preview_hint: "Przedmiot demo, bez zapytań do strony handlu. Od razu pokazuje zmiany.",
    pos_title: "Pozycja i rozmiar",
    pos_save: "Zapamiętaj obecne miejsce",
    pos_save_hint: "Pokaż przykład, przeciągnij go za tytuł w wybrane miejsce i naciśnij przycisk.",
    pos_saved: "Miejsce zapamiętane",
    advanced: "Zaawansowane",
    reset: "Przywróć domyślne ustawienia wyceny",
    reset_hint: "Skrót i liga pozostaną bez zmian.",
    more_filters: "Więcej filtrów",
    open_settings: "Ustawienia wyceny",
    cur_as_listed: "Jak w ofercie",
    click_filter: "Kliknięcie: szukaj według tego wiersza lub nie",
    autostart_hint: "Dodaje Valtrix do autostartu twojego użytkownika Windows. Program przeniesiony? Uruchom go raz z nowego folderu.",
    autostart_failed: "Windows nie przyjął zmiany autostartu",
    ..EN
};
