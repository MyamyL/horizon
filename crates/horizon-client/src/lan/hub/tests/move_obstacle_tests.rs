//! horizon-rust/horizon#20683: a guest's move collides with what vanilla's server replays it
//! against in `handlePlayerPositionChange`, beyond the blocks: the entities that
//! `canBeCollidedWith` a player and the world border's walls.
use super::*;
use crate::lan::pullback::Cause;
use horizon_core::geometry::{Aabb, Vec3};

/// A stone floor with its top at y 5, over x and z 10 to 30.
fn floor(fixture: &crate::test_fixtures::Vanilla) -> World {
    let assets = &fixture.assets;
    let mut scene = World::test_scene(assets, &fixture.render, 2).unwrap();
    let stone = assets.registry.default_state("minecraft:stone").unwrap();
    for x in 10..=30 {
        for z in 10..=30 {
            scene.set(x, 4, z, stone).unwrap();
        }
    }
    scene
}

/// [`Hub::collide`] for the guest standing at (20.5, 5, 20.5) and moving to `to`.
fn collide(
    fixture: &crate::test_fixtures::Vanilla,
    colliders: &[Aabb],
    border: &crate::worldborder::WorldBorder,
    to: [f64; 3],
) -> (bool, Option<Cause>) {
    let (wrongly, refused, _) = replay(fixture, colliders, border, [20.5, 5.0, 20.5], to);
    (wrongly, refused)
}

/// [`Hub::collide`] for the guest at `from` (on the ground there when its feet are at y 5)
/// moving to `to`.
fn replay(
    fixture: &crate::test_fixtures::Vanilla,
    colliders: &[Aabb],
    border: &crate::worldborder::WorldBorder,
    from: [f64; 3],
    to: [f64; 3],
) -> (bool, Option<Cause>, super::super::move_collision::MoveHit) {
    let mut world = floor(fixture);
    let (mut hub, _rx) = hub_with_a_guest();
    hub.entity_colliders = colliders.to_vec();
    hub.guests.update(0, |g| {
        (g.position, g.on_ground) = (from, from[1] == 5.0);
    });
    let mut next_entity = 2;
    let ctx = TickCtx {
        sea_level: 63,
        world: &mut world,
        entities: &[],
        next_entity: &mut next_entity,
        spawn: [20.5, 5.0, 20.5],
        spawn_angle: [0.0; 2],
        spawn_dimension: "minecraft:overworld",
        difficulty: 2,
        difficulty_locked: false,
        clock_rate: 1.0,
        tick_rate: 20.0,
        tick_frozen: false,
        tick_steps: Default::default(),
        collision: Some(&fixture.collision),
        border,
        streaming: None,
    };
    hub.collide(0, to, &ctx)
}

#[test]
#[ignore = "daily"]
fn a_guest_walking_into_a_shulker_is_sent_back() {
    let Some(fixture) = crate::test_fixtures::vanilla() else {
        return;
    };
    let border = crate::worldborder::WorldBorder::default();
    // A shulker on the floor east of the guest, its west face at x 21.5.
    let shulker = Aabb::new(Vec3::new(21.5, 5.0, 20.0), Vec3::new(22.5, 6.0, 21.0));
    // The body (0.6 wide) stops 0.1 short of x 21.3: within moved wrongly's 0.25, but the
    // target's box enters the shulker the old box was clear of.
    let into = [21.3, 5.0, 20.5];
    assert_eq!(collide(fixture, &[], &border, into), (false, None));
    assert_eq!(
        collide(fixture, &[shulker], &border, into),
        (false, Some(Cause::Entity))
    );
    // Through it: the replayed move stops at the shulker, far from the target.
    let through = [22.9, 5.0, 20.5];
    assert_eq!(
        collide(fixture, &[shulker], &border, through),
        (true, Some(Cause::MovedWrongly))
    );
}

#[test]
#[ignore = "daily"]
fn a_guest_walking_through_the_world_border_is_sent_back() {
    let Some(fixture) = crate::test_fixtures::vanilla() else {
        return;
    };
    let open = crate::worldborder::WorldBorder::default();
    // x from 1 to 21: the guest's body ends 0.2 short of the border's east wall.
    let mut border = crate::worldborder::WorldBorder::default();
    border.set_center([11.0, 20.0]);
    border.set_size(20.0);
    let out = [21.5, 5.0, 20.5];
    assert_eq!(collide(fixture, &[], &open, out), (false, None));
    // The replayed move stops at the wall, 0.8 from the target.
    assert_eq!(
        collide(fixture, &[], &border, out),
        (true, Some(Cause::MovedWrongly))
    );
}

/// `Entity.move`'s vertical flags of the server's move of a report (`handleMovePlayer`'s
/// `player.move`): stopped on y going down is a collision from below, going up only a
/// collision; a move the blocks leave alone is neither. A move without a y part sets none of
/// the two: a server's player is not local-authoritative, so they stay as they were.
#[test]
#[ignore = "daily"]
fn the_servers_move_of_a_report_keeps_its_vertical_collision() {
    let Some(fixture) = crate::test_fixtures::vanilla() else {
        return;
    };
    let border = crate::worldborder::WorldBorder::default();
    let flags = |colliders: &[Aabb], from, to| {
        let (_, _, hit) = replay(fixture, colliders, &border, from, to);
        hit.vertical.map(|v| (v.collision, v.below))
    };
    // From half a block over the floor to 0.1 into it: the floor stops it at y 5.
    assert_eq!(
        flags(&[], [20.5, 5.5, 20.5], [20.5, 4.9, 20.5]),
        Some((true, true))
    );
    // Down onto the floor exactly, as a client sends a landing: nothing stops it.
    assert_eq!(
        flags(&[], [20.5, 5.5, 20.5], [20.5, 5.0, 20.5]),
        Some((false, false))
    );
    // Up into a box over the head (1.8 tall, at y 7.2): stopped, not from below.
    let ceiling = Aabb::new(Vec3::new(20.0, 7.2, 20.0), Vec3::new(21.0, 8.2, 21.0));
    assert_eq!(
        flags(&[ceiling], [20.5, 5.0, 20.5], [20.5, 5.6, 20.5]),
        Some((true, false))
    );
    // A level walk on the floor: the vertical pair is left alone.
    assert_eq!(flags(&[], [20.5, 5.0, 20.5], [20.6, 5.0, 20.5]), None);
}

/// `Entity.move`'s `horizontalCollision` of the server's move of a report, which a refused
/// report keeps: a walk into a box east of the body is stopped on x, one along it is not.
#[test]
#[ignore = "daily"]
fn the_servers_move_of_a_report_keeps_its_horizontal_collision() {
    let Some(fixture) = crate::test_fixtures::vanilla() else {
        return;
    };
    let border = crate::worldborder::WorldBorder::default();
    // A box from x 21 on: the body (0.6 wide) stops at x 20.7.
    let wall = Aabb::new(Vec3::new(21.0, 5.0, 20.0), Vec3::new(22.0, 7.0, 21.0));
    let hit = |to| replay(fixture, &[wall], &border, [20.5, 5.0, 20.5], to).2;
    let into = hit([20.9, 5.0, 20.5]);
    assert!(into.horizontal, "the box stops the walk east");
    assert_eq!(into.vertical, None, "a level walk sets no vertical flag");
    assert!(!hit([20.5, 5.0, 20.7]).horizontal, "a walk south passes it");
}
