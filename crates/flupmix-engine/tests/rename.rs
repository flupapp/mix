mod common;

use std::process::{Command, Stdio};

use common::wait_for;
use flupmix_core::model::{bus_node_name, strip_node_name};
use flupmix_core::shared::{Graph, GraphLink, PortDir};
use flupmix_core::MixerState;

/// Gives a virtual node its ports, which a session manager would otherwise do.
fn configure_ports(node: u32) {
    let status = Command::new("pw-cli")
        .args(["set-param", &node.to_string(), "PortConfig"])
        .arg(
            "{ direction: Input, mode: dsp, monitor: true, format: { mediaType: audio, \
             mediaSubtype: raw, format: F32P, rate: 48000, channels: 2, position: [ FL, FR ] } }",
        )
        .stdout(Stdio::null())
        .status()
        .expect("run pw-cli");
    assert!(status.success(), "pw-cli set-param failed: {status}");
}

/// Ids of the ports of `nodes`, and every cable on them as `(id, out, in)`.
fn cabling(graph: &Graph, nodes: &[u32]) -> (Vec<u32>, Vec<(u32, u32, u32)>) {
    let ports: Vec<u32> = graph
        .ports
        .iter()
        .filter(|p| nodes.contains(&p.node_id))
        .map(|p| p.id)
        .collect();
    let on_them = |l: &&GraphLink| ports.contains(&l.out_port) || ports.contains(&l.in_port);
    let links = graph
        .links
        .iter()
        .filter(on_them)
        .map(|l| (l.id, l.out_port, l.in_port))
        .collect();
    (ports, links)
}

#[test]
fn rename_keeps_nodes_and_cables() {
    common::isolated("rename_keeps_nodes_and_cables", || {
        let mut state = MixerState::starter();
        state.strips[1].buses.push(state.buses[0].id);
        let engine = flupmix_engine::spawn(state.clone());
        let handle = engine.handle();
        let renamed = [
            strip_node_name(state.strips[1].id),
            bus_node_name(state.buses[0].id),
        ];
        let deleted = [
            strip_node_name(state.strips[2].id),
            bus_node_name(state.buses[1].id),
        ];
        // `(id, label)` of the node with this `node.name`.
        let node = |name: &str| {
            let snapshot = handle.shared.snapshot();
            let mut nodes = snapshot.graph.nodes.iter();
            nodes
                .find(|n| n.name == name)
                .map(|n| (n.id, n.description.clone()))
        };
        wait_for("the virtual nodes", || {
            renamed.iter().chain(&deleted).all(|n| node(n).is_some())
        });
        let ids = renamed.each_ref().map(|n| node(n).expect("virtual node").0);

        // Strip monitor to mixer and mixer to bus, two cables each.
        ids.into_iter().for_each(configure_ports);
        let links = || cabling(&handle.shared.snapshot().graph, &ids).1.len();
        wait_for("the managed cables", || links() == 4);
        // A cable made by hand, as the patchbay does it.
        let (out_port, in_port) = {
            let graph = handle.shared.snapshot().graph.clone();
            let port = |node, dir, name: &str| {
                let mut ports = graph.ports.iter();
                ports
                    .find(|p| p.node_id == node && p.dir == dir && p.name.ends_with(name))
                    .expect("port")
                    .id
            };
            (
                port(ids[0], PortDir::Out, "_FL"),
                port(ids[1], PortDir::In, "_FR"),
            )
        };
        handle.send(flupmix_core::Command::Link { out_port, in_port });
        wait_for("the manual cable", || links() == 5);
        let before = cabling(&handle.shared.snapshot().graph, &ids);

        state.strips[1].name = "Chat".into();
        state.buses[0].name = "Stream".into();
        handle.set_state(&state);
        wait_for("the new labels", || {
            let labels = renamed.each_ref().map(|n| node(n).map(|n| n.1));
            labels == ["flupmix Chat", "flupmix Stream"].map(|l| Some(l.to_string()))
        });

        // Deleting comes after the rename on the wire, so once these are gone
        // anything the rename had torn down would be gone too.
        state.remove_strip(state.strips[2].id);
        state.remove_bus(state.buses[1].id);
        handle.set_state(&state);
        wait_for("the deleted nodes to go", || {
            deleted.iter().all(|n| node(n).is_none())
        });
        assert_eq!(cabling(&handle.shared.snapshot().graph, &ids), before);
    });
}
