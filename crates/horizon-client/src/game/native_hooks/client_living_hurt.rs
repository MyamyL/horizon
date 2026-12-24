use super::*;
use crate::game::commands::Target;
use horizon_protocol::packets::play::DamageEvent;

impl Game<'_> {
    pub(in crate::game) fn observe_client_living_hurt(&mut self, packet: &DamageEvent) {
        if !mod_api::__private::listened(mod_api::HookId::ClientLivingHurt) {
            return;
        }
        let (Some(epoch), Ok(id)) = (self.native_lifecycle.epoch(), u32::try_from(packet.id))
        else {
            return;
        };
        let entity = EntityRef::new(epoch, id);
        let is_living_victim = matches!(
            self.native_client_entity_target(entity),
            Some(Target::Player | Target::Mob(_) | Target::Stand(_) | Target::Dragon(_))
        ) || self
            .native_client_tracked(entity)
            .is_some_and(|(kind, _)| kind == "minecraft:player");
        if !is_living_victim {
            return;
        }
        let resolve = |id: i32| self.entity(u32::try_from(id).ok()?);
        let causing_entity = packet.cause.and_then(resolve);
        let direct_entity = packet.direct.and_then(resolve);
        self.native_client_living_hurt(entity, causing_entity, direct_entity);
    }

    pub(in crate::game) fn native_client_living_hurt(
        &mut self,
        entity: EntityRef,
        causing_entity: Option<EntityRef>,
        direct_entity: Option<EntityRef>,
    ) {
        self.fire_client_living_hurt(entity, causing_entity, direct_entity);
    }

    /// `client_local_hurt`: the local player's health dropped and `LocalPlayer.hurtTo`
    /// would start its hurt flash with `hurt_time` and `hurt_animation_time` (both 10).
    /// Listeners may zero them or set `suppress` to clear both.
    pub(in crate::game) fn native_client_local_hurt(
        &mut self,
        call: mod_api::__private::ClientLocalHurtCall<'_>,
    ) {
        self.fire_client_local_hurt(call);
    }

    /// Fire `client_local_hurt` for a local health drop about to start its flash.
    pub(in crate::game) fn observe_client_local_hurt(
        &mut self,
        hurt_time: &mut i32,
        hurt_animation_time: &mut i32,
        suppress: &mut bool,
    ) {
        if !mod_api::__private::listened(mod_api::HookId::ClientLocalHurt) {
            return;
        }
        self.native_client_local_hurt(mod_api::__private::ClientLocalHurtCall {
            hurt_time,
            hurt_animation_time,
            suppress,
        });
    }
}
