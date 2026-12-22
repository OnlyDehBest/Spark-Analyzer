use std::collections::BTreeMap;

use sparkscope::analysis;
use sparkscope::model::Profile;
use sparkscope::proto::*;
use sparkscope::report::{self, Report};

const WINDOWS: usize = 5;
const WINDOW_MS: f64 = 60_000.0;
const POOL: &str = "Folia Region Scheduler Thread (x4)";

const RUN: (&str, &str) = ("java.lang.Thread", "run");
const EDF: &str = "ca.spottedleaf.concurrentutil.scheduler.EDFSchedulerThreadPool$TickThreadRunner";
const STEALING: &str =
    "ca.spottedleaf.concurrentutil.scheduler.StealingScheduledThreadPool$TickThreadRunner";
const AFFINITY: &str =
    "io.canvasmc.canvas.threadedregions.scheduler.AffinitySchedulerThreadPool$TickThreadRunner";
const PARK: (&str, &str) = ("java.util.concurrent.locks.LockSupport", "parkNanos");
const HEAVY: &str = "com.heavy.Listener";
const LIGHT: &str = "com.light.Task";

type Stack = Vec<(&'static str, &'static str)>;

fn work(plugin: &'static str) -> Stack {
    vec![
        RUN,
        (EDF, "run"),
        (
            "io.papermc.paper.threadedregions.TickRegionScheduler$RegionScheduleHandle",
            "runTick",
        ),
        ("net.minecraft.server.MinecraftServer", "tickServer"),
        ("net.minecraft.server.level.ServerLevel", "tick"),
        (plugin, "onTick"),
    ]
}

fn idle(pool: &'static str) -> Stack {
    vec![
        RUN,
        (pool, "run"),
        PARK,
        ("jdk.internal.misc.Unsafe", "park"),
    ]
}

fn sleeping_server_thread() -> (&'static str, Vec<(Stack, f64)>) {
    (
        "Server thread",
        vec![(
            vec![
                RUN,
                ("net.minecraft.server.MinecraftServer", "runServer"),
                ("java.lang.Thread", "sleep"),
            ],
            WINDOW_MS,
        )],
    )
}

#[derive(Default)]
struct Tree {
    frame: (&'static str, &'static str),
    own: f64,
    kids: Vec<Tree>,
}

impl Tree {
    fn add(&mut self, stack: &[(&'static str, &'static str)], time: f64) {
        let Some(frame) = stack.first() else {
            self.own += time;
            return;
        };
        let at = match self.kids.iter().position(|k| k.frame == *frame) {
            Some(at) => at,
            None => {
                self.kids.push(Tree {
                    frame: *frame,
                    ..Default::default()
                });
                self.kids.len() - 1
            }
        };
        self.kids[at].add(&stack[1..], time);
    }

    fn total(&self) -> f64 {
        self.own + self.kids.iter().map(Tree::total).sum::<f64>()
    }

    fn flatten(&self, out: &mut Vec<StackTraceNode>) -> i32 {
        let children_refs = self.kids.iter().map(|k| k.flatten(out)).collect();
        out.push(StackTraceNode {
            class_name: self.frame.0.into(),
            method_name: self.frame.1.into(),
            times: vec![self.total(); WINDOWS],
            children_refs,
            ..Default::default()
        });
        out.len() as i32 - 1
    }
}

fn thread(name: &str, stacks: &[(Stack, f64)]) -> ThreadNode {
    let mut root = Tree::default();
    for (stack, time) in stacks {
        root.add(stack, *time);
    }
    let mut children = Vec::new();
    let children_refs = root.kids.iter().map(|k| k.flatten(&mut children)).collect();
    ThreadNode {
        name: name.into(),
        children,
        times: vec![root.total(); WINDOWS],
        children_refs,
    }
}

struct Server {
    brand: &'static str,
    ticks: i32,
    mspt_max: f64,
}

const CANVAS: Server = Server {
    brand: "Canvas",
    ticks: 0,
    mspt_max: 0.0,
};

const FOLIA: Server = Server {
    brand: "Folia",
    ticks: 4_800,
    mspt_max: 30.0,
};

fn profile(server: &Server, threads: Vec<(&str, Vec<(Stack, f64)>)>) -> Profile {
    let windows: BTreeMap<i32, WindowStatistics> = (0..WINDOWS as i32)
        .map(|i| {
            let stats = WindowStatistics {
                ticks: server.ticks,
                tps: 20.0,
                mspt_median: server.mspt_max / 3.0,
                mspt_max: server.mspt_max,
                duration: 60_000,
                ..Default::default()
            };
            (i, stats)
        })
        .collect();
    let sources = [("Heavy", HEAVY), ("Light", LIGHT)]
        .iter()
        .map(|(name, _)| {
            let meta = PluginOrModMetadata {
                name: name.to_string(),
                version: "1.0".into(),
                ..Default::default()
            };
            (name.to_string(), meta)
        })
        .collect();
    let data = SamplerData {
        metadata: Some(SamplerMetadata {
            interval: 4000,
            end_time: 300_000,
            number_of_ticks: server.ticks * WINDOWS as i32,
            platform_metadata: Some(PlatformMetadata {
                name: "Paper".into(),
                brand: server.brand.into(),
                ..Default::default()
            }),
            sources,
            ..Default::default()
        }),
        threads: threads.iter().map(|(n, s)| thread(n, s)).collect(),
        class_sources: [
            (HEAVY.to_string(), "Heavy".to_string()),
            (LIGHT.to_string(), "Light".to_string()),
        ]
        .into(),
        time_windows: (0..WINDOWS as i32).collect(),
        time_window_statistics: windows,
        ..Default::default()
    };
    Profile::from_proto(data)
}

fn report(profile: &Profile) -> Report {
    let a = analysis::analyze(profile);
    report::build(profile, a, "test", None, "profile")
}

fn busy_share(r: &Report) -> f64 {
    r.analysis.main.busy / r.analysis.main.total * 100.0
}

#[test]
fn parked_region_threads_are_idle_with_every_scheduler() {
    for pool in [EDF, STEALING, AFFINITY] {
        let p = profile(
            &CANVAS,
            vec![(
                POOL,
                vec![(idle(pool), WINDOW_MS * 3.0), (work(HEAVY), WINDOW_MS)],
            )],
        );
        let r = report(&p);
        assert!(
            (busy_share(&r) - 25.0).abs() < 0.01,
            "{pool}: {}",
            busy_share(&r)
        );
    }
}

#[test]
fn a_stealing_scheduler_parking_in_its_main_loop_is_idle() {
    let p = profile(
        &CANVAS,
        vec![(
            POOL,
            vec![
                (
                    vec![RUN, (STEALING, "run"), (STEALING, "mainLoop"), PARK],
                    WINDOW_MS,
                ),
                (work(HEAVY), WINDOW_MS),
            ],
        )],
    );
    let r = report(&p);
    assert!((busy_share(&r) - 50.0).abs() < 0.01, "{}", busy_share(&r));
}

#[test]
fn a_plugin_sleeping_inside_a_region_tick_is_not_idle() {
    let mut sleeping = work(HEAVY);
    sleeping.push(("java.lang.Thread", "sleep"));
    let p = profile(
        &CANVAS,
        vec![(
            POOL,
            vec![(sleeping, WINDOW_MS), (idle(EDF), WINDOW_MS * 3.0)],
        )],
    );
    let r = report(&p);
    assert!((busy_share(&r) - 25.0).abs() < 0.01, "{}", busy_share(&r));
}

#[test]
fn every_region_thread_is_analysed_even_with_an_idle_server_thread() {
    let p = profile(
        &CANVAS,
        vec![
            sleeping_server_thread(),
            (
                "Folia Region Scheduler Thread #0",
                vec![(work(LIGHT), 3_000.0), (idle(EDF), 57_000.0)],
            ),
            (
                "Folia Region Scheduler Thread #1",
                vec![(work(HEAVY), 57_000.0), (idle(EDF), 3_000.0)],
            ),
        ],
    );
    let r = report(&p);
    assert_eq!(r.analysis.main.thread, "Folia Region Scheduler Thread (x2)");
    assert!((busy_share(&r) - 50.0).abs() < 0.01, "{}", busy_share(&r));
    let owners: Vec<&str> = r
        .analysis
        .sources
        .iter()
        .map(|s| s.source.as_str())
        .collect();
    assert_eq!(owners.first(), Some(&"Heavy"), "{owners:?}");
    assert!(owners.contains(&"Light"), "{owners:?}");
    let cause = r.summary.cause.clone().expect("a saturated region thread");
    assert!(cause.contains("Heavy"), "{cause}");
    assert!(
        r.analysis
            .threads
            .iter()
            .any(|t| t.name == "Folia Region Scheduler Thread #1" && t.busy > 0.0),
        "each region thread keeps its own row"
    );
}

#[test]
fn a_folia_profile_without_region_threads_is_reported_as_incomplete() {
    let p = profile(&FOLIA, vec![sleeping_server_thread()]);
    let r = report(&p);
    let text = r.summary.lines.join("\n");
    assert!(text.contains("thread di regione"), "{text}");
    assert!(text.contains("--thread *"), "{text}");
    assert!(!text.contains("scarico"), "{text}");
    assert_eq!(r.summary.cause, None, "{text}");
    assert_eq!(r.summary.score, 0, "{text}");
    assert!(
        r.findings
            .iter()
            .any(|f| f.title.contains("thread di regione")),
        "the diagnosis says it too"
    );
}

#[test]
fn without_tick_times_a_regionized_server_is_never_declared_idle() {
    let p = profile(
        &CANVAS,
        vec![(POOL, vec![(work(HEAVY), 6_000.0), (idle(EDF), 234_000.0)])],
    );
    let r = report(&p);
    let text = r.summary.lines.join("\n");
    assert!(!text.contains("scarico"), "{text}");
    assert!(text.contains("--region"), "{text}");
    assert!(
        r.findings
            .iter()
            .all(|f| f.title != "Nessun lag evidente nel periodo profilato")
    );
}

#[test]
fn a_regionized_server_is_idle_when_no_region_tick_exceeds_the_budget() {
    let p = profile(
        &FOLIA,
        vec![(POOL, vec![(work(HEAVY), 6_000.0), (idle(EDF), 234_000.0)])],
    );
    let r = report(&p);
    let text = r.summary.lines.join("\n");
    assert!(text.contains("scarico"), "{text}");
}

#[test]
fn an_explicit_thread_choice_wins_over_the_region_threads() {
    let mut p = profile(
        &CANVAS,
        vec![
            sleeping_server_thread(),
            (POOL, vec![(work(HEAVY), WINDOW_MS)]),
        ],
    );
    assert!(p.select_thread("Server thread"));
    let r = report(&p);
    assert_eq!(r.analysis.main.thread, "Server thread");
}
