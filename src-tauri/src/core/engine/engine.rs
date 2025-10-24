use crate::core::models::Metadata;

pub trait AudioEngine: Send + Sync {
    fn play(&mut self, path: &str) -> Result<(), String>;
    fn pause(&mut self) -> Result<(), String>;
    fn stop(&mut self) -> Result<(), String>;
}
