//! The `player_death_message` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `player_death_message` is asked for the message of a server player's death
    /// (`ServerPlayer.die`), once the message is built and only when it would be sent
    /// (`show_death_messages` on). `entity` is the dying player's entity id; `source` and `weapon`
    /// are the killing blow, as `living_death` has them. `message` holds the text the chat and the
    /// player's death screen get: replace it, or set it to `None` to say nothing, which leaves the
    /// death screen's message empty. Every mod is asked in order. Server and host.
    #[hook(
        side = "server",
        contract = "collect",
        out = "message",
        neoforge = "none (NeoForge has no such event; Bukkit's PlayerDeathEvent.deathMessage)"
    )]
    fn player_death_message();
}
