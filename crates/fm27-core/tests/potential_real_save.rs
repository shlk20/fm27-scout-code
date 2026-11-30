//! Real-save check for the PA attribute projection.
//!
//! ```text
//! FM27_TEST_SAVE="/path/to/save.fm" cargo test --release -p fm27-core \
//!   --test potential_real_save -- --ignored --nocapture
//! ```

use fm27_core::parse_save;
use fm27_core::potential::project_attributes;

#[test]
#[ignore = "requires a real FM27 save and FM27_TEST_SAVE"]
fn projects_every_player_to_their_stored_pa() {
    let path = std::env::var("FM27_TEST_SAVE").expect("set FM27_TEST_SAVE");
    let parsed = parse_save(&path).expect("parse save");

    let mut projected = 0usize;
    let mut unreachable = 0usize;
    let mut errors = Vec::new();
    for player in &parsed.players {
        let Some(pa) = player.pa.filter(|pa| *pa > 0) else {
            continue;
        };
        if player.ca == 0 || player.natural_positions.is_empty() {
            continue;
        }
        let Some(projection) = project_attributes(
            &player.raw_attributes,
            &player.positions,
            player.raw_left_foot,
            player.raw_right_foot,
            player.ca,
            pa as u16,
            None,
        ) else {
            continue;
        };
        projected += 1;
        if !projection.reachable {
            unreachable += 1;
        }
        errors.push(i32::from(projection.projected_rca) - i32::from(pa as u16));
        assert!(
            projection
                .attributes
                .values
                .iter()
                .all(|value| *value <= 100),
            "{}: projected attribute above the 100 cap",
            player.name.as_deref().unwrap_or("?")
        );
    }

    assert!(projected > 0, "no players could be projected");
    let count = errors.len() as f64;
    let mae = errors.iter().map(|value| value.abs() as f64).sum::<f64>() / count;
    let max = errors.iter().map(|value| value.abs()).max().unwrap_or(0);
    println!("projected {projected} players; unreachable={unreachable}; MAE={mae:.2}; max={max}");
    assert_eq!(unreachable, 0, "some players could not reach their PA");
    assert!(max <= 3, "projected RCA missed PA by {max} CA points");
}
