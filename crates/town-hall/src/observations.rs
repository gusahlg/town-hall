//! This file is responsible for giving observations of the world to the neural network.

use std::collections::HashMap;

use crate::{
    ACTION_INPUT_COUNT, BASE_INPUT_COUNT, Entity, EntityId, KNOWN_PERSON_COUNT, KnownPeoplePool,
    World,
};

pub(crate) fn build_action_inputs(
    population: &[Entity],
    entity_indices: &HashMap<EntityId, usize>,
    known_people: &KnownPeoplePool,
    world: &World,
) -> Vec<f32> {
    let mut inputs = vec![0.0; population.len() * ACTION_INPUT_COUNT];
    let world_material = log_normalize(world.total_deposited_material());

    for (entity_index, entity) in population.iter().enumerate() {
        let row = &mut inputs
            [entity_index * ACTION_INPUT_COUNT..(entity_index + 1) * ACTION_INPUT_COUNT];
        row[0] = log_normalize(entity.money() as u128);
        row[1] = log_normalize(entity.inventory().total_units());
        row[2] = world_material;

        for slot in 0..KNOWN_PERSON_COUNT {
            if !known_people.is_active(entity_index, slot) {
                continue;
            }
            let Some(known_id) = known_people.occupant(entity_index, slot) else {
                continue;
            };
            if let Some(&known_index) = entity_indices.get(&known_id) {
                row[BASE_INPUT_COUNT + slot] =
                    log_normalize(population[known_index].money() as u128);
            }
        }
    }
    inputs
}

/// Fixed log normalization keeps a resource value comparable between ticks and
/// maps the full u64 resource range to `[0, 1]`.
fn log_normalize(value: u128) -> f32 {
    let capped = value.min(u64::MAX as u128) as f64;
    (capped.ln_1p() / (u64::MAX as f64).ln_1p()) as f32
}
