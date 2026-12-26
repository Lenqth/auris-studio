//! Shared kit ordering and acoustic cluster filtering.
use auris_session::{DrumKitMap, DrumTargets};

pub(crate) fn rows(
    map: &DrumKitMap,
    targets: &DrumTargets,
    similar_to: Option<usize>,
    group: Option<usize>,
) -> Vec<(usize, Option<f64>)> {
    let ranked: Vec<(usize, Option<f64>)> = match similar_to {
        Some(anchor) => map
            .nearest(anchor, map.points().len())
            .into_iter()
            .map(|(i, d)| (i, Some(d)))
            .collect(),
        None if !targets.is_empty() => map
            .search_character(targets)
            .into_iter()
            .map(|(i, d)| (i, Some(d)))
            .collect(),
        None => (0..map.points().len()).map(|i| (i, None)).collect(),
    };
    match group {
        Some(group) => ranked
            .into_iter()
            .filter(|(i, _)| map.clusters().get(*i) == Some(&group))
            .collect(),
        None => ranked,
    }
}
