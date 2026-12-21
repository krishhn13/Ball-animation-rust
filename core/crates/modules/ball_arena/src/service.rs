use crate::config::ArenaConfig;

pub fn persistable_config(config: &ArenaConfig) -> String {
    config.to_stored()
}
