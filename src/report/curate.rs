use crate::rules::{Finding, Severity};

pub struct Curated {
    pub main: Vec<Finding>,
    pub notes: Vec<Finding>,
}

fn is_overview(f: &Finding) -> bool {
    f.area == crate::i18n::t("Panoramica", "Overview")
}

fn is_note(f: &Finding) -> bool {
    f.severity == Severity::Info && !is_overview(f)
}

fn is_plugin_area(f: &Finding) -> bool {
    f.area == "Plugin/Mod"
}

fn is_spike(f: &Finding) -> bool {
    f.area == crate::i18n::t("Picchi di lag", "Lag spikes")
}

fn is_generic_advice(s: &str) -> bool {
    s.contains("Guarda la tabella «Eventi»")
        || s.contains("Look at the “Events” table")
        || s.contains("all'ultima versione e controlla la sua configurazione")
        || s.contains("Se il costo non è giustificato dalla funzione che offre")
        || s.contains("to the latest version and review its configuration")
        || s.contains("If the cost isn't justified by what it does")
}

fn is_redundant_with_category(s: &str) -> bool {
    s.contains("il plugin esegue «") || s.contains("the plugin performs “")
}

fn is_redundant_evidence(s: &str) -> bool {
    s.starts_with("Tempo del main thread con")
        || s.starts_with("Main thread time with")
        || s.starts_with('⚠')
}

fn shares_culprit(secondary: &Finding, primary: &Finding) -> bool {
    secondary.culprits.iter().any(|name| {
        primary
            .culprits
            .iter()
            .any(|c| c.starts_with(name.as_str()))
    })
}

fn merge_into(primary: &mut Finding, secondary: &Finding) {
    for e in &secondary.evidence {
        if is_redundant_evidence(e) || primary.evidence.contains(e) {
            continue;
        }
        primary.evidence.push(e.clone());
    }
    let mut specific: Vec<String> = Vec::new();
    let mut other: Vec<String> = Vec::new();
    for s in &secondary.solutions {
        if is_generic_advice(s) || is_redundant_with_category(s) || primary.solutions.contains(s) {
            continue;
        }
        if secondary.culprits.iter().any(|c| s.contains(c.as_str())) {
            specific.push(s.clone());
        } else {
            other.push(s.clone());
        }
    }
    specific.append(&mut primary.solutions);
    specific.extend(other);
    primary.solutions = specific;
}

fn strip_generic(f: &mut Finding) {
    let kept: Vec<String> = f
        .solutions
        .iter()
        .filter(|s| !is_generic_advice(s))
        .cloned()
        .collect();
    if !kept.is_empty() {
        f.solutions = kept;
    }
}

fn consumption_order(a: &Finding, b: &Finding) -> std::cmp::Ordering {
    urgent(b)
        .cmp(&urgent(a))
        .then(a.severity.cmp(&b.severity))
        .then(is_spike(b).cmp(&is_spike(a)))
        .then(b.impact_pct.total_cmp(&a.impact_pct))
}

pub fn curate(findings: &[Finding]) -> Curated {
    let mut overview: Vec<Finding> = Vec::new();
    let mut notes: Vec<Finding> = Vec::new();
    let mut primaries: Vec<Finding> = Vec::new();
    let mut secondaries: Vec<Finding> = Vec::new();
    for f in findings {
        if is_overview(f) {
            overview.push(f.clone());
        } else if is_note(f) {
            notes.push(f.clone());
        } else if is_plugin_area(f) {
            secondaries.push(f.clone());
        } else {
            primaries.push(f.clone());
        }
    }
    let mut standalone: Vec<Finding> = Vec::new();
    for s in secondaries {
        let mut best: Option<(usize, f64)> = None;
        for (i, p) in primaries.iter().enumerate() {
            if p.area != "Main thread" || !shares_culprit(&s, p) {
                continue;
            }
            let gap = (p.impact_pct - s.impact_pct).abs();
            if gap > 0.5 {
                continue;
            }
            if best.map(|(_, g)| gap < g).unwrap_or(true) {
                best = Some((i, gap));
            }
        }
        match best {
            Some((i, _)) => merge_into(&mut primaries[i], &s),
            None => {
                let mut s = s;
                strip_generic(&mut s);
                standalone.push(s);
            }
        }
    }
    primaries.extend(standalone);
    for p in primaries.iter_mut() {
        strip_generic(p);
    }
    primaries.sort_by(consumption_order);
    let mut main = overview;
    main.extend(primaries);
    Curated { main, notes }
}

pub struct View {
    pub shown: Vec<Finding>,
    pub rest: Vec<Finding>,
    pub notes: Vec<Finding>,
}

fn urgent(f: &Finding) -> bool {
    f.severity == Severity::Critico || f.is_spike_area()
}

pub fn consumer_order(a: &Finding, b: &Finding) -> std::cmp::Ordering {
    urgent(b)
        .cmp(&urgent(a))
        .then(b.impact_pct.total_cmp(&a.impact_pct))
        .then(a.severity.cmp(&b.severity))
}

/// La panoramica senza consigli ripete TPS e MSPT già nella riga di salute in cima: non va elencata.
pub fn is_redundant_overview(f: &Finding) -> bool {
    is_overview(f) && f.solutions.is_empty()
}

pub fn view(findings: &[Finding], all: bool) -> View {
    let curated = curate(findings);
    let mut shown: Vec<Finding> = Vec::new();
    let mut rest: Vec<Finding> = Vec::new();
    for f in curated.main {
        if is_redundant_overview(&f) {
            continue;
        }
        if is_overview(&f) || all || f.is_consumer() {
            shown.push(f);
        } else {
            rest.push(f);
        }
    }
    View {
        shown,
        rest,
        notes: curated.notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(
        severity: Severity,
        area: &str,
        title: &str,
        impact: f64,
        culprits: &[&str],
    ) -> Finding {
        Finding {
            severity,
            area: area.into(),
            title: title.into(),
            impact_pct: impact,
            evidence: Vec::new(),
            explanation: String::new(),
            solutions: vec!["Fix it".into()],
            culprits: culprits.iter().map(|c| c.to_string()).collect(),
        }
    }

    fn titles(v: &[Finding]) -> Vec<&str> {
        v.iter().map(|f| f.title.as_str()).collect()
    }

    fn spike() -> Finding {
        finding(
            Severity::Medio,
            crate::i18n::t("Picchi di lag", "Lag spikes"),
            "spikes",
            0.0,
            &[],
        )
    }

    #[test]
    fn severity_comes_before_consumption() {
        let c = curate(&[
            finding(Severity::Medio, "Main thread", "big medium", 9.5, &[]),
            finding(Severity::Critico, "Main thread", "small critical", 2.5, &[]),
            finding(Severity::Basso, "Main thread", "huge low", 40.0, &[]),
        ]);
        assert_eq!(
            titles(&c.main),
            ["small critical", "big medium", "huge low"]
        );
    }

    #[test]
    fn same_severity_is_ordered_by_consumption_descending() {
        let c = curate(&[
            finding(Severity::Medio, "Main thread", "m3", 3.0, &[]),
            finding(Severity::Medio, "Main thread", "m9", 9.5, &[]),
            finding(Severity::Medio, "Main thread", "m6", 6.0, &[]),
        ]);
        assert_eq!(titles(&c.main), ["m9", "m6", "m3"]);
    }

    #[test]
    fn findings_without_measured_impact_follow_measured_ones_of_the_same_severity() {
        let c = curate(&[
            finding(Severity::Alto, "JVM / Macchina", "jvm", 0.0, &[]),
            finding(Severity::Alto, "Main thread", "measured", 3.0, &[]),
        ]);
        assert_eq!(titles(&c.main), ["measured", "jvm"]);
    }

    #[test]
    fn lag_spike_leads_the_list_after_critical() {
        let c = curate(&[
            finding(Severity::Medio, "Main thread", "big medium", 9.5, &[]),
            spike(),
            finding(Severity::Alto, "Main thread", "alto", 1.0, &[]),
            finding(Severity::Critico, "Main thread", "crit", 0.5, &[]),
        ]);
        assert_eq!(titles(&c.main), ["crit", "spikes", "alto", "big medium"]);
    }

    #[test]
    fn overview_stays_first() {
        let overview = finding(
            Severity::Info,
            crate::i18n::t("Panoramica", "Overview"),
            "overview",
            0.0,
            &[],
        );
        let c = curate(&[
            finding(Severity::Critico, "Main thread", "crit", 5.0, &[]),
            overview,
        ]);
        assert_eq!(titles(&c.main), ["overview", "crit"]);
    }

    #[test]
    fn every_finding_is_kept_visible() {
        let mut v = Vec::new();
        for i in 0..12 {
            v.push(finding(
                Severity::Basso,
                "Main thread",
                &format!("b{i}"),
                i as f64,
                &[],
            ));
        }
        let c = curate(&v);
        assert_eq!(c.main.len(), 12);
        assert_eq!(c.main[0].title, "b11");
    }

    #[test]
    fn plugin_finding_is_merged_into_matching_category() {
        let mut category = finding(
            Severity::Critico,
            "Main thread",
            "sync database",
            5.71,
            &["EconomyShop 2.4.1 → ShopRepository.saveBalances"],
        );
        category.solutions = vec!["Move queries async".into()];
        let mut plugin = finding(
            Severity::Critico,
            "Plugin/Mod",
            "EconomyShop 2.4.1 pesa",
            5.71,
            &["EconomyShop 2.4.1"],
        );
        plugin.evidence = vec![
            "Tempo del main thread con EconomyShop 2.4.1 nello stack: 5.71%".into(),
            "Punti di ingresso: SaveTask.run 5.71%".into(),
        ];
        plugin.solutions = vec![
            "EconomyShop 2.4.1: il plugin esegue «database sincrono» sul main thread".into(),
            "Aggiorna EconomyShop 2.4.1 all'ultima versione e controlla la sua configurazione (x)"
                .into(),
            "Se il costo non è giustificato dalla funzione che offre, valuta un'alternativa".into(),
        ];
        let c = curate(&[category, plugin]);
        assert_eq!(titles(&c.main), ["sync database"]);
        let merged = &c.main[0];
        assert_eq!(merged.evidence, ["Punti di ingresso: SaveTask.run 5.71%"]);
        assert_eq!(merged.solutions, ["Move queries async"]);
    }

    #[test]
    fn plugin_finding_with_different_impact_is_kept_separate() {
        let category = finding(
            Severity::Medio,
            "Main thread",
            "listeners",
            3.0,
            &["AntiCheatX → SpeedCheck.check"],
        );
        let plugin = finding(
            Severity::Medio,
            "Plugin/Mod",
            "AntiCheatX pesa",
            9.0,
            &["AntiCheatX"],
        );
        let c = curate(&[category, plugin]);
        assert_eq!(c.main.len(), 2);
    }

    #[test]
    fn plugin_finding_for_another_plugin_is_kept_separate() {
        let category = finding(
            Severity::Medio,
            "Main thread",
            "listeners",
            7.4,
            &["AntiCheatX → SpeedCheck.check"],
        );
        let plugin = finding(
            Severity::Medio,
            "Plugin/Mod",
            "OtherPlugin pesa",
            7.4,
            &["OtherPlugin"],
        );
        let c = curate(&[category, plugin]);
        assert_eq!(c.main.len(), 2);
    }

    #[test]
    fn event_specific_advice_goes_first_and_table_pointer_is_dropped() {
        let mut listeners = finding(
            Severity::Basso,
            "Main thread",
            "listeners",
            7.4,
            &["AntiCheatX 5.0.0 → SpeedCheck.check"],
        );
        listeners.solutions = vec![
            "Guarda la tabella «Eventi» per vedere quale evento e quale plugin pesano di più"
                .into(),
            "Nei listener esci subito quando l'evento non è rilevante".into(),
        ];
        let mut events = finding(
            Severity::Medio,
            "Plugin/Mod",
            "events",
            7.4,
            &["AntiCheatX 5.0.0"],
        );
        events.evidence = vec!["PlayerMoveEvent → AntiCheatX 5.0.0 (7.40%)".into()];
        events.solutions =
            vec!["AntiCheatX 5.0.0 (MoveListener.onMove) su PlayerMoveEvent: esci subito".into()];
        let c = curate(&[listeners, events]);
        assert_eq!(c.main.len(), 1);
        let merged = &c.main[0];
        assert_eq!(
            merged.solutions,
            [
                "AntiCheatX 5.0.0 (MoveListener.onMove) su PlayerMoveEvent: esci subito",
                "Nei listener esci subito quando l'evento non è rilevante",
            ]
        );
        assert_eq!(
            merged.evidence,
            ["PlayerMoveEvent → AntiCheatX 5.0.0 (7.40%)"]
        );
    }

    #[test]
    fn generic_advice_is_kept_when_it_is_the_only_advice() {
        let mut plugin = finding(
            Severity::Medio,
            "Plugin/Mod",
            "Lonely pesa",
            6.0,
            &["Lonely"],
        );
        plugin.solutions = vec![
            "Aggiorna Lonely all'ultima versione e controlla la sua configurazione (x)".into(),
        ];
        let c = curate(&[plugin]);
        assert_eq!(c.main[0].solutions.len(), 1);
    }

    #[test]
    fn standalone_plugin_finding_loses_generic_advice_when_specific_exists() {
        let mut plugin = finding(Severity::Medio, "Plugin/Mod", "Solo pesa", 6.0, &["Solo"]);
        plugin.solutions = vec![
            "Riduci la frequenza dei suoi task".into(),
            "Aggiorna Solo all'ultima versione e controlla la sua configurazione (x)".into(),
            "Se il costo non è giustificato dalla funzione che offre, valuta altro".into(),
        ];
        let c = curate(&[plugin]);
        assert_eq!(c.main[0].solutions, ["Riduci la frequenza dei suoi task"]);
    }

    #[test]
    fn info_notes_are_separated_from_the_main_list() {
        let c = curate(&[
            finding(Severity::Info, "Main thread", "note", 0.0, &[]),
            finding(Severity::Medio, "Main thread", "real", 5.0, &[]),
        ]);
        assert_eq!(titles(&c.main), ["real"]);
        assert_eq!(titles(&c.notes), ["note"]);
    }
}

#[cfg(test)]
mod view_tests {
    use super::*;

    fn finding(severity: Severity, area: &str, title: &str, impact: f64) -> Finding {
        Finding {
            severity,
            area: area.into(),
            title: title.into(),
            impact_pct: impact,
            evidence: Vec::new(),
            explanation: String::new(),
            solutions: vec!["Fix it".into()],
            culprits: Vec::new(),
        }
    }

    fn overview() -> Finding {
        let mut f = finding(
            Severity::Info,
            crate::i18n::t("Panoramica", "Overview"),
            "overview",
            0.0,
        );
        f.solutions.clear();
        f
    }

    fn spikes() -> Finding {
        finding(
            Severity::Medio,
            crate::i18n::t("Picchi di lag", "Lag spikes"),
            "spikes",
            0.0,
        )
    }

    fn titles(v: &[Finding]) -> Vec<&str> {
        v.iter().map(|f| f.title.as_str()).collect()
    }

    #[test]
    fn five_percent_is_the_threshold() {
        let below = finding(Severity::Basso, "Main thread", "x", 4.9);
        let at = finding(Severity::Basso, "Main thread", "x", 5.0);
        assert!(!below.is_consumer());
        assert!(at.is_consumer());
    }

    #[test]
    fn measured_medium_below_threshold_is_not_a_consumer() {
        assert!(!finding(Severity::Medio, "Main thread", "x", 3.0).is_consumer());
    }

    #[test]
    fn high_and_critical_always_count() {
        assert!(finding(Severity::Alto, "Main thread", "x", 2.52).is_consumer());
        assert!(finding(Severity::Critico, "Main thread", "x", 0.0).is_consumer());
    }

    #[test]
    fn spikes_always_count() {
        assert!(spikes().is_consumer());
    }

    #[test]
    fn snapshot_findings_without_a_share_follow_severity() {
        assert!(finding(Severity::Medio, "JVM / Macchina", "x", 0.0).is_consumer());
        assert!(!finding(Severity::Basso, "JVM / Macchina", "x", 0.0).is_consumer());
    }

    #[test]
    fn advice_and_notes_never_count() {
        let profile = crate::i18n::t("Profilo", "Profile");
        let config = crate::i18n::t("Configurazione", "Configuration");
        assert!(!finding(Severity::Basso, profile, "x", 0.0).is_consumer());
        assert!(!finding(Severity::Alto, profile, "x", 0.0).is_consumer());
        assert!(!finding(Severity::Basso, config, "x", 0.0).is_consumer());
        assert!(!finding(Severity::Info, "Main thread", "x", 40.0).is_consumer());
    }

    #[test]
    fn view_orders_by_severity_then_consumption_and_drops_the_overview() {
        let v = view(
            &[
                overview(),
                finding(Severity::Alto, "Main thread", "chunks", 2.52),
                finding(Severity::Medio, "Main thread", "entities", 17.6),
                finding(Severity::Basso, "Main thread", "collisions", 13.8),
                finding(Severity::Medio, "Main thread", "ai", 6.0),
                finding(Severity::Basso, "Main thread", "small", 3.0),
                spikes(),
                finding(Severity::Info, "Main thread", "note", 0.0),
            ],
            false,
        );
        assert_eq!(
            titles(&v.shown),
            ["spikes", "chunks", "entities", "ai", "collisions"]
        );
        assert_eq!(titles(&v.rest), ["small"]);
        assert_eq!(titles(&v.notes), ["note"]);
    }

    #[test]
    fn overview_with_advice_is_kept() {
        let mut empty = overview();
        empty.title = "no samples".into();
        empty.solutions = vec!["Record again".into()];
        let v = view(&[empty], false);
        assert_eq!(titles(&v.shown), ["no samples"]);
    }

    #[test]
    fn critical_stays_on_top_even_without_a_share() {
        let v = view(
            &[
                finding(Severity::Medio, "Main thread", "big", 40.0),
                finding(Severity::Critico, "JVM / Macchina", "oom", 0.0),
            ],
            false,
        );
        assert_eq!(titles(&v.shown), ["oom", "big"]);
    }

    #[test]
    fn all_keeps_everything_in_severity_order() {
        let v = view(
            &[
                finding(Severity::Basso, "Main thread", "small", 3.0),
                finding(Severity::Alto, "Main thread", "chunks", 2.52),
            ],
            true,
        );
        assert_eq!(titles(&v.shown), ["chunks", "small"]);
        assert!(v.rest.is_empty());
    }
}
