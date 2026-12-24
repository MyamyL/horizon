//! The `client_local_hurt` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The local player's health dropped through a `SetHealth` packet and its hurt
    /// flash would start (`LocalPlayer.hurtTo`): `hurt_time` and `hurt_animation_time`
    /// start at 10 and drive the red model overlay and the hurt tilt (`Player.animateHurt`).
    /// Zero either (a negative value counts as 0), or set `suppress` to true to clear
    /// both and skip the hurt animation entirely; the damage cooldown and remembered
    /// damage still follow the drop. Does not fire for healing or server-broadcast
    /// `client_living_hurt` notices. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        cancellable = false,
        neoforge = "none (vanilla LocalPlayer.hurtTo / Player.animateHurt)",
        target = "horizon_client::game::native_hooks::client_living_hurt::Game<'_>::native_client_local_hurt"
    )]
    fn client_local_hurt(hurt_time: &mut i32, hurt_animation_time: &mut i32, suppress: &mut bool);
}
