//! Projection of visible attributes at a player's potential ability (PA).
//!
//! FM treats CA as the attribute budget. Controlled saves show that after a CA
//! change the game rebalances the CA-weighted attributes with a nearly uniform
//! raw shift over roughly one month, while zero-weight attributes stay stable.
//! This module inverts that rule: it applies one common raw shift to every
//! attribute that carries weight for the player's position and solves the shift
//! so the exact RCA estimator matches the target PA.
//!
//! The result is a conditional equilibrium estimate, not a growth timetable.
//! Age, training, playing time and hidden attributes decide whether and when a
//! player reaches PA. Feet, position familiarity and zero-weight attributes are
//! held constant.
//!
//! On the paired editor-test saves, the uniform shift reproduced the observed
//! month-later attributes with a raw mean absolute error of 0.4–1.3 points
//! (1 raw point is about 0.2 display points). Leadership and bravery move less
//! than the common shift, so a single outlier can be off by about one display
//! point.

use serde::{Deserialize, Serialize};

use crate::ability::{ATTRIBUTE_WEIGHTS, estimate_ca, estimate_positions, position_column};
use crate::model::{Attributes, Positions, attribute_index};

/// Attribute projection at PA, on the internal 1–100 scale.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PotentialProjection {
    /// Position whose weight column drove the projection (e.g. `STC`).
    pub position: String,
    /// CA supplied with the request; the value stored in the save.
    pub current_ca: u16,
    /// RCA implied by the current attributes.
    pub current_rca: u16,
    /// Target PA supplied with the request.
    pub target_ca: u16,
    /// RCA implied by the projected attributes.
    pub projected_rca: u16,
    /// Common raw shift applied to every weighted attribute.
    pub shift: i16,
    /// False when the target is outside the range reachable at the 1–100 caps.
    pub reachable: bool,
    /// Projected raw attributes for every attribute; zero-weight values are unchanged.
    pub attributes: Attributes,
}

/// Project visible attributes to the equilibrium implied by `target_ca`.
///
/// `position` selects the weight column; when omitted, the best current RCA
/// position is used. Returns `None` when no position has enough familiarity.
pub fn project_attributes(
    attributes: &Attributes,
    positions: &Positions,
    left_foot: u8,
    right_foot: u8,
    current_ca: u16,
    target_ca: u16,
    position: Option<&str>,
) -> Option<PotentialProjection> {
    let basis = match position {
        Some(position) => estimate_ca(attributes, positions, left_foot, right_foot, position)?,
        None => estimate_positions(attributes, positions, left_foot, right_foot)?,
    };
    if target_ca == basis.estimated_ca {
        let position = basis.position;
        return Some(PotentialProjection {
            position,
            current_ca,
            current_rca: basis.estimated_ca,
            target_ca,
            projected_rca: basis.estimated_ca,
            shift: 0,
            reachable: true,
            attributes: *attributes,
        });
    }
    let column = position_column(&basis.position)?;
    let weighted: Vec<usize> = ATTRIBUTE_WEIGHTS
        .iter()
        .filter(|(_, weights)| weights[column] > 0.0)
        .filter_map(|(key, _)| attribute_index(key))
        .collect();

    let mut best: Option<(i16, Attributes, u16, i32)> = None;
    let mut minimum_rca: Option<u16> = None;
    let mut maximum_rca: Option<u16> = None;

    // Shifting every weighted attribute by -99..=99 covers the full 1–100
    // range for every attribute, including capped values.
    for shift in -99i16..=99 {
        let mut candidate = *attributes;
        for &index in &weighted {
            candidate.values[index] =
                (i16::from(attributes.values[index]) + shift).clamp(1, 100) as u8;
        }
        let Some(estimate) = estimate_ca(
            &candidate,
            positions,
            left_foot,
            right_foot,
            &basis.position,
        ) else {
            continue;
        };
        let rca = estimate.estimated_ca;
        minimum_rca = Some(minimum_rca.map_or(rca, |value| value.min(rca)));
        maximum_rca = Some(maximum_rca.map_or(rca, |value| value.max(rca)));

        let error = (i32::from(rca) - i32::from(target_ca)).abs();
        let better = match best {
            None => true,
            Some((best_shift, _, best_rca, best_error)) => {
                error < best_error
                    || (error == best_error && (shift.abs(), rca) < (best_shift.abs(), best_rca))
            }
        };
        if better {
            best = Some((shift, candidate, rca, error));
        }
    }

    let (shift, projected, projected_rca, _) = best?;
    let reachable = if target_ca >= basis.estimated_ca {
        maximum_rca.is_some_and(|rca| rca >= target_ca)
    } else {
        minimum_rca.is_some_and(|rca| rca <= target_ca)
    };

    Some(PotentialProjection {
        position: basis.position,
        current_ca,
        current_rca: basis.estimated_ca,
        target_ca,
        projected_rca,
        shift,
        reachable,
        attributes: projected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::POSITION_KEYS;

    fn all(value: u8) -> Attributes {
        Attributes {
            values: [value; 52],
        }
    }

    fn positions(entries: &[(&str, u8)]) -> Positions {
        let mut positions = Positions::default();
        for (name, value) in entries {
            let index = POSITION_KEYS
                .iter()
                .position(|key| *key == *name)
                .expect("position key");
            positions.values[index] = *value;
        }
        positions
    }

    fn value(attributes: &Attributes, key: &str) -> u8 {
        attributes.get(key).expect("attribute")
    }

    #[test]
    fn uniform_shift_reaches_the_target() {
        let projection = project_attributes(
            &all(65),
            &positions(&[("stc", 20)]),
            100,
            50,
            135,
            180,
            Some("STC"),
        )
        .expect("projection");

        assert_eq!(projection.position, "STC");
        assert_eq!(projection.current_rca, 135);
        assert_eq!(projection.current_ca, 135);
        assert_eq!(projection.target_ca, 180);
        assert!(projection.reachable);
        assert!(projection.shift > 0);
        assert!((i32::from(projection.projected_rca) - 180).abs() <= 2);

        // Every weighted attribute receives the same shift; the article's
        // striker column has 32 weighted attributes at all-65.
        for key in ["finishing", "pace", "acceleration", "decisions"] {
            assert_eq!(
                value(&projection.attributes, key),
                (i32::from(value(&all(65), key)) + i32::from(projection.shift)).clamp(1, 100) as u8
            );
        }
        // Zero-weight attributes keep their values.
        for key in ["determination", "flair", "natural_fitness", "aggression"] {
            assert_eq!(value(&projection.attributes, key), 65);
        }
    }

    #[test]
    fn relative_differences_are_preserved() {
        let mut attributes = all(65);
        let finishing = attribute_index("finishing").expect("finishing");
        let pace = attribute_index("pace").expect("pace");
        attributes.values[finishing] = 80;
        attributes.values[pace] = 50;

        let projection = project_attributes(
            &attributes,
            &positions(&[("stc", 20)]),
            100,
            50,
            135,
            180,
            Some("STC"),
        )
        .expect("projection");

        assert_eq!(
            i32::from(value(&projection.attributes, "finishing"))
                - i32::from(value(&projection.attributes, "pace")),
            30
        );
    }

    #[test]
    fn the_attribute_cap_is_respected() {
        let mut attributes = all(65);
        let finishing = attribute_index("finishing").expect("finishing");
        attributes.values[finishing] = 95;

        let projection = project_attributes(
            &attributes,
            &positions(&[("stc", 20)]),
            100,
            50,
            135,
            200,
            Some("STC"),
        )
        .expect("projection");

        assert_eq!(value(&projection.attributes, "finishing"), 100);
        assert!(
            projection
                .attributes
                .values
                .iter()
                .all(|value| (1..=100).contains(value))
        );
        assert!(projection.reachable);
        assert!((i32::from(projection.projected_rca) - 200).abs() <= 2);
    }

    #[test]
    fn downward_projection_uses_a_negative_shift() {
        let projection = project_attributes(
            &all(85),
            &positions(&[("stc", 20)]),
            100,
            50,
            180,
            150,
            Some("STC"),
        )
        .expect("projection");

        assert!(projection.current_rca > 150);
        assert!(projection.shift < 0);
        assert!((i32::from(projection.projected_rca) - 150).abs() <= 2);
    }

    #[test]
    fn goalkeeper_weights_drive_the_shift() {
        let projection =
            project_attributes(&all(65), &positions(&[("gk", 20)]), 100, 50, 135, 170, None)
                .expect("projection");

        assert_eq!(projection.position, "GK");
        assert!(projection.shift > 0);
        assert_eq!(
            value(&projection.attributes, "handling"),
            (i32::from(value(&all(65), "handling")) + i32::from(projection.shift)).clamp(1, 100)
                as u8
        );
        // Outfield attributes carry no weight for a goalkeeper.
        assert_eq!(value(&projection.attributes, "finishing"), 65);
        assert!((i32::from(projection.projected_rca) - 170).abs() <= 2);
    }

    #[test]
    fn an_explicit_position_selects_its_own_column() {
        let both = positions(&[("stc", 20), ("dc", 20)]);
        let striker =
            project_attributes(&all(65), &both, 100, 50, 135, 180, Some("STC")).expect("striker");
        let defender =
            project_attributes(&all(65), &both, 100, 50, 135, 180, Some("DC")).expect("defender");

        assert_eq!(striker.position, "STC");
        assert_eq!(defender.position, "DC");
        assert!((i32::from(striker.projected_rca) - 180).abs() <= 2);
        assert!((i32::from(defender.projected_rca) - 180).abs() <= 2);
    }

    #[test]
    fn no_valid_position_returns_none() {
        assert!(
            project_attributes(&all(65), &Positions::default(), 100, 50, 135, 180, None).is_none()
        );
        assert!(
            project_attributes(
                &all(65),
                &Positions::default(),
                100,
                50,
                135,
                180,
                Some("STC")
            )
            .is_none()
        );
    }

    #[test]
    fn target_equal_to_current_rca_keeps_the_attributes() {
        let projection = project_attributes(
            &all(65),
            &positions(&[("stc", 20)]),
            100,
            50,
            135,
            135,
            Some("STC"),
        )
        .expect("projection");

        assert_eq!(projection.shift, 0);
        assert_eq!(projection.current_rca, projection.projected_rca);
        assert_eq!(projection.attributes.values, all(65).values);
    }
}
