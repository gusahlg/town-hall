//! This file is responsible for decoding the output from the decision-making neural network.

use std::cmp::Ordering;

use crate::{
    ACTION_OUTPUT_COUNT, entity::Action, CONSERVE_OUTPUT, Entity, GIVE_OUTPUT_START, KNOWN_PERSON_COUNT,
    KnownPeoplePool, PREDICT_OUTPUT_START, give_output, predict_output,
};

pub(crate) fn decode_action(
    population: &[Entity],
    known_people: &KnownPeoplePool,
    entity: usize,
    logits: &[f32],
) -> Action {
    debug_assert_eq!(logits.len(), ACTION_OUTPUT_COUNT);
    let mut best_output = CONSERVE_OUTPUT;
    let mut best = finite_logit(logits[CONSERVE_OUTPUT]);
    let mut second = f32::NEG_INFINITY;

    let mut consider = |output: usize| {
        let value = finite_logit(logits[output]);
        match value.total_cmp(&best) {
            Ordering::Greater => {
                second = best;
                best = value;
                best_output = output;
            }
            _ if value.total_cmp(&second) == Ordering::Greater => second = value,
            _ => {}
        }
    };
    for slot in 0..KNOWN_PERSON_COUNT {
        if known_people.is_active(entity, slot) {
            consider(predict_output(slot));
            consider(give_output(slot));
        }
    }

    if best_output == CONSERVE_OUTPUT {
        return Action::DoNothing;
    }
    let margin = if second.is_finite() {
        (best - second).max(0.0)
    } else {
        f32::INFINITY
    };
    let confidence = if margin.is_infinite() {
        1.0
    } else {
        -(-margin).exp_m1()
    };
    let available = population[entity].money();
    let amount = ((available as f64) * confidence as f64).floor() as u64;

    if best_output < GIVE_OUTPUT_START {
        let slot = best_output - PREDICT_OUTPUT_START;
        Action::Predict {
            amount,
            target: known_people.occupant(entity, slot).unwrap(),
        }
    } else {
        let slot = best_output - GIVE_OUTPUT_START;
        Action::Give {
            amount,
            target: known_people.occupant(entity, slot).unwrap(),
        }
    }
}

#[inline]
fn finite_logit(value: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        f32::NEG_INFINITY
    }
}
