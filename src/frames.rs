use std::sync::Arc;

use rustc_hash::FxHashMap;

use crate::model::Node;

#[derive(Default)]
pub struct FrameTable {
    ids: FxHashMap<Arc<str>, u32>,
    strings: Vec<Arc<str>>,
    methods: FxHashMap<(u32, u32), u32>,
    frames: FxHashMap<(u32, u32, i32), u32>,
}

impl FrameTable {
    fn string(&mut self, s: &str) -> u32 {
        if let Some(id) = self.ids.get(s) {
            return *id;
        }
        let id = self.strings.len() as u32;
        let shared: Arc<str> = Arc::from(s);
        self.strings.push(shared.clone());
        self.ids.insert(shared, id);
        id
    }

    pub fn node(&mut self, class: &str, method: &str, desc: &str, line: i32) -> Node {
        let class = self.string(class);
        let method = self.string(method);
        let desc = self.string(desc);
        let next_method = self.methods.len() as u32;
        let method_key = *self.methods.entry((class, method)).or_insert(next_method);
        let next_frame = self.frames.len() as u32;
        let frame = *self
            .frames
            .entry((method_key, desc, line))
            .or_insert(next_frame);
        Node {
            class: self.strings[class as usize].clone(),
            method: self.strings[method as usize].clone(),
            desc: self.strings[desc as usize].clone(),
            line,
            method_key,
            frame,
            parent: None,
            children: Vec::new(),
            total: 0.0,
        }
    }
}
