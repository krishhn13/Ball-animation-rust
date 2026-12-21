/// In-crate ports. Live storage stays in the apps.
pub trait ArenaRepository {
    fn load_config(&self) -> Option<String>;
    fn persist_config(&self, json: &str);
}

pub trait BenchmarkRepository {
    fn load_history(&self) -> Option<String>;
    fn persist_history(&self, json: &str);
}
