#[path = "support/fixture.rs"]
mod fixture;

use prost::Message;
use sparkscope::i18n::{self, Lang};
use sparkscope::report::{self, ConfigChange};
use sparkscope::rules::Severity;

fn build(data: sparkscope::proto::SamplerData) -> report::Report {
    let bytes = data.encode_to_vec();
    let l = sparkscope::loader::load_bytes(&bytes, "p.sparkprofile").unwrap();
    sparkscope::pipeline::build(l, None).unwrap().0
}

fn change<'a>(r: &'a report::Report, file: &str, path: &str) -> &'a ConfigChange {
    r.config_changes
        .iter()
        .find(|c| c.file == file && c.path == path)
        .unwrap_or_else(|| panic!("manca {file} › {path}"))
}

#[test]
fn collects_structured_changes_linked_to_findings() {
    let r = build(fixture::sample());
    assert!(r.config_changes.len() >= 15, "{}", r.config_changes.len());
    let inactive = change(
        &r,
        "spigot.yml",
        "world-settings.default.tick-inactive-villagers",
    );
    assert_eq!(inactive.current.as_deref(), Some("true"));
    assert_eq!(inactive.recommended, "false");
    assert!(inactive.gameplay);
    let explosions = change(
        &r,
        "config/paper-world-defaults.yml",
        "environment.optimize-explosions",
    );
    assert_eq!(explosions.recommended, "true");
    assert!(!explosions.gameplay);
    let chunks = change(
        &r,
        "config/paper-world-defaults.yml",
        "chunks.prevent-moving-into-unloaded-chunks",
    );
    assert_eq!(chunks.severity, Severity::Critico);
    assert!(chunks.reason.contains("chunk"));
    let villagers = change(
        &r,
        "spigot.yml",
        "world-settings.default.entity-activation-range.villagers",
    );
    assert_eq!(villagers.recommended, "16");
    let mut seen = std::collections::HashSet::new();
    for c in &r.config_changes {
        assert!(
            seen.insert((&c.file, &c.path)),
            "duplicato {} › {}",
            c.file,
            c.path
        );
    }
    let order: Vec<usize> = r
        .config_changes
        .iter()
        .map(|c| report::config_txt::file_rank(&c.file))
        .collect();
    assert!(
        order.windows(2).all(|w| w[0] <= w[1]),
        "ordine dei file: {order:?}"
    );
}

#[test]
fn renders_txt_in_both_languages() {
    let mut r = build(fixture::sample());
    r.all = true;
    let txt = report::config_txt::render(&r);
    for needle in [
        "CONFIGURAZIONI DA OTTIMIZZARE",
        "server.properties",
        "spigot.yml",
        "attuale: true",
        "nuovo:   false [!]",
        "guida community, non documentato da Paper",
        "onlynelchilling",
    ] {
        assert!(txt.contains(needle), "manca {needle}");
    }
    let explosions = txt.split("environment.optimize-explosions").nth(1).unwrap();
    assert!(!explosions.lines().take(3).any(|l| l.contains("[!]")));
    let _g = i18n::scoped(Lang::En);
    let mut r = build(fixture::sample());
    r.all = true;
    let txt = report::config_txt::render(&r);
    assert!(
        txt.contains("SETTINGS TO OPTIMIZE")
            && txt.contains("current: true")
            && txt.contains("new:     false [!]")
            && txt.contains("community guide, not documented by Paper")
    );
    for it in ["attuale", "nuovo:", "consigliato", "giocatori"] {
        assert!(!txt.contains(it), "italiano nel txt inglese: {it}");
    }
}

#[test]
fn report_has_download_link_only_when_there_is_something_to_change() {
    let r = build(fixture::sample());
    let html = report::html::render(&r);
    assert!(html.contains(r#"class="cfgdl""#));
    assert!(html.contains("download=\"configurazioni-ottimizzate.txt\""));
    assert!(html.contains("href=\"data:text/plain;charset=utf-8,"));
    assert!(html.contains(&format!(
        "Scarica le {} configurazioni da cambiare (.txt)",
        r.shown_config_changes().len()
    )));
    let unknown = build(fixture::sample_without_config());
    assert!(!unknown.config_changes.is_empty());
    assert!(unknown.config_changes.iter().all(|c| c.current.is_none()));
    assert!(report::config_txt::render(&unknown).contains("non presente nel profilo"));
    let mut clean = build(fixture::sample());
    clean.config_changes.clear();
    assert!(!report::html::render(&clean).contains(r#"class="cfgdl""#));
}

fn patch_paper_config(
    data: &mut sparkscope::proto::SamplerData,
    edits: &[(&str, &str, serde_json::Value)],
) {
    let m = data.metadata.as_mut().unwrap();
    let raw = m.server_configurations.get("paper/").unwrap().clone();
    let mut root: serde_json::Value = serde_json::from_str(&raw).unwrap();
    for (file, path, value) in edits {
        let mut node = root.get_mut(*file).unwrap().as_object_mut().unwrap();
        let parts: Vec<&str> = path.split('.').collect();
        for part in &parts[..parts.len() - 1] {
            node = node
                .entry(part.to_string())
                .or_insert_with(|| serde_json::json!({}))
                .as_object_mut()
                .unwrap();
        }
        node.insert(parts[parts.len() - 1].to_string(), value.clone());
    }
    m.server_configurations
        .insert("paper/".into(), root.to_string());
}

fn has_change(r: &report::Report, file: &str, path: &str) -> bool {
    r.config_changes
        .iter()
        .any(|c| c.file == file && c.path == path)
}

const SYNC: (&str, &str) = ("server.properties", "sync-chunk-writes");

#[test]
fn sync_chunk_writes_is_not_suggested_on_paper() {
    let r = build(fixture::sample());
    assert!(!has_change(&r, SYNC.0, SYNC.1));
    let txt = report::config_txt::render(&r);
    assert!(!txt.contains("sync-chunk-writes"));
    assert!(
        !r.findings
            .iter()
            .any(|f| f.solutions.iter().any(|s| s.contains("sync-chunk-writes")))
    );
}

#[test]
fn sync_chunk_writes_is_suggested_when_paper_property_enables_it() {
    let mut data = fixture::sample();
    let java = data
        .metadata
        .as_mut()
        .unwrap()
        .system_statistics
        .as_mut()
        .unwrap()
        .java
        .as_mut()
        .unwrap();
    java.vm_args
        .push_str(" -Dpaper.enable-sync-chunk-writes=true");
    let r = build(data);
    let c = change(&r, SYNC.0, SYNC.1);
    assert_eq!(c.recommended, "false");
}

#[test]
fn sync_chunk_writes_is_suggested_on_non_paper_servers() {
    let mut data = fixture::sample();
    let m = data.metadata.as_mut().unwrap();
    m.server_configurations.remove("paper/");
    m.platform_metadata.as_mut().unwrap().brand = "Spigot".into();
    m.platform_metadata.as_mut().unwrap().name = "Spigot".into();
    let r = build(data);
    assert!(has_change(&r, SYNC.0, SYNC.1));
}

const WORLD: &str = "config/paper-world-defaults.yml";
const GLOBAL: &str = "config/paper-global.yml";

#[test]
fn documented_paper_settings_are_suggested_when_present() {
    let mut data = fixture::sample();
    patch_paper_config(
        &mut data,
        &[
            (
                "world-defaults.yml",
                "misc.update-pathfinding-on-block-update",
                serde_json::json!(true),
            ),
            (
                "world-defaults.yml",
                "entities.behavior.zombies-target-turtle-eggs",
                serde_json::json!(true),
            ),
            (
                "world-defaults.yml",
                "entities.behavior.inactive-mob-goal-selector-throttle-rate",
                serde_json::json!("disabled"),
            ),
            (
                "world-defaults.yml",
                "chunks.flush-regions-on-save",
                serde_json::json!(true),
            ),
            (
                "global.yml",
                "chunk-system.io-threads",
                serde_json::json!(-1),
            ),
        ],
    );
    let r = build(data);
    let path = change(&r, WORLD, "misc.update-pathfinding-on-block-update");
    assert_eq!(path.recommended, "false");
    assert!(!path.gameplay);
    let eggs = change(&r, WORLD, "entities.behavior.zombies-target-turtle-eggs");
    assert_eq!(eggs.recommended, "false");
    assert!(eggs.gameplay);
    let throttle = change(
        &r,
        WORLD,
        "entities.behavior.inactive-mob-goal-selector-throttle-rate",
    );
    assert_eq!(throttle.current.as_deref(), Some("disabled"));
    assert!(throttle.gameplay);
    let flush = change(&r, WORLD, "chunks.flush-regions-on-save");
    assert_eq!(flush.recommended, "false");
    assert!(!flush.gameplay);
    let io = change(&r, GLOBAL, "chunk-system.io-threads");
    assert_eq!(io.current.as_deref(), Some("-1"));
    assert!(!io.gameplay);
}

#[test]
fn documented_paper_settings_stay_silent_when_the_version_lacks_them() {
    let r = build(fixture::sample());
    for path in [
        "misc.update-pathfinding-on-block-update",
        "entities.behavior.zombies-target-turtle-eggs",
        "entities.behavior.inactive-mob-goal-selector-throttle-rate",
        "chunks.flush-regions-on-save",
    ] {
        assert!(!has_change(&r, WORLD, path), "{path}");
    }
    assert!(!has_change(&r, GLOBAL, "chunk-system.io-threads"));
}

#[test]
fn settings_already_tuned_are_not_suggested() {
    let mut data = fixture::sample();
    patch_paper_config(
        &mut data,
        &[
            (
                "world-defaults.yml",
                "misc.update-pathfinding-on-block-update",
                serde_json::json!(false),
            ),
            (
                "world-defaults.yml",
                "entities.behavior.inactive-mob-goal-selector-throttle-rate",
                serde_json::json!(8),
            ),
            (
                "global.yml",
                "chunk-system.io-threads",
                serde_json::json!(3),
            ),
        ],
    );
    let r = build(data);
    assert!(!has_change(
        &r,
        WORLD,
        "misc.update-pathfinding-on-block-update"
    ));
    assert!(!has_change(
        &r,
        WORLD,
        "entities.behavior.inactive-mob-goal-selector-throttle-rate"
    ));
    assert!(!has_change(&r, GLOBAL, "chunk-system.io-threads"));
}

#[test]
fn source_label_separates_paper_docs_from_community_guides() {
    use sparkscope::rules::is_documented_by_paper as doc;
    assert!(doc(WORLD, "hopper.disable-move-event"));
    assert!(doc(GLOBAL, "chunk-system.io-threads"));
    assert!(doc("server.properties", "view-distance"));
    assert!(doc("bukkit.yml", "spawn-limits.monsters"));
    assert!(!doc(
        "spigot.yml",
        "world-settings.default.entity-activation-range.animals"
    ));
    assert!(!doc("purpur.yml", "settings.anything"));
    let mut r = build(fixture::sample());
    r.all = true;
    let txt = report::config_txt::render(&r);
    let block = txt
        .split("environment.optimize-explosions")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .next()
        .unwrap();
    assert!(!block.contains("fonte:"));
    let spigot = txt
        .split("world-settings.default.entity-activation-range.villagers")
        .nth(1)
        .unwrap()
        .split("\n\n")
        .next()
        .unwrap();
    assert!(spigot.contains("fonte:"));
}

#[test]
fn txt_lists_only_settings_linked_to_consumers_unless_all() {
    let mut r = build(fixture::sample());
    let linked = r.config_changes.iter().filter(|c| c.consumer).count();
    assert!(linked > 0 && linked < r.config_changes.len());
    assert_eq!(r.shown_config_changes().len(), linked);
    let txt = report::config_txt::render(&r);
    assert!(txt.contains(&format!("{linked} impostazioni da cambiare")));
    for c in r.config_changes.iter().filter(|c| c.consumer) {
        assert!(txt.contains(&c.path), "manca {}", c.path);
    }
    r.all = true;
    let all = report::config_txt::render(&r);
    assert!(all.contains(&format!(
        "{} impostazioni da cambiare",
        r.config_changes.len()
    )));
    assert!(all.len() > txt.len());
}
