use crate::rules::{Finding, Severity};

pub const MAIN_LIMIT: usize = 5;

pub struct Curated {
    pub main: Vec<Finding>,
    pub minor: Vec<Finding>,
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

fn priority(f: &Finding) -> f64 {
    let weight = match f.severity {
        Severity::Critico => 2.0,
        Severity::Alto => 1.5,
        _ => 1.0,
    };
    if f.impact_pct > 0.0 {
        return f.impact_pct * weight;
    }
    if is_spike(f) {
        return 10.0;
    }
    match f.severity {
        Severity::Critico => 12.0,
        Severity::Alto => 8.0,
        Severity::Medio => 4.0,
        _ => 0.5,
    }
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
    primaries.sort_by(|a, b| priority(b).total_cmp(&priority(a)));
    let mut main = overview;
    let mut minor: Vec<Finding> = Vec::new();
    let mut shown = 0usize;
    for f in primaries {
        if shown < MAIN_LIMIT || f.severity == Severity::Critico || is_spike(&f) {
            shown += 1;
            main.push(f);
        } else {
            minor.push(f);
        }
    }
    Curated { main, minor, notes }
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
    fn higher_impact_outranks_lower_severity_label() {
        let c = curate(&[
            finding(Severity::Critico, "Main thread", "small critical", 2.5, &[]),
            finding(Severity::Medio, "Main thread", "big medium", 9.5, &[]),
        ]);
        assert_eq!(titles(&c.main), ["big medium", "small critical"]);
    }

    #[test]
    fn overview_stays_first_and_is_not_counted_in_the_limit() {
        let overview = finding(
            Severity::Info,
            crate::i18n::t("Panoramica", "Overview"),
            "overview",
            0.0,
            &[],
        );
        let mut v = vec![overview];
        for i in 0..MAIN_LIMIT {
            v.push(finding(
                Severity::Medio,
                "Main thread",
                &format!("m{i}"),
                10.0 - i as f64,
                &[],
            ));
        }
        let c = curate(&v);
        assert_eq!(c.main.len(), MAIN_LIMIT + 1);
        assert_eq!(c.main[0].title, "overview");
        assert!(c.minor.is_empty());
    }

    #[test]
    fn only_the_top_findings_stay_visible() {
        let mut v = Vec::new();
        for i in 0..(MAIN_LIMIT + 3) {
            v.push(finding(
                Severity::Medio,
                "Main thread",
                &format!("m{i}"),
                20.0 - i as f64,
                &[],
            ));
        }
        let c = curate(&v);
        assert_eq!(c.main.len(), MAIN_LIMIT);
        assert_eq!(c.minor.len(), 3);
        assert_eq!(c.minor[0].title, "m5");
    }

    #[test]
    fn critical_findings_are_never_folded_away() {
        let mut v = Vec::new();
        for i in 0..MAIN_LIMIT {
            v.push(finding(
                Severity::Medio,
                "Main thread",
                &format!("m{i}"),
                30.0 - i as f64,
                &[],
            ));
        }
        v.push(finding(Severity::Critico, "Main thread", "crit", 0.6, &[]));
        let c = curate(&v);
        assert!(titles(&c.main).contains(&"crit"));
        assert!(!titles(&c.minor).contains(&"crit"));
    }

    #[test]
    fn lag_spike_finding_is_never_folded_away() {
        let mut v = Vec::new();
        for i in 0..(MAIN_LIMIT + 2) {
            v.push(finding(
                Severity::Medio,
                "Main thread",
                &format!("m{i}"),
                40.0 - i as f64,
                &[],
            ));
        }
        v.push(spike());
        let c = curate(&v);
        assert!(titles(&c.main).contains(&"spikes"));
        assert!(!titles(&c.minor).contains(&"spikes"));
    }

    #[test]
    fn lag_spike_ranks_above_high_severity_without_impact() {
        let c = curate(&[
            finding(Severity::Alto, "JVM / Macchina", "jvm", 0.0, &[]),
            spike(),
        ]);
        assert_eq!(titles(&c.main), ["spikes", "jvm"]);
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
