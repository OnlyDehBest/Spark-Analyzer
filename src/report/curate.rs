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

fn is_generic_advice(s: &str) -> bool {
    s.contains("all'ultima versione e controlla la sua configurazione")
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
    for s in &secondary.solutions {
        if is_generic_advice(s) || is_redundant_with_category(s) || primary.solutions.contains(s) {
            continue;
        }
        primary.solutions.push(s.clone());
    }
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
        if shown < MAIN_LIMIT || f.severity == Severity::Critico {
            shown += 1;
            main.push(f);
        } else {
            minor.push(f);
        }
    }
    Curated { main, minor, notes }
}
