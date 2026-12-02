use serde::Serialize;

use super::MetaInfo;
use crate::analysis::{Analysis, median};
use crate::model::{Mode, Profile};
use crate::rules::Finding;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Level {
    Low,
    Medium,
    High,
}

impl Level {
    pub fn label(self) -> &'static str {
        let t = crate::i18n::t;
        match self {
            Level::High => t("alta", "high"),
            Level::Medium => t("media", "medium"),
            Level::Low => t("bassa", "low"),
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Level::High => "high",
            Level::Medium => "med",
            Level::Low => "low",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Reliability {
    pub level: Level,
    pub lagging: bool,
    pub samples: u64,
    pub coverage: Option<f64>,
    pub unknown_pct: f64,
    pub notes: Vec<String>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Certainty {
    pub level: Level,
    pub margin_pp: f64,
}

pub struct Inputs {
    pub cpu_mode: bool,
    pub interval_ms: f64,
    pub busy_ms: f64,
    pub duration_s: f64,
    pub lagging: bool,
    pub coverage: Option<f64>,
    pub unknown_pct: f64,
    pub ticked_threshold: Option<i64>,
    pub window_filter: bool,
}

fn cap(level: &mut Level, notes: &mut Vec<String>, to: Level, why: String) {
    if to < *level {
        *level = to;
    }
    notes.push(why);
}

pub fn samples_from(busy_ms: f64, interval_ms: f64) -> u64 {
    if interval_ms > 0.0 && busy_ms > 0.0 {
        (busy_ms / interval_ms).round() as u64
    } else {
        0
    }
}

pub fn margin_pp(share_pct: f64, samples: u64) -> f64 {
    if samples == 0 {
        return 100.0;
    }
    let p = (share_pct / 100.0).clamp(0.0, 1.0);
    1.96 * (p * (1.0 - p) / samples as f64).sqrt() * 100.0
}

pub fn assess_inputs(i: &Inputs) -> Reliability {
    let mut level = Level::High;
    let mut notes: Vec<String> = Vec::new();
    let samples = if i.cpu_mode {
        samples_from(i.busy_ms, i.interval_ms)
    } else {
        0
    };

    if !i.cpu_mode {
        cap(
            &mut level,
            &mut notes,
            Level::Medium,
            tf!(
                "Il profilo non misura il tempo di CPU: da solo non può indicare cosa fa laggare il server",
                "This profile does not measure CPU time: on its own it cannot tell what makes the server lag"
            ),
        );
    } else if samples < 100 {
        cap(
            &mut level,
            &mut notes,
            Level::Low,
            tf!(
                "Solo {} campioni del main thread: troppo pochi per percentuali affidabili",
                "Only {} main thread samples: too few for reliable percentages",
                samples
            ),
        );
    } else if samples < 1000 {
        cap(
            &mut level,
            &mut notes,
            Level::Medium,
            tf!(
                "Solo {} campioni del main thread: le percentuali hanno un margine d'errore ampio",
                "Only {} main thread samples: percentages have a wide margin of error",
                samples
            ),
        );
    }

    if i.duration_s > 0.0 && i.duration_s < 30.0 {
        cap(
            &mut level,
            &mut notes,
            Level::Low,
            tf!(
                "Profilo di soli {:.0} secondi: non basta per distinguere un picco da un caso",
                "Profile of only {:.0} seconds: not enough to tell a spike from chance",
                i.duration_s
            ),
        );
    } else if i.duration_s > 0.0 && i.duration_s < 120.0 {
        cap(
            &mut level,
            &mut notes,
            Level::Medium,
            tf!(
                "Profilo di {:.0} secondi: pochi picchi da confrontare",
                "Profile of {:.0} seconds: few spikes to compare",
                i.duration_s
            ),
        );
    }

    if !i.lagging {
        cap(
            &mut level,
            &mut notes,
            Level::Low,
            tf!(
                "Nel periodo profilato il server non era in lag: non c'è una causa del lag da trovare",
                "The server was not lagging during the profile: there is no lag cause to find"
            ),
        );
    }

    if let Some(c) = i.coverage {
        if c < 0.5 {
            cap(
                &mut level,
                &mut notes,
                Level::Low,
                tf!(
                    "Il lavoro campionato del main thread spiega solo il {:.0}% dell'MSPT misurato: il resto è fuori dallo stack campionato (GC, CPU rubata, I/O, attese)",
                    "The sampled main thread work explains only {:.0}% of the measured MSPT: the rest is outside the sampled stack (GC, stolen CPU, I/O, waits)",
                    c * 100.0
                ),
            );
        } else if c < 0.75 {
            cap(
                &mut level,
                &mut notes,
                Level::Medium,
                tf!(
                    "Il lavoro campionato del main thread spiega il {:.0}% dell'MSPT misurato: una parte del lag è fuori dallo stack campionato",
                    "The sampled main thread work explains {:.0}% of the measured MSPT: part of the lag is outside the sampled stack",
                    c * 100.0
                ),
            );
        } else if c > 1.5 {
            cap(
                &mut level,
                &mut notes,
                Level::Medium,
                tf!(
                    "Il lavoro campionato supera l'MSPT misurato di {:.1} volte: parte dell'attesa potrebbe essere contata come lavoro",
                    "The sampled work exceeds the measured MSPT by {:.1}x: part of the waiting may be counted as work",
                    c
                ),
            );
        }
    }

    if i.unknown_pct > 40.0 {
        cap(
            &mut level,
            &mut notes,
            Level::Low,
            tf!(
                "Il {:.0}% del tempo è in codice non attribuibile a un plugin o a Minecraft",
                "{:.0}% of the time is in code that cannot be attributed to a plugin or to Minecraft",
                i.unknown_pct
            ),
        );
    } else if i.unknown_pct > 25.0 {
        cap(
            &mut level,
            &mut notes,
            Level::Medium,
            tf!(
                "Il {:.0}% del tempo è in codice non attribuibile a un plugin o a Minecraft",
                "{:.0}% of the time is in code that cannot be attributed to a plugin or to Minecraft",
                i.unknown_pct
            ),
        );
    }

    if let Some(th) = i.ticked_threshold {
        notes.push(tf!(
            "Profilo con --only-ticks-over {}: contiene solo i tick più lenti",
            "Profile with --only-ticks-over {}: it contains only the slowest ticks",
            th
        ));
    }
    if i.window_filter {
        notes.push(tf!(
            "L'analisi riguarda solo una parte delle finestre del profilo",
            "The analysis covers only part of the profile windows"
        ));
    }

    Reliability {
        level,
        lagging: i.lagging,
        samples,
        coverage: i.coverage,
        unknown_pct: i.unknown_pct,
        notes,
    }
}

fn coverage(a: &Analysis) -> Option<f64> {
    let ratios: Vec<f64> = a
        .windows
        .iter()
        .filter(|w| w.ticks > 0 && w.mspt_median > 0.0 && w.busy > 0.0)
        .map(|w| w.busy_per_tick / w.mspt_median)
        .collect();
    if ratios.len() < 2 {
        None
    } else {
        Some(median(&ratios))
    }
}

fn is_lagging(a: &Analysis, m: &MetaInfo) -> bool {
    !a.spikes.is_empty()
        || m.tps
            .is_some_and(|t| t.iter().any(|v| *v > 0.0 && *v < 19.0))
        || m.mspt_p95.is_some_and(|v| v >= 50.0)
        || a.main.busy_per_tick.is_some_and(|v| v >= 45.0)
}

pub fn assess(p: &Profile, a: &Analysis, m: &MetaInfo) -> Reliability {
    let unknown = crate::i18n::t("Sconosciuto", "Unknown");
    let unknown_pct = a
        .buckets
        .iter()
        .find(|b| b.name == unknown)
        .map(|b| b.pct)
        .unwrap_or(0.0);
    assess_inputs(&Inputs {
        cpu_mode: p.mode == Mode::Execution,
        interval_ms: p.interval_ms(),
        busy_ms: a.main.busy,
        duration_s: m.duration_s,
        lagging: is_lagging(a, m),
        coverage: coverage(a),
        unknown_pct,
        ticked_threshold: m.ticked_threshold,
        window_filter: m.window_filter.is_some(),
    })
}

pub fn fmt_samples(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1000 {
        format!("{}k", (n as f64 / 1000.0).round() as u64)
    } else {
        n.to_string()
    }
}

pub fn summary_line(r: &Reliability) -> String {
    let t = crate::i18n::t;
    let mut s = format!(
        "{}: {}",
        t("Affidabilità della diagnosi", "Diagnosis reliability"),
        r.level.label()
    );
    if r.samples > 0 {
        s.push_str(&format!(
            " · ~{} {}",
            fmt_samples(r.samples),
            t("campioni", "samples")
        ));
    }
    if let Some(c) = r.coverage {
        s.push_str(&format!(
            " · {} {:.0}% {}",
            t("copertura", "coverage"),
            c * 100.0,
            t("dell'MSPT", "of the MSPT")
        ));
    }
    s
}

pub fn certainty_line(c: &Certainty, samples: u64) -> String {
    crate::tf!(
        "Certezza: {} (margine ±{:.2} punti percentuali su ~{} campioni)",
        "Certainty: {} (margin ±{:.2} percentage points over ~{} samples)",
        c.level.label(),
        c.margin_pp,
        fmt_samples(samples)
    )
}

pub fn certainty(r: &Reliability, f: &Finding) -> Option<Certainty> {
    if f.impact_pct <= 0.0 || r.samples == 0 {
        return None;
    }
    let half = margin_pp(f.impact_pct, r.samples);
    let rel = half / f.impact_pct;
    let by_stats = if rel <= 0.25 {
        Level::High
    } else if rel <= 0.5 {
        Level::Medium
    } else {
        Level::Low
    };
    Some(Certainty {
        level: by_stats.min(r.level),
        margin_pp: half,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Inputs {
        Inputs {
            cpu_mode: true,
            interval_ms: 4.0,
            busy_ms: 400_000.0,
            duration_s: 600.0,
            lagging: true,
            coverage: Some(1.0),
            unknown_pct: 5.0,
            ticked_threshold: None,
            window_filter: false,
        }
    }

    #[test]
    fn healthy_profile_is_high() {
        let r = assess_inputs(&base());
        assert_eq!(r.level, Level::High);
        assert_eq!(r.samples, 100_000);
        assert!(r.notes.is_empty(), "{:?}", r.notes);
    }

    #[test]
    fn too_few_samples_is_low_and_few_is_medium() {
        let mut i = base();
        i.busy_ms = 200.0;
        assert_eq!(assess_inputs(&i).level, Level::Low);
        i.busy_ms = 2_000.0;
        assert_eq!(assess_inputs(&i).level, Level::Medium);
    }

    #[test]
    fn short_profile_is_capped() {
        let mut i = base();
        i.duration_s = 20.0;
        assert_eq!(assess_inputs(&i).level, Level::Low);
        i.duration_s = 90.0;
        assert_eq!(assess_inputs(&i).level, Level::Medium);
    }

    #[test]
    fn server_not_lagging_is_low_with_a_note() {
        let mut i = base();
        i.lagging = false;
        let r = assess_inputs(&i);
        assert_eq!(r.level, Level::Low);
        assert_eq!(r.notes.len(), 1);
    }

    #[test]
    fn coverage_gaps_are_flagged_both_ways() {
        let mut i = base();
        i.coverage = Some(0.4);
        assert_eq!(assess_inputs(&i).level, Level::Low);
        i.coverage = Some(0.6);
        assert_eq!(assess_inputs(&i).level, Level::Medium);
        i.coverage = Some(1.7);
        assert_eq!(assess_inputs(&i).level, Level::Medium);
        i.coverage = Some(0.95);
        assert_eq!(assess_inputs(&i).level, Level::High);
        i.coverage = None;
        assert_eq!(assess_inputs(&i).level, Level::High);
    }

    #[test]
    fn unknown_code_lowers_the_level() {
        let mut i = base();
        i.unknown_pct = 30.0;
        assert_eq!(assess_inputs(&i).level, Level::Medium);
        i.unknown_pct = 55.0;
        assert_eq!(assess_inputs(&i).level, Level::Low);
    }

    #[test]
    fn non_cpu_profile_has_no_samples_and_is_at_most_medium() {
        let mut i = base();
        i.cpu_mode = false;
        let r = assess_inputs(&i);
        assert_eq!(r.samples, 0);
        assert_eq!(r.level, Level::Medium);
    }

    #[test]
    fn filters_only_add_notes() {
        let mut i = base();
        i.ticked_threshold = Some(100);
        i.window_filter = true;
        let r = assess_inputs(&i);
        assert_eq!(r.level, Level::High);
        assert_eq!(r.notes.len(), 2);
    }

    #[test]
    fn margin_shrinks_with_samples_and_is_symmetric() {
        let wide = margin_pp(10.0, 100);
        let narrow = margin_pp(10.0, 10_000);
        assert!(
            wide > narrow * 9.0 && wide < narrow * 11.0,
            "{wide} {narrow}"
        );
        assert!((margin_pp(10.0, 500) - margin_pp(90.0, 500)).abs() < 1e-9);
        assert_eq!(margin_pp(10.0, 0), 100.0);
        assert!((margin_pp(50.0, 10_000) - 0.98).abs() < 0.01);
    }

    fn finding(pct: f64) -> Finding {
        Finding {
            severity: crate::rules::Severity::Alto,
            area: String::new(),
            title: String::new(),
            impact_pct: pct,
            evidence: Vec::new(),
            explanation: String::new(),
            solutions: Vec::new(),
            culprits: Vec::new(),
        }
    }

    #[test]
    fn finding_certainty_follows_samples_and_profile_level() {
        let r = assess_inputs(&base());
        let c = certainty(&r, &finding(5.7)).expect("has impact");
        assert_eq!(c.level, Level::High);
        assert!(c.margin_pp < 0.2, "{}", c.margin_pp);

        let mut few = base();
        few.busy_ms = 2_000.0;
        let r = assess_inputs(&few);
        let c = certainty(&r, &finding(2.0)).expect("has impact");
        assert_eq!(c.level, Level::Low);

        let mut bad = base();
        bad.lagging = false;
        let r = assess_inputs(&bad);
        let c = certainty(&r, &finding(30.0)).expect("has impact");
        assert_eq!(c.level, Level::Low);

        assert!(certainty(&assess_inputs(&base()), &finding(0.0)).is_none());
    }
}
