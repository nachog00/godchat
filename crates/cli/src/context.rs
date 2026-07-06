use godchat_core::ports::{ProjectManager, TaskManager};

pub struct Ctx<'a> {
    pub projects: &'a dyn ProjectManager,
    pub tasks: &'a dyn TaskManager,
}
