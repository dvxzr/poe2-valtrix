//! Ukrainian (Українська) Shop strings. A field left out falls back to English (`..EN`).
// `..EN` stays even when every field is translated: fields added later fall back to English.
#![allow(clippy::needless_update)]

use super::{EN, St};

pub static ST: St = St {
    page_subtitle: "Що ви продали й купили — за журналом гри Client.txt",
    tab_history: "Історія угод",
    live: "Наживо",
    live_tip_fmt: "Читається {} — лише читання, нові рядки приблизно раз на секунду.",
    off: "Вимкнено",
    not_found: "Журнал не знайдено",
    demo_chip: "Демодані",

    // Off
    off_title: "Стежте за своїми угодами",
    off_text: "Valtrix може читати текстовий журнал гри Client.txt і збирати з нього історію: що ви продали й купили, у кого, за скільки й коли.",
    off_point_1: "Лише Client.txt і лише читання — жодної пам’яті гри та інших файлів.",
    off_point_2: "Без входу в акаунт; журнал нікуди не надсилається.",
    off_point_3: "Записи зберігаються на вашому ПК, їх можна виправляти й видаляти.",
    off_enable: "Увімкнути історію угод",
    off_settings: "Налаштування",

    // Not found / backfill / import
    nf_title: "Client.txt не знайдено",
    nf_text: "Зазвичай він лежить у теці гри: …\\Path of Exile 2\\logs\\Client.txt. Вкажіть шлях у налаштуваннях.",
    nf_open_settings: "Вказати шлях",
    bf_title: "Імпортувати минулі угоди?",
    bf_text_fmt: "У журналі вже {} історії. Valtrix може прочитати його повністю (частинами, у фоні) і знайти минулі угоди — або почати з цього моменту.",
    bf_import: "Імпортувати історію",
    bf_skip: "Почати з цього моменту",
    importing_fmt: "Імпорт журналу… {}",

    // Summary
    sum_sold: "Продано",
    sum_bought: "Куплено",
    sum_net: "Підсумок",
    sum_trades: "Угоди",
    sum_best: "Топ-продаж",
    sum_pending_fmt: "ще {} в очікуванні",
    sum_count_fmt: "угод: {}",
    sum_none: "—",
    sum_rate_note_fmt: "За сьогоднішнім курсом poe.ninja ({}), а не за курсом на момент угоди. Враховуються лише завершені угоди з ціною.",
    sum_rate_missing: "Курси ще не завантажено — суми з’являться, коли відкриються ціни.",

    // Filters
    f_all: "Усі",
    f_sold: "Продажі",
    f_bought: "Покупки",
    p_all: "За весь час",
    p_today: "Сьогодні",
    p_week: "7 днів",
    p_month: "30 днів",
    search_hint: "Предмет або гравець…",
    shown_fmt: "{} з {}",

    // List
    empty_title: "Поки що жодної угоди",
    empty_text: "Повідомлення із сайту торгівлі («Hi, I would like to buy your…») з’являться тут, щойно надійдуть у грі.",
    no_match: "Нічого не підходить під фільтри",
    st_requested: "Запит",
    st_completed: "Відбулася",
    st_cancelled: "Скасована",
    st_not_happened: "Не відбулася",
    st_unknown: "Не підтверджена",
    st_requested_tip: "Є повідомлення про покупку, угоди поки не було.",
    st_completed_tip: "Вікно обміну з цим гравцем було прийнято.",
    st_cancelled_tip: "Вікно обміну з цим гравцем було скасовано.",
    st_unknown_tip: "Протягом 30 хвилин після повідомлення обміну з цим гравцем не було видно. Позначте вручну, якщо угода була.",
    dir_sold: "Продаж",
    dir_bought: "Покупка",
    merchant_item: "Продано через торговця",
    merchant_sub_fmt: "{} · предмет і ціна не пишуться в журнал",
    no_price: "без ціни",
    today_rate_tip: "за курсом сьогодні",
    today_fmt: "Сьогодні, {}",
    yesterday_fmt: "Учора, {}",
    edited: "змінено",

    // Editor
    d_when: "Коли",
    d_league: "Ліга",
    d_stash: "Вкладка",
    d_stash_fmt: "«{}», позиція {}",
    d_note: "Повідомлення",
    d_settled: "Обмін",
    d_player: "Гравець",
    e_mark_sold: "Позначити: продано",
    e_mark_bought: "Позначити: куплено",
    e_not_happened: "Не відбулася",
    e_item: "Предмет",
    e_item_hint: "Що це було?",
    e_price: "Ціна",
    e_save: "Зберегти",
    e_delete: "Видалити",
    e_delete_confirm: "Точно видалити?",
    e_edit_note: "Правки зберігаються; журнал більше не змінює цей запис.",

    // Settings card
    s_title: "Журнал гри (Client.txt)",
    s_enable: "Читати журнал гри",
    s_enable_hint: "Потрібно для історії угод (модуль «Магазин»). Valtrix відкриває лише текстовий журнал Client.txt і лише для читання: без пам’яті гри, інших файлів і входу в акаунт. Нічого не надсилається. Типово вимкнено.",
    s_path: "Шлях до Client.txt",
    s_path_auto: "Автовизначення",
    s_detect: "Знайти",
    s_auto: "Авто",
    s_found_fmt: "Читається: {}",
    s_detected_none: "Client.txt не знайдено — вкажіть шлях вручну.",
    s_missing_fmt: "Файл не знайдено: {}",
    s_history: "Історія угод",
    s_reimport: "Перечитати весь журнал",
    s_reimport_hint: "Дублікатів не буде; ваші правки й видалення збережуться.",
    s_clear: "Очистити історію",
    s_clear_confirm: "Точно очистити?",
    reset: "Почати з нуля",
    reset_confirm: "Точно? Уся історія видалиться",
    reset_tip: "Видаляє всю історію. Далі записуються лише нові угоди — старі з журналу не повернуться.",
    s_store_fmt: "Зберігається в {}",

    // Dates
    months: "січ лют бер квіт трав черв лип серп вер жовт лист груд",
    date_fmt: "{d} {m}",
    stash_pos_fmt: "{}, {}",
    ..EN
};
