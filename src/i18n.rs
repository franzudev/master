//! UI strings, English and Italian. The language follows the system locale:
//! `LC_ALL`, then `LC_MESSAGES`, then `LANG`; `it*` selects Italian, anything else English.

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    It,
    En,
}

const UNKNOWN: u8 = 2;

static CURRENT: AtomicU8 = AtomicU8::new(UNKNOWN);

pub fn detect() -> Lang {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        let Ok(value) = std::env::var(var) else {
            continue;
        };
        if value.is_empty() {
            continue;
        }
        return if value.to_lowercase().starts_with("it") {
            Lang::It
        } else {
            Lang::En
        };
    }
    Lang::En
}

pub fn set_lang(lang: Lang) {
    CURRENT.store(
        match lang {
            Lang::It => 0,
            Lang::En => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn s() -> &'static Strings {
    match CURRENT.load(Ordering::Relaxed) {
        0 => &IT,
        1 => &EN,
        _ => {
            let lang = detect();
            set_lang(lang);
            match lang {
                Lang::It => &IT,
                Lang::En => &EN,
            }
        }
    }
}

pub struct Strings {
    pub tab_local: &'static str,
    pub tab_search: &'static str,
    pub tab_switch: &'static str,

    pub filter_title: &'static str,
    pub filter_placeholder: &'static str,

    pub skills_title: &'static str,
    pub origin_word: &'static str,
    pub all_word: &'static str,
    pub col_skill: &'static str,
    pub col_origin: &'static str,
    pub col_agents: &'static str,
    pub col_modified: &'static str,
    pub copies_word: &'static str,

    pub detail_title: &'static str,
    pub empty_list: &'static str,
    pub st_error: &'static str,
    pub no_description: &'static str,
    pub agents_title: &'static str,
    pub visible_to: &'static str,
    pub nobody: &'static str,

    pub search_title: &'static str,
    pub search_placeholder: &'static str,
    pub results_title: &'static str,
    pub cli_title: &'static str,
    pub running: &'static str,
    pub npx_running: &'static str,
    pub done: &'static str,
    pub cli_failed: &'static str,
    pub results_word: &'static str,

    pub k_quit: &'static str,
    pub k_reload: &'static str,
    pub k_delete: &'static str,
    pub k_copy: &'static str,
    pub k_origin: &'static str,
    pub k_edit: &'static str,
    pub k_update: &'static str,
    pub k_filter: &'static str,
    pub k_search: &'static str,
    pub k_table: &'static str,
    pub k_results: &'static str,
    pub k_install: &'static str,
    pub k_open_url: &'static str,
    pub k_switch: &'static str,
    pub k_choose: &'static str,
    pub k_enter: &'static str,
    pub k_apply: &'static str,
    pub k_cancel: &'static str,

    pub m_delete_title: &'static str,
    pub m_delete_question: &'static str,
    pub m_copies_warning: &'static str,
    pub m_delete_keys: &'static str,
    pub m_copy_title: &'static str,
    pub m_copy_verb: &'static str,
    pub m_copy_to: &'static str,
    pub m_copy_overwrite: &'static str,
    pub m_origin_title: &'static str,
    pub m_origin_hint: &'static str,
    pub m_origin_keys: &'static str,
    pub m_copy_keys: &'static str,
    pub m_copy_nav_keys: &'static str,
    pub all_origins: &'static str,

    pub st_reloaded: &'static str,
    pub st_copied: &'static str,
    pub st_deleted: &'static str,
    pub st_no_results: &'static str,
    pub st_opened_browser: &'static str,
    pub st_op_done: &'static str,
    pub st_op_failed: &'static str,
    pub log_ready: &'static str,
}

pub static IT: Strings = Strings {
    tab_local: " Locali ",
    tab_search: " Cerca ",
    tab_switch: "   Tab per cambiare",

    filter_title: " Filtro ",
    filter_placeholder: "Filtra le skill installate… (/ per il focus)",

    skills_title: "Skill installate",
    origin_word: "origine",
    all_word: "tutte",
    col_skill: "SKILL",
    col_origin: "ORIGINE",
    col_agents: "AGENTI",
    col_modified: "MODIFICATA",
    copies_word: "copie",

    detail_title: " Dettaglio ",
    empty_list: "Nessuna skill trovata.",
    st_error: "Errore",
    no_description: "— nessuna descrizione —",
    agents_title: "Agenti (preset attivo):",
    visible_to: "Con accesso",
    nobody: "nessuno",

    search_title: " Cerca su skills.sh ",
    search_placeholder: "Cerca skill su skills.sh… (Invio per cercare)",
    results_title: "Risultati",
    cli_title: "CLI",
    running: "in corso",
    npx_running: "npx in corso…",
    done: "✓ completato",
    cli_failed: "✗ uscita anomala",
    results_word: "risultati",

    k_quit: "Esci",
    k_reload: "Ricarica",
    k_delete: "Cancella",
    k_copy: "Copia",
    k_origin: "Origine",
    k_edit: "Modifica",
    k_update: "Aggiorna",
    k_filter: "Filtra",
    k_search: "Cerca",
    k_table: "Tabella",
    k_results: "Risultati",
    k_install: "Installa",
    k_open_url: "Apri URL",
    k_switch: "Cambia",
    k_choose: "Scegli",
    k_enter: "Invio",
    k_apply: "Applica",
    k_cancel: "Annulla",

    m_delete_title: " Elimina skill ",
    m_delete_question: "Eliminare",
    m_copies_warning: "Attenzione: esistono altre copie:",
    m_delete_keys: "y = elimina   esc = annulla",
    m_copy_title: " Copia skill ",
    m_copy_verb: "Copia",
    m_copy_to: "in",
    m_copy_overwrite: "  (sovrascrive)",
    m_origin_title: " Filtra per origine ",
    m_origin_hint: "Invio applica il filtro alle skill installate",
    m_origin_keys: "↑↓ scegli   Invio applica   esc annulla",
    m_copy_keys: "   invio = copia   esc = annulla",
    m_copy_nav_keys: "↑↓ scegli   invio conferma   esc annulla",
    all_origins: "tutte le origini",

    st_reloaded: "Skill ricaricate",
    st_copied: "Copiata",
    st_deleted: "Eliminata",
    st_no_results: "Nessun risultato",
    st_opened_browser: "Aperto nel browser",
    st_op_done: "Operazione completata",
    st_op_failed: "Operazione fallita",
    log_ready: "Pronto. Premi Invio su una ricerca per usare skills.sh.",
};

pub static EN: Strings = Strings {
    tab_local: " Local ",
    tab_search: " Search ",
    tab_switch: "   Tab to switch",

    filter_title: " Filter ",
    filter_placeholder: "Filter installed skills… (/ to focus)",

    skills_title: "Installed skills",
    origin_word: "origin",
    all_word: "all",
    col_skill: "SKILL",
    col_origin: "ORIGIN",
    col_agents: "AGENTS",
    col_modified: "MODIFIED",
    copies_word: "copies",

    detail_title: " Details ",
    empty_list: "No skills found.",
    st_error: "Error",
    no_description: "— no description —",
    agents_title: "Agents (active preset):",
    visible_to: "Visible to",
    nobody: "none",

    search_title: " Search skills.sh ",
    search_placeholder: "Search skills on skills.sh… (Enter to search)",
    results_title: "Results",
    cli_title: "CLI",
    running: "running",
    npx_running: "npx running…",
    done: "✓ done",
    cli_failed: "✗ abnormal exit",
    results_word: "results",

    k_quit: "Quit",
    k_reload: "Reload",
    k_delete: "Delete",
    k_copy: "Copy",
    k_origin: "Origin",
    k_edit: "Edit",
    k_update: "Update",
    k_filter: "Filter",
    k_search: "Search",
    k_table: "Table",
    k_results: "Results",
    k_install: "Install",
    k_open_url: "Open URL",
    k_switch: "Switch",
    k_choose: "Choose",
    k_enter: "Enter",
    k_apply: "Apply",
    k_cancel: "Cancel",

    m_delete_title: " Delete skill ",
    m_delete_question: "Delete",
    m_copies_warning: "Warning: other copies exist:",
    m_delete_keys: "y = delete   esc = cancel",
    m_copy_title: " Copy skill ",
    m_copy_verb: "Copy",
    m_copy_to: "to",
    m_copy_overwrite: "  (overwrites)",
    m_origin_title: " Filter by origin ",
    m_origin_hint: "Enter applies the filter to installed skills",
    m_origin_keys: "↑↓ choose   Enter apply   esc cancel",
    m_copy_keys: "   Enter = copy   esc = cancel",
    m_copy_nav_keys: "↑↓ choose   Enter confirm   esc cancel",
    all_origins: "all origins",

    st_reloaded: "Skills reloaded",
    st_copied: "Copied",
    st_deleted: "Deleted",
    st_no_results: "No results",
    st_opened_browser: "Opened in the browser",
    st_op_done: "Operation completed",
    st_op_failed: "Operation failed",
    log_ready: "Ready. Press Enter on a search to use skills.sh.",
};
