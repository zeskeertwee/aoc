use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::aoc_test;
use aoclib::graph::{Graph, Edge};

#[aoc_generator(day6)]
fn parse_input(input: &str) -> Graph<u16, u8> {
    let edges = input.lines()
        .map(|l| {
            let mut parts = l.split('-');

            let from: u16 = parts.next().unwrap().parse().unwrap();

            let mut to: Vec<u16> = Vec::with_capacity(7);
            for i in parts.next().unwrap().split(',') {
                to.push(i.parse().unwrap())
            }

            to.into_iter().map(move |to| Edge {
                src: from,
                dst: to,
                cost: 1
            })
        }).flatten().collect();

    Graph::new_bidirectional_edges(edges)
}

#[aoc(day6, part1)]
fn part1(input: &Graph<u16, u8>) -> u16 {
    // find the nodes that only have two connections
    let edges: Vec<u16> = input.nodes.iter()
        .filter(|node| input.edges.get(node).unwrap().len() == 2)
        .map(|node| *node)
        .collect();

    // take the first edge, and compute the distance/cost to each other node from that edge
    let node_distances_x = input.flood_fill_node_distances(edges[0]);

    // find the furthest edge (opposite from edges[0])
    let furthest_edge = node_distances_x.iter()
        .max_by_key(|(_, dist)| **dist)
        .map(|(node, _)| *node)
        .unwrap();

    // find a third edge that is not edges[0] or furthest_edge
    let third_edge = edges.into_iter()
        .skip(1)
        .filter(|node| *node != furthest_edge)
        .next()
        .unwrap();

    // find the node distances from an edge where the line of the 'circle' (it's not round since we have manhattan distance)
    // is orthogonal to the line that edges[0] makes so we are left with one set of points on a line
    let node_distances_z = input.flood_fill_node_distances(third_edge);

    let middle_distance = node_distances_x.get(&furthest_edge).unwrap().clone() / 2;

    // find the node where the distance to both edges is half the size of one edge of the 2D plane
    // this works since we are not using euclidian distance, but manhattan distance
    node_distances_x.into_iter()
        .filter(|(_, dist)| *dist == middle_distance)
        .filter(|(node, dist)| node_distances_z.get(node).unwrap() == dist)
        .map(|(node, _)| node)
        .next()
        .unwrap()
}

aoc_test!(test_day6, "../input/2026/day6.txt", 854);