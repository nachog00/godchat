use std::sync::Arc;

use godchat_core::ports::{ProjectManager, TaskManager};

pub struct Ctx {
    pub projects: Arc<dyn ProjectManager>,
    pub tasks: Arc<dyn TaskManager>,
}
