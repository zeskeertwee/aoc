use aoc_runner_derive::{aoc_generator, aoc};
use aoclib::aoc_test;
use aoclib::graph::{Graph, Edge};
use aoclib::vec2::Vector2;
use aoclib::mat3::Mat3;
use rustc_hash::FxHashMap;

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
    let node_distances = determine_node_distances_x_y(input);

    // find the grid size and the node that has xy coordinates equal to half the grid size
    let grid_size = *node_distances[0].iter().max_by_key(|(_, cost)| **cost).unwrap().1;
    node_distances[0].iter()
        .filter(|(_, cost)| **cost == grid_size / 2)
        .filter(|(node, cost)| node_distances[1].get(*node).unwrap() == *cost)
        .map(|(node, _)| *node)
        .next()
        .unwrap()
}

#[aoc(day6, part2)]
fn part2(input: &Graph<u16, u8>) -> Vector2<usize> {
    let node_distances = determine_node_distances_x_y(input);

    // derive coordinates per point as [node_distances[0], node_distances[1]]
    // which results in a 45 degree rotated grid, but that doesn't matter as the affine transform
    // will move *everything in it's right place* <-- Radiohead reference!! :)
    let coordinates = node_distances[0].iter()
        .map(|(node, x)| (node, Vector2::new(*x as i8, *node_distances[1].get(node).unwrap() as i8)))
        .fold(FxHashMap::default(), |mut acc, (node, coord)| {
            acc.insert(node, coord);
            acc
        });

    // now perform the derivation of the affine transform matrix
    let affine_transform_matrix = Mat3::derive_affine_transform(
        [
            coordinates.get(&1).unwrap().convert(),
            coordinates.get(&2).unwrap().convert(),
            coordinates.get(&3).unwrap().convert()
        ],
        [
            Vector2::new(47.0, 30.0),
            Vector2::new(29.0, 59.0),
            Vector2::new(56.0, 35.0)
        ]
    );

    // and at last we get our resulting coordinate for the target point
    affine_transform_matrix.affine_transform_vec2(coordinates.get(&2026).unwrap().convert())
        .apply_fn(|v| v.round() as usize)
}

fn determine_node_distances_x_y(graph: &Graph<u16, u8>) -> [FxHashMap<u16, u8>; 2] {
    // find the nodes that only have two connections
    let edges: Vec<u16> = graph.nodes.iter()
        .filter(|node| graph.edges.get(node).unwrap().len() == 2)
        .map(|node| *node)
        .collect();

    // take the first edge, and compute the distance/cost to each other node from that edge
    let node_distances_x = graph.flood_fill_node_distances(edges[0]);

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
    // is orthogonal to the line that edges[0] makes so each point gets a unique coordinate in a rotated xy plane
    let node_distances_y = graph.flood_fill_node_distances(third_edge);

    [node_distances_x, node_distances_y]
}

aoc_test!(test_day6, "../input/2026/day6.txt", 854, Vector2::new(45, 57));