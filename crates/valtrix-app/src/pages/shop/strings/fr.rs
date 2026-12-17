//! French (Français) Shop strings. A field left out falls back to English (`..EN`).
// `..EN` stays even when every field is translated: fields added later fall back to English.
#![allow(clippy::needless_update)]

use super::{EN, St};

pub static ST: St = St {
    page_subtitle: "Ce que vous avez vendu et acheté, d’après le journal du jeu Client.txt",
    tab_history: "Historique des échanges",
    live: "En direct",
    live_tip_fmt: "Lecture de {}, en lecture seule\u{a0}; nouvelles lignes environ une fois par seconde.",
    off: "Désactivé",
    not_found: "Journal introuvable",
    demo_chip: "Données de démo",

    // Off
    off_title: "Suivez vos échanges",
    off_text: "Valtrix peut lire le journal texte du jeu, Client.txt, et en tirer un historique\u{a0}: ce que vous avez vendu et acheté, avec qui, pour combien et quand.",
    off_point_1: "Uniquement Client.txt, en lecture seule\u{a0}: ni mémoire du jeu, ni autres fichiers.",
    off_point_2: "Aucune connexion\u{a0}; le journal n’est jamais envoyé.",
    off_point_3: "Les entrées restent sur votre PC\u{a0}; vous pouvez les corriger ou les supprimer.",
    off_enable: "Activer l’historique",
    off_settings: "Paramètres",

    // Not found / backfill / import
    nf_title: "Client.txt introuvable",
    nf_text: "Il se trouve généralement dans le dossier du jeu\u{a0}: …\\Path of Exile 2\\logs\\Client.txt. Indiquez le chemin dans les paramètres.",
    nf_open_settings: "Indiquer le chemin",
    bf_title: "Importer vos anciens échanges\u{a0}?",
    bf_text_fmt: "Le journal contient déjà {} d’historique. Valtrix peut tout lire (par morceaux, en arrière-plan) et retrouver vos anciens échanges, ou commencer maintenant.",
    bf_import: "Importer l’historique",
    bf_skip: "Commencer maintenant",
    importing_fmt: "Import du journal… {}",

    // Summary
    sum_sold: "Vendu",
    sum_bought: "Acheté",
    sum_net: "Bilan",
    sum_trades: "Échanges",
    sum_best: "Meilleure vente",
    sum_pending_fmt: "{} en attente",
    sum_count_fmt: "{} échanges",
    sum_none: "—",
    sum_rate_note_fmt: "Converti au taux poe.ninja du jour ({}), pas au taux du moment de l’échange. Seuls les échanges conclus avec un prix comptent.",
    sum_rate_missing: "Les taux ne sont pas encore chargés\u{a0}; les totaux apparaîtront avec les prix.",

    // Filters
    f_all: "Tout",
    f_sold: "Ventes",
    f_bought: "Achats",
    p_all: "Toujours",
    p_today: "Aujourd’hui",
    p_week: "7 jours",
    p_month: "30 jours",
    search_hint: "Objet ou joueur…",
    shown_fmt: "{} sur {}",

    // List
    empty_title: "Aucun échange pour l’instant",
    empty_text: "Les chuchotements du site d’échange («\u{a0}Hi, I would like to buy your…\u{a0}») s’affichent ici dès leur arrivée en jeu.",
    no_match: "Rien ne correspond aux filtres",
    st_requested: "Demandé",
    st_completed: "Conclu",
    st_cancelled: "Annulé",
    st_not_happened: "Pas eu lieu",
    st_unknown: "Non confirmé",
    st_requested_tip: "Un chuchotement est arrivé\u{a0}; pas encore d’échange.",
    st_completed_tip: "Une fenêtre d’échange avec ce joueur a été acceptée.",
    st_cancelled_tip: "Une fenêtre d’échange avec ce joueur a été annulée.",
    st_unknown_tip: "Aucun échange avec ce joueur n’a été vu dans les 30 minutes. Marquez-le vous-même s’il a eu lieu.",
    dir_sold: "Vente",
    dir_bought: "Achat",
    merchant_item: "Vendu via le marchand",
    merchant_sub_fmt: "{} · objet et prix absents du journal",
    no_price: "sans prix",
    today_rate_tip: "au taux du jour",
    today_fmt: "Aujourd’hui, {}",
    yesterday_fmt: "Hier, {}",
    edited: "modifié",

    // Editor
    d_when: "Quand",
    d_league: "Ligue",
    d_stash: "Onglet de coffre",
    d_stash_fmt: "«\u{a0}{}\u{a0}», position {}",
    d_note: "Message",
    d_settled: "Fenêtre d’échange",
    d_player: "Joueur",
    e_mark_sold: "Marquer comme vendu",
    e_mark_bought: "Marquer comme acheté",
    e_not_happened: "Pas eu lieu",
    e_item: "Objet",
    e_item_hint: "Qu’est-ce que c’était\u{a0}?",
    e_price: "Prix",
    e_save: "Enregistrer",
    e_delete: "Supprimer",
    e_delete_confirm: "Supprimer définitivement\u{a0}?",
    e_edit_note: "Les modifications sont conservées\u{a0}; le journal ne change plus cette entrée.",

    // Settings card
    s_title: "Journal du jeu (Client.txt)",
    s_enable: "Lire le journal du jeu",
    s_enable_hint: "Utilisé par l’historique des échanges (module Boutique). Valtrix n’ouvre que le journal texte Client.txt, en lecture seule\u{a0}: ni mémoire du jeu, ni autres fichiers, ni connexion. Rien n’est envoyé. Désactivé par défaut.",
    s_path: "Chemin de Client.txt",
    s_path_auto: "Détection auto",
    s_detect: "Détecter",
    s_auto: "Auto",
    s_found_fmt: "Lecture\u{a0}: {}",
    s_detected_none: "Client.txt introuvable\u{a0}; saisissez le chemin à la main.",
    s_missing_fmt: "Fichier introuvable\u{a0}: {}",
    s_history: "Historique des échanges",
    s_reimport: "Relire tout le journal",
    s_reimport_hint: "Pas de doublons\u{a0}; vos modifications et suppressions sont conservées.",
    s_clear: "Effacer l’historique",
    s_clear_confirm: "Effacer définitivement\u{a0}?",
    reset: "Repartir de zéro",
    reset_confirm: "Sûr\u{a0}? Tout l’historique sera supprimé",
    reset_tip: "Supprime tout l’historique. Seuls les nouveaux échanges sont enregistrés ensuite\u{a0}; les anciens du journal ne reviendront pas.",
    s_store_fmt: "Stocké dans {}",

    // Dates
    months: "janv. févr. mars avr. mai juin juil. août sept. oct. nov. déc.",
    date_fmt: "{d} {m}",
    stash_pos_fmt: "{}×{}",
    ..EN
};
