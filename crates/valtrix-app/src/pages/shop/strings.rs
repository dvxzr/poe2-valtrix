//! Shop page strings (ru / en here, other languages in `strings/`), kept next to the
//! page. Format strings use `{}` placeholders filled with `fmt1` / `fmt2`. Item and
//! currency names stay as the game / trade site wrote them.

use valtrix_core::config::Language;

macro_rules! strings {
    ($($name:ident: $ru:expr, $en:expr;)*) => {
        pub struct St {
            $(pub $name: &'static str,)*
        }
        pub static RU: St = St { $($name: $ru,)* };
        pub static EN: St = St { $($name: $en,)* };
    };
}

// Other languages: `strings/<code>.rs`, `St { …, ..EN }` (a missing field falls back to English).
mod de;
mod es;
mod fr;
mod pl;
mod pt_br;
mod uk;

pub fn st(lang: Language) -> &'static St {
    match lang {
        Language::Ru => &RU,
        Language::En => &EN,
        Language::Uk => &uk::ST,
        Language::De => &de::ST,
        Language::Fr => &fr::ST,
        Language::Es => &es::ST,
        Language::PtBr => &pt_br::ST,
        Language::Pl => &pl::ST,
    }
}

strings! {
    page_subtitle: "Что вы продали и купили — по журналу игры Client.txt",
        "What you sold and bought — from the game's Client.txt log";
    tab_history: "История сделок", "Trade history";
    live: "В эфире", "Live";
    live_tip_fmt: "Читается {} — только чтение, новые строки примерно раз в секунду.",
        "Reading {} — read-only, new lines about once a second.";
    off: "Выключено", "Off";
    not_found: "Журнал не найден", "Log not found";
    demo_chip: "Демо-данные", "Demo data";

    // Off
    off_title: "Следите за своими сделками", "Keep track of your trades";
    off_text: "Valtrix может читать текстовый журнал игры Client.txt и собирать из него историю: что вы продали и купили, у кого, за сколько и когда.",
        "Valtrix can read the game's text log, Client.txt, and build a history from it: what you sold and bought, with whom, for how much and when.";
    off_point_1: "Только Client.txt и только чтение — никакой памяти игры и других файлов.",
        "Only Client.txt, read-only — no game memory, no other files.";
    off_point_2: "Без входа в аккаунт; журнал никуда не отправляется.",
        "No login; the log is never sent anywhere.";
    off_point_3: "Записи хранятся у вас на компьютере, их можно править и удалять.",
        "Entries stay on your PC; you can correct or delete them.";
    off_enable: "Включить историю сделок", "Enable trade history";
    off_settings: "Настройки", "Settings";

    // Not found / backfill / import
    nf_title: "Client.txt не найден", "Client.txt not found";
    nf_text: "Обычно он лежит в папке игры: …\\Path of Exile 2\\logs\\Client.txt. Укажите путь в настройках.",
        "It usually sits in the game folder: …\\Path of Exile 2\\logs\\Client.txt. Set the path in Settings.";
    nf_open_settings: "Указать путь", "Set the path";
    bf_title: "Импортировать прошлые сделки?", "Import your past trades?";
    bf_text_fmt: "В журнале уже {} истории. Valtrix может прочитать его целиком (по частям, в фоне) и найти прошлые сделки — или начать с этого момента.",
        "The log already holds {} of history. Valtrix can read all of it (in chunks, in the background) and pick up past trades — or start from now.";
    bf_import: "Импортировать историю", "Import history";
    bf_skip: "Начать с этого момента", "Start from now";
    importing_fmt: "Импорт журнала… {}", "Importing the log… {}";

    // Summary
    sum_sold: "Продано", "Sold";
    sum_bought: "Куплено", "Bought";
    sum_net: "Итого", "Net";
    sum_trades: "Сделки", "Trades";
    sum_best: "Лучшая продажа", "Best sale";
    sum_pending_fmt: "ещё {} в ожидании", "{} pending";
    sum_count_fmt: "сделок: {}", "{} trades";
    sum_none: "—", "—";
    sum_rate_note_fmt: "В пересчёте по сегодняшнему курсу poe.ninja ({}), а не по курсу на момент сделки. Учитываются только завершённые сделки с ценой.",
        "Converted at today's poe.ninja rate ({}), not the rate at trade time. Only completed trades with a price count.";
    sum_rate_missing: "Курсы ещё не загружены — суммы появятся, когда откроются цены.",
        "Rates are not loaded yet — totals appear once prices are available.";

    // Filters
    f_all: "Все", "All";
    f_sold: "Продажи", "Sold";
    f_bought: "Покупки", "Bought";
    p_all: "За всё время", "All time";
    p_today: "Сегодня", "Today";
    p_week: "7 дней", "7 days";
    p_month: "30 дней", "30 days";
    search_hint: "Предмет или игрок…", "Item or player…";
    shown_fmt: "{} из {}", "{} of {}";

    // List
    empty_title: "Пока ни одной сделки", "No trades yet";
    empty_text: "Сообщения с сайта торговли («Hi, I would like to buy your…») появятся здесь сразу, как только придут в игре.",
        "Trade-site whispers (\"Hi, I would like to buy your…\") show up here as soon as they arrive in game.";
    no_match: "Ничего не подходит под фильтры", "Nothing matches the filters";
    st_requested: "Запрошено", "Requested";
    st_completed: "Состоялась", "Completed";
    st_cancelled: "Отменена", "Cancelled";
    st_not_happened: "Не состоялась", "Didn't happen";
    st_unknown: "Не подтверждена", "Unconfirmed";
    st_requested_tip: "Есть сообщение о покупке, сделки пока не было.", "A whisper arrived; no trade yet.";
    st_completed_tip: "Окно обмена с этим игроком было принято.", "A trade window with this player was accepted.";
    st_cancelled_tip: "Окно обмена с этим игроком было отменено.", "A trade window with this player was cancelled.";
    st_unknown_tip: "За 30 минут после сообщения обмена с этим игроком не было видно. Отметьте вручную, если сделка была.",
        "No trade with this player was seen within 30 minutes. Mark it yourself if it happened.";
    dir_sold: "Продажа", "Sale";
    dir_bought: "Покупка", "Purchase";
    merchant_item: "Продано через торговца", "Sold through the merchant";
    merchant_sub_fmt: "{} · предмет и цена не пишутся в журнал", "{} · item and price are not in the log";
    no_price: "без цены", "no price";
    today_rate_tip: "по курсу сегодня", "at today's rate";
    today_fmt: "Сегодня, {}", "Today, {}";
    yesterday_fmt: "Вчера, {}", "Yesterday, {}";
    edited: "изменено", "edited";

    // Editor
    d_when: "Когда", "When";
    d_league: "Лига", "League";
    d_stash: "Вкладка", "Stash tab";
    d_stash_fmt: "«{}», позиция {}", "\"{}\", position {}";
    d_note: "Сообщение", "Message";
    d_settled: "Обмен", "Trade window";
    d_player: "Игрок", "Player";
    e_mark_sold: "Отметить: продано", "Mark as sold";
    e_mark_bought: "Отметить: куплено", "Mark as bought";
    e_not_happened: "Не состоялась", "Didn't happen";
    e_item: "Предмет", "Item";
    e_item_hint: "Что это было?", "What was it?";
    e_price: "Цена", "Price";
    e_currency_hint: "divine, exalted…", "divine, exalted…";
    e_save: "Сохранить", "Save";
    e_delete: "Удалить", "Delete";
    e_delete_confirm: "Точно удалить?", "Delete for good?";
    e_edit_note: "Правки сохраняются; журнал больше не меняет эту запись.",
        "Edits are kept; the log no longer changes this entry.";

    // Settings card
    s_title: "Журнал игры (Client.txt)", "Game log (Client.txt)";
    s_enable: "Читать журнал игры", "Read the game log";
    s_enable_hint: "Нужно для истории сделок (модуль «Магазин»). Valtrix открывает только текстовый журнал Client.txt и только на чтение: без памяти игры, других файлов и входа в аккаунт. Ничего не отправляется. По умолчанию выключено.",
        "Used by the trade history (Shop module). Valtrix opens only the text log Client.txt, read-only: no game memory, no other files, no login. Nothing is sent anywhere. Off by default.";
    s_path: "Путь к Client.txt", "Client.txt path";
    s_path_auto: "Автоопределение", "Auto-detect";
    s_detect: "Найти", "Detect";
    s_auto: "Авто", "Auto";
    s_found_fmt: "Читается: {}", "Reading: {}";
    s_detected_none: "Client.txt не найден — укажите путь вручную.", "Client.txt not found — enter the path manually.";
    s_missing_fmt: "Файл не найден: {}", "File not found: {}";
    s_history: "История сделок", "Trade history";
    s_reimport: "Перечитать весь журнал", "Re-read the whole log";
    s_reimport_hint: "Дубликаты не появятся; ваши правки и удаления сохранятся.",
        "No duplicates; your edits and deletions are kept.";
    s_clear: "Очистить историю", "Clear history";
    s_clear_confirm: "Точно очистить?", "Clear for good?";
    reset: "Начать с нуля", "Start from scratch";
    reset_confirm: "Точно? Вся история удалится", "Sure? All history is deleted";
    reset_tip: "Удаляет всю историю. Дальше записываются только новые сделки — старые из журнала не вернутся.",
        "Deletes all history. Only new trades are recorded from now on — old ones from the log will not come back.";
    s_store_fmt: "Хранится в {}", "Stored in {}";

    // Dates: `months` is space-separated, January first; `date_fmt` places `{d}` (day)
    // and `{m}` (month). `stash_pos_fmt` is a stash position: left, top.
    months: "янв фев мар апр мая июн июл авг сен окт ноя дек", "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec";
    date_fmt: "{d} {m}", "{m} {d}";
    stash_pos_fmt: "{}, {}", "{}×{}";
}

impl St {
    /// `Dec 17` / `17 дек`.
    pub fn date(&self, day: u32, month: u32) -> String {
        let m = self
            .months
            .split(' ')
            .nth(month.saturating_sub(1) as usize)
            .unwrap_or("");
        self.date_fmt.replace("{d}", &day.to_string()).replace("{m}", m)
    }
}

#[cfg(test)]
mod lang_tests {
    use super::*;

    #[test]
    fn every_language_has_its_own_table() {
        let tables: Vec<*const St> = Language::ALL.iter().map(|l| st(*l) as *const St).collect();
        for (i, l) in Language::ALL.into_iter().enumerate() {
            assert!(!tables[..i].contains(&tables[i]), "{l:?} shares a table");
            let s = st(l);
            if l != Language::En {
                assert_ne!(s.page_subtitle, EN.page_subtitle, "{l:?}");
                assert_ne!(s.s_title, EN.s_title, "{l:?}");
            }
            assert_eq!(s.months.split(' ').count(), 12, "{l:?}");
            assert!(s.date_fmt.contains("{d}") && s.date_fmt.contains("{m}"), "{l:?}");
            assert!(s.date(17, 12).contains("17"), "{l:?}");
        }
        assert_eq!(EN.date(17, 12), "Dec 17");
        assert_eq!(RU.date(17, 12), "17 дек");
    }

    /// Placeholders must survive translation: `fmt1` / `fmt2` fill `{}` by position.
    #[test]
    fn placeholders_match_english() {
        macro_rules! check {
            ($($f:ident),*) => {
                for l in Language::ALL {
                    let s = st(l);
                    $(assert_eq!(EN.$f.matches("{}").count(), s.$f.matches("{}").count(), "{l:?}: {}", s.$f);)*
                }
            };
        }
        check!(
            live_tip_fmt,
            bf_text_fmt,
            importing_fmt,
            sum_pending_fmt,
            sum_count_fmt,
            sum_rate_note_fmt,
            shown_fmt,
            merchant_sub_fmt,
            today_fmt,
            yesterday_fmt,
            d_stash_fmt,
            s_found_fmt,
            s_missing_fmt,
            s_store_fmt,
            stash_pos_fmt
        );
    }
}
