#[derive(Debug, Clone)]
pub struct Insight {
    pub id: i64,
    pub content: String,
    pub links: Vec<InsightLink>,
}

#[derive(Debug, Clone)]
pub struct InsightLink {
    pub target_kind: LinkTarget,
    pub target_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkTarget {
    Project,
    Task,
    Insight,
    Topic,
}
