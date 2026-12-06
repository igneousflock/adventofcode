use std::{collections::HashMap, ops::Deref, str::FromStr};

use arrayvec::ArrayVec;
use itertools::Itertools;

use super::Solver;

#[derive(Debug)]
pub struct Day06(Vec<ConnectionInfo>);

impl Solver for Day06 {
    fn with_input(input: String) -> Self {
        let connections = input.lines().map(ConnectionInfo::parse).collect_vec();

        Self(connections)
    }

    fn part1(&self) -> Option<String> {
        let graph = Graph::from_connections(&self.0);

        let mut distances = graph
            .connection_counts()
            .map(|(node, count)| {
                let dist = match count {
                    0 | 1 => panic!(),
                    2 => 0,
                    3 => 1,
                    _ => u32::MAX,
                };
                (node, dist)
            })
            .collect::<HashMap<_, _>>();

        for edge in graph.edges() {
            update_distance_of_children(edge, 2, &graph, &mut distances);
        }

        let center = distances
            .into_iter()
            .max_by_key(|(_, d)| *d)
            .map(|(n, _)| n)
            .unwrap();

        Some(center.to_string())
    }
}

fn update_distance_of_children(
    n: NodeId,
    child_distance: u32,
    graph: &Graph,
    distances: &mut HashMap<NodeId, u32>,
) {
    for child in graph.children(n) {
        let current_distance = distances.get_mut(child).unwrap();
        if child_distance < *current_distance {
            *current_distance = child_distance;
            update_distance_of_children(*child, child_distance + 1, graph, distances);
        }
    }
}

#[derive(Clone, Debug)]
struct ConnectionInfo {
    from: NodeId,
    to: ArrayVec<NodeId, 4>,
}

impl ConnectionInfo {
    fn parse(line: &str) -> Self {
        let (from, connections) = line.split_once('-').unwrap();

        let from = from.parse::<u32>().unwrap().into();
        let to = connections.split(',').map(|s| s.parse().unwrap()).collect();

        Self { from, to }
    }
}

#[derive(Debug)]
struct Graph(HashMap<NodeId, ArrayVec<NodeId, 4>>);

impl Graph {
    fn from_connections(connections: &[ConnectionInfo]) -> Self {
        let mut graph = HashMap::<NodeId, ArrayVec<_, 4>>::new();

        for c in connections {
            graph
                .entry(c.from)
                .and_modify(|list| list.extend(c.to.clone()))
                .or_insert_with(|| c.to.clone());

            for to in &c.to {
                graph
                    .entry(*to)
                    .and_modify(|to| to.push(c.from))
                    .or_insert_with(|| ArrayVec::from_iter([c.from]));
            }
        }

        Self(graph)
    }

    fn connection_counts(&self) -> impl Iterator<Item = (NodeId, usize)> {
        self.0.iter().map(|(n, c)| (*n, c.len()))
    }

    fn edges(&self) -> impl Iterator<Item = NodeId> {
        self.0
            .iter()
            .filter_map(|(n, connections)| (connections.len() == 3).then_some(*n))
    }

    fn children(&self, node: NodeId) -> &[NodeId] {
        self.0.get(&node).unwrap()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct NodeId(u32);

impl Deref for NodeId {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<u32> for NodeId {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl FromStr for NodeId {
    type Err = <u32 as FromStr>::Err;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse()?))
    }
}
