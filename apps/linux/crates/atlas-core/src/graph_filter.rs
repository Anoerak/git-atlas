// Port of graph-filter.swift.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BranchFilter {
    #[default]
    All,
    Only(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphFilter {
    pub branches: BranchFilter,
    pub remotes: bool,
    pub tags: bool,
    pub stashes: bool,
    // Follow only the first parent of each merge, which hides what was merged in.
    pub first_parent: bool,
}

impl Default for GraphFilter {
    fn default() -> Self {
        Self { branches: BranchFilter::All, remotes: true, tags: true, stashes: true, first_parent: false }
    }
}
