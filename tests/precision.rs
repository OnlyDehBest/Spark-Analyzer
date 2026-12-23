use std::collections::BTreeMap;

use sparkscope::analysis;
use sparkscope::model::Profile;
use sparkscope::patterns::Cat;
use sparkscope::proto::*;
use sparkscope::report::{self, Report};
use sparkscope::rules::Severity;

const WINDOWS: usize = 5;
const TICKS: i32 = 1200;
const WINDOW_MS: f64 = 60_000.0;

const SERVER: &str = "net.minecraft.server.MinecraftServer";
const LEVEL: &str = "net.minecraft.server.level.ServerLevel";
const LIVING: &str = "net.minecraft.world.entity.LivingEntity";
const EVENTS: &str = "org.bukkit.plugin.SimplePluginManager";
const MOVE_DESC: &str = "(Lorg/bukkit/event/player/PlayerMoveEvent;)V";

#[derive(Default)]
struct Tree {
    frame: (String, String, String),
    own: f64,
    kids: Vec<Tree>,
}

impl Tree {
    fn add(&mut self, stack: &[(&str, &str, &str)], per_window: f64) {
        let Some((class, method, desc)) = stack.first() else {
            self.own += per_window;
            return;
        };
        let key = (class.to_string(), method.to_string(), desc.to_string());
        let at = match self.kids.iter().position(|k| k.frame == key) {
            Some(at) => at,
            None => {
                self.kids.push(Tree {
                    frame: key,
                    ..Default::default()
                });
                self.kids.len() - 1
            }
        };
        self.kids[at].add(&stack[1..], per_window);
    }

    fn total(&self) -> f64 {
        self.own + self.kids.iter().map(Tree::total).sum::<f64>()
    }

    fn flatten(&self, out: &mut Vec<StackTraceNode>) -> i32 {
        let children_refs: Vec<i32> = self.kids.iter().map(|k| k.flatten(out)).collect();
        out.push(StackTraceNode {
            class_name: self.frame.0.clone(),
            method_name: self.frame.1.clone(),
            method_desc: self.frame.2.clone(),
            times: vec![self.total(); WINDOWS],
            children_refs,
            ..Default::default()
        });
        out.len() as i32 - 1
    }
}

struct Server {
    root: Tree,
    plugins: BTreeMap<String, String>,
    busy_per_window: f64,
    tps: f64,
    worst_tick: f64,
}

type Frame<'a> = (&'a str, &'a str, &'a str);

impl Server {
    fn new() -> Server {
        Server {
            root: Tree::default(),
            plugins: BTreeMap::new(),
            busy_per_window: 0.0,
            tps: 20.0,
            worst_tick: 40.0,
        }
    }

    fn work(mut self, ms_per_tick: f64, frames: &[Frame]) -> Server {
        let per_window = ms_per_tick * f64::from(TICKS);
        let mut stack = vec![
            (SERVER, "runServer", ""),
            (SERVER, "tickServer", ""),
            (LEVEL, "tick", ""),
        ];
        stack.extend_from_slice(frames);
        self.root.add(&stack, per_window);
        self.busy_per_window += per_window;
        self
    }

    fn plugin(mut self, class: &str, name: &str) -> Server {
        self.plugins.insert(class.into(), name.into());
        self
    }

    fn lagging(mut self) -> Server {
        self.tps = 15.0;
        self.worst_tick = 300.0;
        self
    }

    fn worst_tick(mut self, ms: f64) -> Server {
        self.worst_tick = ms;
        self
    }

    fn report(mut self) -> Report {
        let idle = (WINDOW_MS - self.busy_per_window).max(0.0);
        self.root.add(
            &[
                (SERVER, "runServer", ""),
                (SERVER, "waitUntilNextTick", ""),
                ("java.util.concurrent.locks.LockSupport", "parkNanos", ""),
            ],
            idle,
        );
        let mean = self.busy_per_window / f64::from(TICKS);
        let mut nodes = Vec::new();
        let refs: Vec<i32> = self
            .root
            .kids
            .iter()
            .map(|k| k.flatten(&mut nodes))
            .collect();
        let windows: BTreeMap<i32, WindowStatistics> = (0..WINDOWS as i32)
            .map(|i| {
                let stats = WindowStatistics {
                    ticks: TICKS,
                    tps: self.tps,
                    mspt_median: mean,
                    mspt_max: if i == 2 { self.worst_tick } else { mean * 1.5 },
                    duration: 60_000,
                    ..Default::default()
                };
                (i, stats)
            })
            .collect();
        let sources = self
            .plugins
            .values()
            .map(|name| {
                let meta = PluginOrModMetadata {
                    name: name.clone(),
                    version: "1.0".into(),
                    ..Default::default()
                };
                (name.clone(), meta)
            })
            .collect();
        let data = SamplerData {
            metadata: Some(SamplerMetadata {
                interval: 4000,
                end_time: 300_000,
                number_of_ticks: TICKS * WINDOWS as i32,
                platform_statistics: Some(PlatformStatistics {
                    tps: Some(platform_statistics::Tps {
                        last1m: self.tps,
                        last5m: self.tps,
                        last15m: self.tps,
                        game_target_tps: 20,
                    }),
                    mspt: Some(platform_statistics::Mspt {
                        last1m: Some(RollingAverageValues {
                            mean,
                            max: self.worst_tick,
                            percentile95: mean * 1.3,
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                sources,
                ..Default::default()
            }),
            threads: vec![ThreadNode {
                name: "Server thread".into(),
                children: nodes,
                times: vec![self.root.total(); WINDOWS],
                children_refs: refs,
            }],
            class_sources: self.plugins,
            time_windows: (0..WINDOWS as i32).collect(),
            time_window_statistics: windows,
            ..Default::default()
        };
        let profile = Profile::from_proto(data);
        let a = analysis::analyze(&profile);
        report::build(&profile, a, "test", None, "profile")
    }
}

const ENTITY: Frame = (LIVING, "tick", "");
const DB: Frame = ("java.sql.Statement", "executeUpdate", "");
const CALL: Frame = (EVENTS, "callEvent", "");

fn on_move(class: &'static str) -> Frame<'static> {
    (class, "onMove", MOVE_DESC)
}

#[test]
fn an_unloaded_server_has_no_serious_problem_and_no_main_cause() {
    let r = Server::new()
        .work(3.0, &[ENTITY])
        .work(1.0, &[(LEVEL, "tickBlockEntities", "")])
        .worst_tick(60.0)
        .report();
    assert!(
        r.findings.iter().all(|f| f.severity > Severity::Alto),
        "{:?}",
        r.findings
            .iter()
            .map(|f| (&f.title, f.severity))
            .collect::<Vec<_>>()
    );
    assert_eq!(r.summary.cause, None, "{:?}", r.summary.lines);
    assert!(
        r.summary.lines.iter().any(|l| l.contains("4.00 ms")),
        "the summary says how much of the tick is used: {:?}",
        r.summary.lines
    );
    assert!(
        r.summary
            .lines
            .iter()
            .any(|l| l.contains("--only-ticks-over 50")),
        "the isolated slow tick is not hidden: {:?}",
        r.summary.lines
    );
    assert!(
        r.findings
            .iter()
            .any(|f| f.title == "Nessun lag evidente nel periodo profilato")
    );
}

#[test]
fn a_real_stall_is_still_reported_on_a_light_server() {
    let r = Server::new()
        .work(3.0, &[ENTITY])
        .work(1.0, &[(LEVEL, "tickBlockEntities", "")])
        .worst_tick(400.0)
        .report();
    let cause = r.summary.cause.expect("a 400 ms tick is a defect");
    assert!(
        cause.starts_with("1 finestra su 5 con lag spike") && cause.contains("400"),
        "{cause}"
    );
    assert!(
        r.findings.iter().all(|f| f.severity > Severity::Critico),
        "average shares do not explain a stall: {:?}",
        r.findings
            .iter()
            .map(|f| (&f.title, f.severity))
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_blocking_call_is_still_reported_on_an_unloaded_server() {
    let r = Server::new()
        .work(3.0, &[ENTITY])
        .work(1.0, &[("com.shop.Repo", "save", ""), DB])
        .plugin("com.shop.Repo", "Shop")
        .report();
    let cause = r.summary.cause.expect("a main thread query is a defect");
    assert!(cause.contains("database"), "{cause}");
    assert!(
        cause.contains("Shop") && cause.contains("Repo.save"),
        "{cause}"
    );
}

#[test]
fn a_marginal_plugin_is_not_blamed_for_a_category() {
    let r = Server::new()
        .lagging()
        .work(35.0, &[ENTITY])
        .work(12.0, &[DB])
        .work(0.6, &[("com.tiny.Hook", "tick", ""), DB])
        .plugin("com.tiny.Hook", "TinyPlugin")
        .report();
    let database = r
        .findings
        .iter()
        .find(|f| f.title.starts_with("Accesso a database sincrono"))
        .expect("database finding");
    assert!(
        database.solutions.iter().all(|s| !s.contains("TinyPlugin")),
        "{:?}",
        database.solutions
    );
    let cause = r.summary.cause.expect("cause");
    assert!(!cause.contains("TinyPlugin"), "{cause}");
}

#[test]
fn the_events_overview_does_not_replace_the_plugin_as_main_cause() {
    let r = Server::new()
        .work(10.0, &[(LEVEL, "tickBlockEntities", "")])
        .work(20.0, &[CALL, on_move("com.ac.MoveListener")])
        .plugin("com.ac.MoveListener", "AntiCheat")
        .report();
    let cause = r.summary.cause.expect("cause");
    assert!(cause.contains("AntiCheat"), "{cause}");
}

#[test]
fn an_event_fired_back_through_another_plugin_is_not_counted_twice() {
    let listener = on_move("com.ac.MoveListener");
    let other = ("com.tp.Teleporter", "teleport", "");
    let r = Server::new()
        .lagging()
        .work(30.0, &[ENTITY])
        .work(10.0, &[CALL, listener, other, CALL, listener])
        .plugin("com.ac.MoveListener", "AntiCheat")
        .plugin("com.tp.Teleporter", "Teleport")
        .report();
    let source = r
        .analysis
        .sources
        .iter()
        .find(|s| s.source == "AntiCheat")
        .expect("source");
    let events: f64 = r
        .analysis
        .events
        .iter()
        .filter(|e| e.source == "AntiCheat")
        .map(|e| e.pct)
        .sum();
    assert!(
        events <= source.incl_pct + 1e-9,
        "events {events} > plugin {}",
        source.incl_pct
    );
    let entries: f64 = source.top_entries.iter().map(|e| e.pct).sum();
    assert!(
        entries <= source.incl_pct + 1e-9,
        "entries {entries} > plugin {}",
        source.incl_pct
    );
}

const BLOCK: &str = "org.bukkit.craftbukkit.block.CraftBlock";
const LEVEL_BASE: &str = "net.minecraft.world.level.Level";
const CHUNKS: &str = "net.minecraft.server.level.ServerChunkCache";
const EXECUTOR: &str = "net.minecraft.server.level.ServerChunkCache$MainThreadExecutor";

fn loads_chunks(r: &Report) -> bool {
    r.analysis
        .categories
        .iter()
        .any(|c| c.cat == Cat::ChunkLoadSync)
}

fn scanner(tail: &[Frame<'static>]) -> Report {
    let mut frames = vec![
        ("demo.heavy.BlockScanner", "scanBlocks", ""),
        (BLOCK, "getType", ""),
        (LEVEL_BASE, "getBlockState", ""),
        (LEVEL_BASE, "getChunk", ""),
        (CHUNKS, "getChunk", ""),
    ];
    frames.extend_from_slice(tail);
    Server::new()
        .plugin("demo.heavy.BlockScanner", "DemoHeavy")
        .work(40.0, &frames)
        .report()
}

#[test]
fn reading_blocks_of_a_loaded_chunk_is_not_a_chunk_load() {
    let r = scanner(&[(
        "ca.spottedleaf.concurrentutil.map.ConcurrentChainedLong2ReferenceHashTable",
        "getNode",
        "",
    )]);
    assert!(!loads_chunks(&r));
    assert!(
        r.findings
            .iter()
            .all(|f| !f.title.to_lowercase().contains("chunk")),
        "nessun rilievo sui chunk per una lettura in memoria"
    );
}

#[test]
fn waiting_for_a_chunk_is_still_a_chunk_load() {
    let r = scanner(&[
        (EXECUTOR, "managedBlock", ""),
        ("java.util.concurrent.locks.LockSupport", "parkNanos", ""),
    ]);
    assert!(loads_chunks(&r));
    let joined = scanner(&[
        (CHUNKS, "syncLoad", ""),
        ("java.util.concurrent.CompletableFuture", "join", ""),
    ]);
    assert!(loads_chunks(&joined));
}
