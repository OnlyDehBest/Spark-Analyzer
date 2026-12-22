#[allow(dead_code)]
#[path = "support/fixture.rs"]
mod fixture;

use prost::Message;
use sparkscope::model::Profile;
use sparkscope::proto::{SamplerData, StackTraceNode, ThreadNode};
use sparkscope::sampler;

fn direct(bytes: &[u8]) -> Profile {
    Profile::from_sampler(sampler::decode(bytes).expect("direct decode"))
}

fn via_prost(bytes: &[u8]) -> Profile {
    Profile::from_proto(SamplerData::decode(bytes).expect("prost decode"))
}

fn assert_same(bytes: &[u8]) {
    let (a, b) = (direct(bytes), via_prost(bytes));
    assert_eq!(format!("{:?}", a.threads), format!("{:?}", b.threads));
    assert_eq!(a.meta, b.meta);
    assert_eq!(a.window_ids, b.window_ids);
    assert_eq!(a.window_stats, b.window_stats);
    assert_eq!(a.sources.class_sources, b.sources.class_sources);
    assert_eq!(a.sources.method_sources, b.sources.method_sources);
    assert_eq!(a.sources.line_sources, b.sources.line_sources);
}

fn node(class: &str, times: Vec<f64>, children_refs: Vec<i32>) -> StackTraceNode {
    StackTraceNode {
        class_name: class.into(),
        method_name: "run".into(),
        times,
        children_refs,
        ..Default::default()
    }
}

fn single_thread(children: Vec<StackTraceNode>, refs: Vec<i32>, times: Vec<f64>) -> Vec<u8> {
    SamplerData {
        threads: vec![ThreadNode {
            name: "Server thread".into(),
            children,
            times,
            children_refs: refs,
        }],
        ..Default::default()
    }
    .encode_to_vec()
}

#[test]
fn matches_prost_on_every_fixture() {
    for data in [
        fixture::sample(),
        fixture::sample_paper_wait(),
        fixture::sample_alloc(),
        fixture::sample_malicious(),
        fixture::sample_without_config(),
    ] {
        assert_same(&data.encode_to_vec());
    }
}

#[test]
fn matches_prost_when_window_counts_differ_between_nodes() {
    let bytes = single_thread(
        vec![
            node("a.Short", vec![1.0], vec![]),
            node("a.Long", vec![1.0, 2.0, 3.0, 4.0], vec![]),
            node("a.Parent", vec![5.0, 6.0], vec![0, 1, -1, 99]),
        ],
        vec![2],
        vec![10.0, 20.0],
    );
    assert_same(&bytes);
}

#[test]
fn accepts_unpacked_repeated_fields() {
    let mut leaf = vec![0x1a, 1, b'A', 0x22, 1, b'm', 0x41];
    leaf.extend_from_slice(&7.5f64.to_le_bytes());
    let mut parent = vec![0x1a, 1, b'B', 0x22, 1, b'm', 0x41];
    parent.extend_from_slice(&9.0f64.to_le_bytes());
    parent.extend_from_slice(&[0x48, 0]);
    let mut thread = vec![0x0a, 1, b't', 0x28, 1];
    for n in [&leaf, &parent] {
        thread.extend_from_slice(&[0x1a, n.len() as u8]);
        thread.extend_from_slice(n);
    }
    let mut bytes = vec![0x12, thread.len() as u8];
    bytes.extend_from_slice(&thread);
    assert_same(&bytes);
    let p = direct(&bytes);
    assert_eq!(p.threads[0].roots, vec![1]);
    assert_eq!(p.threads[0].nodes[1].children, vec![0]);
}

#[test]
fn truncated_or_mistyped_data_is_an_error() {
    let bytes = fixture::sample().encode_to_vec();
    for cut in [1, 2, bytes.len() / 2, bytes.len() - 1] {
        assert_eq!(
            sampler::decode(&bytes[..cut]).is_ok(),
            SamplerData::decode(&bytes[..cut]).is_ok(),
            "cut at {cut}"
        );
    }
    assert!(sampler::decode(&[0x10, 0x01]).is_err());
    assert!(sampler::decode(&[0x12, 0x03, 0x1a, 0x05, 0x00]).is_err());
}

#[test]
fn cyclic_or_shared_references_cannot_loop_the_analysis() {
    let bytes = single_thread(
        vec![
            node("a.A", vec![5.0], vec![1, 0]),
            node("a.B", vec![4.0], vec![0]),
            node("a.C", vec![3.0], vec![1]),
        ],
        vec![0, 0],
        vec![5.0],
    );
    let p = direct(&bytes);
    let t = &p.threads[0];
    assert_eq!(t.roots, vec![0]);
    assert_eq!(t.nodes[0].children, vec![1]);
    assert!(t.nodes[1].children.is_empty());
    assert!(t.nodes[2].children.is_empty());
    let analysis = sparkscope::analysis::analyze(&p);
    assert_eq!(analysis.main.total, 5.0);
}
