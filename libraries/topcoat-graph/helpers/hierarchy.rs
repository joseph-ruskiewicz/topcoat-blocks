//! Weighted trees shared by treemaps and sunbursts.
#[derive(Clone, Debug)]
pub struct TreeNode {
    pub name: String,
    pub value: f64,
    pub children: Vec<TreeNode>,
    pub color: Option<String>,
}

impl TreeNode {
    pub fn leaf(name: impl Into<String>, value: f64) -> Self {
        Self {
            name: name.into(),
            value,
            children: Vec::new(),
            color: None,
        }
    }
    pub fn branch(name: impl Into<String>, children: Vec<Self>) -> Self {
        Self {
            children,
            ..Self::leaf(name, 0.)
        }
    }
    pub fn color(mut self, css: impl Into<String>) -> Self {
        self.color = Some(css.into());
        self
    }
    /// Recompute totals from positive finite leaves, dropping empty branches.
    fn measure(mut self) -> Option<Self> {
        if !self.children.is_empty() {
            self.children = measured(self.children);
            self.value = self.children.iter().map(|n| n.value).sum();
        }
        (self.value.is_finite() && self.value > 0.).then_some(self)
    }
    pub fn depth(&self) -> usize {
        1 + self.children.iter().map(Self::depth).max().unwrap_or(0)
    }
}

pub fn measured(nodes: Vec<TreeNode>) -> Vec<TreeNode> {
    nodes.into_iter().filter_map(TreeNode::measure).collect()
}
