use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::proto::{
    PluginOrModMetadata, SamplerData, SamplerMetadata, WindowStatistics,
    sampler_metadata::SamplerMode,
};
use crate::sampler::Sampler;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Mode {
    Execution,
    Allocation,
    Lock,
}

impl Mode {
    pub fn unit(self) -> &'static str {
        match self {
            Mode::Execution | Mode::Lock => "ms",
            Mode::Allocation => "byte",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub class: Arc<str>,
    pub method: Arc<str>,
    pub desc: Arc<str>,
    pub line: i32,
    pub method_key: u32,
    pub frame: u32,
    pub parent: Option<u32>,
    pub children: Vec<u32>,
    pub total: f64,
}

impl Node {
    pub fn simple_class(&self) -> &str {
        simple_class(&self.class)
    }

    pub fn label(&self) -> String {
        format!("{}.{}", self.class, self.method)
    }

    pub fn short_label(&self) -> String {
        format!("{}.{}", self.simple_class(), self.method)
    }
}

pub fn simple_class(class: &str) -> &str {
    class.rsplit('.').next().unwrap_or(class)
}

pub fn outer_class(class: &str) -> &str {
    match class.find('$') {
        Some(i) => &class[..i],
        None => class,
    }
}

#[derive(Clone, Debug)]
pub struct Thread {
    pub name: String,
    pub nodes: Vec<Node>,
    pub roots: Vec<u32>,
    pub windows: usize,
    pub node_times: Vec<f32>,
    pub total: f64,
    pub window_totals: Vec<f64>,
}

impl Thread {
    pub fn node(&self, id: u32) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn times_of(&self, id: u32) -> &[f32] {
        let start = id as usize * self.windows;
        &self.node_times[start..start + self.windows]
    }

    pub fn self_time(&self, id: u32) -> f64 {
        let n = self.node(id);
        let child_sum: f64 = n.children.iter().map(|c| self.node(*c).total).sum();
        (n.total - child_sum).max(0.0)
    }

    pub fn path_to(&self, id: u32) -> Vec<u32> {
        let mut out = vec![id];
        let mut cur = self.node(id).parent;
        while let Some(p) = cur {
            out.push(p);
            cur = self.node(p).parent;
        }
        out.reverse();
        out
    }

    pub fn is_server_thread(&self) -> bool {
        let n = self.name.to_ascii_lowercase();
        n == "server thread"
            || n.starts_with("server thread")
            || n.starts_with("tick thread")
            || self.is_region_thread()
    }

    pub fn is_region_thread(&self) -> bool {
        self.name
            .to_ascii_lowercase()
            .contains("region scheduler thread")
    }

    fn pool_size(&self) -> usize {
        self.name
            .rsplit_once(" (x")
            .and_then(|(_, n)| n.strip_suffix(')'))
            .and_then(|n| n.parse().ok())
            .unwrap_or(1)
    }

    pub fn merged(threads: &[&Thread]) -> Thread {
        let size: usize = threads.iter().map(|t| t.pool_size()).sum();
        let base = threads.first().map_or("", |t| {
            let name = t.name.rsplit_once(" (x").map_or(t.name.as_str(), |x| x.0);
            name.rsplit_once(" #").map_or(name, |x| x.0)
        });
        let windows = threads.iter().map(|t| t.windows).max().unwrap_or(0);
        let mut out = Thread {
            name: format!("{base} (x{size})"),
            nodes: Vec::new(),
            roots: Vec::new(),
            windows,
            node_times: Vec::new(),
            total: 0.0,
            window_totals: vec![0.0; windows],
        };
        let mut index: HashMap<(Option<u32>, u32), u32> = HashMap::new();
        for thread in threads {
            out.total += thread.total;
            for (sum, value) in out.window_totals.iter_mut().zip(&thread.window_totals) {
                *sum += value;
            }
            let mut stack: Vec<(u32, Option<u32>)> =
                thread.roots.iter().rev().map(|r| (*r, None)).collect();
            while let Some((id, parent)) = stack.pop() {
                let node = thread.node(id);
                let target = *index.entry((parent, node.frame)).or_insert_with(|| {
                    let new = out.nodes.len() as u32;
                    out.nodes.push(Node {
                        parent,
                        children: Vec::new(),
                        total: 0.0,
                        ..node.clone()
                    });
                    out.node_times.resize(out.nodes.len() * windows, 0.0);
                    match parent {
                        Some(p) => out.nodes[p as usize].children.push(new),
                        None => out.roots.push(new),
                    }
                    new
                });
                out.nodes[target as usize].total += node.total;
                let start = target as usize * windows;
                for (sum, value) in out.node_times[start..].iter_mut().zip(thread.times_of(id)) {
                    *sum += value;
                }
                stack.extend(node.children.iter().rev().map(|c| (*c, Some(target))));
            }
        }
        out
    }
}

#[derive(Clone, Debug, Default)]
pub struct SourceResolver {
    pub class_sources: HashMap<String, String>,
    pub method_sources: HashMap<String, String>,
    pub line_sources: HashMap<String, String>,
    pub meta: BTreeMap<String, PluginOrModMetadata>,
}

impl SourceResolver {
    pub fn resolve(&self, node: &Node) -> Option<&str> {
        if !self.method_sources.is_empty() {
            let key = [&*node.class, &*node.method, &*node.desc].join(";");
            if let Some(s) = self.method_sources.get(&key) {
                return Some(s);
            }
        }
        if !self.line_sources.is_empty() && node.line > 0 {
            let key = format!("{};{}", node.class, node.line);
            if let Some(s) = self.line_sources.get(&key) {
                return Some(s);
            }
        }
        if let Some(s) = self.class_sources.get(&*node.class) {
            return Some(s);
        }
        let outer = outer_class(&node.class);
        if outer != &*node.class
            && let Some(s) = self.class_sources.get(outer)
        {
            return Some(s);
        }
        None
    }

    pub fn is_builtin(&self, source: &str) -> bool {
        self.meta.get(source).map(|m| m.builtin).unwrap_or(false)
    }

    pub fn display_name(&self, source: &str) -> String {
        match self.meta.get(source) {
            Some(m) if !m.version.is_empty() => format!(
                "{} {}",
                if m.name.is_empty() { source } else { &m.name },
                m.version
            ),
            Some(m) if !m.name.is_empty() => m.name.clone(),
            _ => source.to_string(),
        }
    }
}

pub struct Profile {
    pub meta: SamplerMetadata,
    pub mode: Mode,
    pub window_ids: Vec<i32>,
    pub window_stats: BTreeMap<i32, WindowStatistics>,
    pub threads: Vec<Thread>,
    pub sources: SourceResolver,
    pub thread_override: Option<usize>,
    pub window_filter: Option<Vec<usize>>,
    pub windows_total: usize,
    pub window_map: Vec<usize>,
}

impl Profile {
    pub fn from_health(h: crate::proto::HealthData) -> Profile {
        let hm = h.metadata.unwrap_or_default();
        let meta = SamplerMetadata {
            creator: hm.creator,
            platform_metadata: hm.platform_metadata,
            platform_statistics: hm.platform_statistics,
            system_statistics: hm.system_statistics,
            server_configurations: hm.server_configurations,
            sources: hm.sources.clone(),
            extra_platform_metadata: hm.extra_platform_metadata,
            metrics: hm.metrics,
            start_time: hm.generated_time,
            end_time: hm.generated_time,
            ..Default::default()
        };
        let window_ids: Vec<i32> = h.time_window_statistics.keys().copied().collect();
        let w = window_ids.len().max(1);
        let thread = Thread {
            name: "Server thread".into(),
            nodes: Vec::new(),
            roots: Vec::new(),
            windows: w,
            node_times: Vec::new(),
            total: 0.0,
            window_totals: vec![0.0; w],
        };
        Profile {
            meta,
            mode: Mode::Execution,
            window_ids,
            window_stats: h.time_window_statistics,
            threads: vec![thread],
            sources: SourceResolver {
                meta: hm.sources,
                ..Default::default()
            },
            thread_override: None,
            window_filter: None,
            windows_total: 0,
            window_map: Vec::new(),
        }
    }

    pub fn window_count(&self) -> usize {
        self.threads.first().map(|t| t.windows).unwrap_or(0)
    }

    pub fn restrict_windows(&mut self, selected: &[usize]) -> bool {
        let total = self.window_count();
        let mut sel: Vec<usize> = selected.iter().copied().filter(|w| *w < total).collect();
        sel.sort_unstable();
        sel.dedup();
        if total < 2 || sel.is_empty() || sel.len() == total {
            return false;
        }
        let ids: Vec<i32> = sel
            .iter()
            .map(|i| self.window_ids.get(*i).copied().unwrap_or(*i as i32))
            .collect();
        for t in &mut self.threads {
            let w = t.windows;
            if w != total {
                continue;
            }
            let n = t.nodes.len();
            let mut times = vec![0.0f32; n * sel.len()];
            for node in 0..n {
                let mut sum = 0.0f64;
                for (k, wi) in sel.iter().enumerate() {
                    let v = t.node_times[node * w + wi];
                    times[node * sel.len() + k] = v;
                    sum += v as f64;
                }
                t.nodes[node].total = sum;
            }
            t.node_times = times;
            t.window_totals = sel
                .iter()
                .map(|wi| t.window_totals.get(*wi).copied().unwrap_or(0.0))
                .collect();
            t.total = t.window_totals.iter().sum();
            if t.total <= 0.0 {
                t.total = t.roots.iter().map(|r| t.nodes[*r as usize].total).sum();
            }
            t.windows = sel.len();
        }
        self.threads.sort_by(|a, b| {
            b.total
                .partial_cmp(&a.total)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let stats: Vec<&WindowStatistics> = ids
            .iter()
            .filter_map(|id| self.window_stats.get(id))
            .collect();
        let tick_sum: i64 = stats.iter().map(|s| s.ticks as i64).sum();
        let scale = sel.len() as f64 / total as f64;
        if stats.len() == sel.len() && tick_sum > 0 {
            self.meta.number_of_ticks = tick_sum as i32;
        } else {
            self.meta.number_of_ticks = (self.meta.number_of_ticks as f64 * scale).round() as i32;
        }
        if let Some(agg) = self.meta.data_aggregator.as_mut()
            && agg.number_of_included_ticks > 0
        {
            agg.number_of_included_ticks = ((agg.number_of_included_ticks as f64) * scale)
                .round()
                .max(1.0) as i32;
        }
        let starts: Vec<i64> = stats
            .iter()
            .map(|s| s.start_time)
            .filter(|v| *v > 0)
            .collect();
        let ends: Vec<i64> = stats
            .iter()
            .map(|s| s.end_time)
            .filter(|v| *v > 0)
            .collect();
        if let (Some(a), Some(b)) = (starts.iter().min(), ends.iter().max()) {
            self.meta.start_time = *a;
            self.meta.end_time = *b;
        } else {
            let dur = (self.duration_ms() as f64 * scale) as i64;
            self.meta.end_time = self.meta.start_time + dur;
        }
        self.window_stats.retain(|k, _| ids.contains(k));
        self.window_ids = ids;
        self.window_map = sel.clone();
        self.windows_total = total;
        self.window_filter = Some(sel);
        true
    }

    pub fn select_thread(&mut self, name: &str) -> bool {
        let q = name.to_ascii_lowercase();
        let idx = self
            .threads
            .iter()
            .position(|t| t.name.to_ascii_lowercase() == q)
            .or_else(|| {
                self.threads
                    .iter()
                    .position(|t| t.name.to_ascii_lowercase().contains(&q))
            });
        self.thread_override = idx;
        idx.is_some()
    }

    pub fn from_proto(data: SamplerData) -> Profile {
        Profile::from_sampler(Sampler::from(data))
    }

    pub fn from_sampler(sampler: Sampler) -> Profile {
        let Sampler { data, threads: raw } = sampler;
        let meta = data.metadata.unwrap_or_default();
        let mode = match SamplerMode::try_from(meta.sampler_mode).unwrap_or(SamplerMode::Execution)
        {
            SamplerMode::Execution => Mode::Execution,
            SamplerMode::Allocation => Mode::Allocation,
            SamplerMode::Lock => Mode::Lock,
        };
        let mut window_ids = data.time_windows.clone();
        window_ids.sort_unstable();
        window_ids.dedup();

        let mut threads: Vec<Thread> = raw.into_iter().map(|t| t.build(window_ids.len())).collect();
        if threads.is_empty() {
            let w = window_ids.len().max(1);
            threads.push(Thread {
                name: "Server thread".into(),
                nodes: Vec::new(),
                roots: Vec::new(),
                windows: w,
                node_times: Vec::new(),
                total: 0.0,
                window_totals: vec![0.0; w],
            });
        }
        threads.sort_by(|a, b| {
            b.total
                .partial_cmp(&a.total)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let sources = SourceResolver {
            class_sources: data.class_sources.into_iter().collect(),
            method_sources: data.method_sources.into_iter().collect(),
            line_sources: data.line_sources.into_iter().collect(),
            meta: meta.sources.clone(),
        };
        Profile {
            mode,
            window_ids,
            window_stats: data.time_window_statistics,
            threads,
            sources,
            meta,
            thread_override: None,
            window_filter: None,
            windows_total: 0,
            window_map: Vec::new(),
        }
    }

    pub fn server_thread(&self) -> Option<usize> {
        self.threads
            .iter()
            .position(|t| t.is_region_thread())
            .or_else(|| {
                self.threads
                    .iter()
                    .position(|t| t.name.eq_ignore_ascii_case("server thread"))
            })
            .or_else(|| self.threads.iter().position(|t| t.is_server_thread()))
    }

    pub fn main_thread_index(&self) -> usize {
        self.thread_override
            .or_else(|| self.server_thread())
            .unwrap_or(0)
    }

    pub fn main_thread(&self) -> Cow<'_, Thread> {
        if self.thread_override.is_none() {
            let regions: Vec<&Thread> = self
                .threads
                .iter()
                .filter(|t| t.is_region_thread())
                .collect();
            if regions.len() > 1 {
                return Cow::Owned(Thread::merged(&regions));
            }
        }
        Cow::Borrowed(&self.threads[self.main_thread_index()])
    }

    pub fn platform_contains(&self, needle: &str) -> bool {
        self.meta.platform_metadata.as_ref().is_some_and(|p| {
            format!("{} {}", p.brand, p.name)
                .to_ascii_lowercase()
                .contains(needle)
        })
    }

    pub fn is_regionized(&self) -> bool {
        self.platform_contains("folia")
            || self.platform_contains("canvas")
            || self.threads.iter().any(Thread::is_region_thread)
    }

    pub fn missing_region_threads(&self) -> bool {
        self.thread_override.is_none()
            && self.is_regionized()
            && !self
                .threads
                .iter()
                .any(|t| t.is_region_thread() || t.name.starts_with("All ("))
    }

    pub fn duration_ms(&self) -> i64 {
        let m = &self.meta;
        if m.end_time > m.start_time {
            m.end_time - m.start_time
        } else {
            0
        }
    }

    pub fn interval_ms(&self) -> f64 {
        match self.mode {
            Mode::Execution => self.meta.interval as f64 / 1000.0,
            _ => self.meta.interval as f64,
        }
    }

    pub fn effective_ticks(&self) -> i32 {
        if let Some(agg) = self.meta.data_aggregator.as_ref()
            && agg.r#type == 1
            && agg.number_of_included_ticks > 0
        {
            return agg.number_of_included_ticks;
        }
        self.meta.number_of_ticks
    }

    pub fn ticked_threshold(&self) -> Option<i64> {
        let agg = self.meta.data_aggregator.as_ref()?;
        if agg.r#type == 1 {
            Some(agg.tick_length_threshold)
        } else {
            None
        }
    }
}
