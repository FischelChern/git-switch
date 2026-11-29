//! 提交图的泳道布局。**纯计算，无 IO**，可完全单测。
//!
//! 输入是按显示顺序排好的提交（新 → 旧）及其父提交 id，输出：
//! - 每个提交所在的泳道；
//! - 需要绘制的边（子提交 → 父提交，每条父子关系只出现一次，UI 据此画直线或曲线）。
//!
//! 布局规则（与 `ui/app.js` 的 `buildGraph` 保持一致）：
//! - 主干 = 最新提交（HEAD）的第一父链，永远占用泳道 0；
//! - 侧分支从泳道 1 起分配；分支线在自己的泳道垂直延伸，
//!   在最后一个提交的行内以短弯并入父泳道，泳道随即释放、下一行起可复用；
//! - 第一父提交没人等待时沿用本行泳道；其余父提交新开泳道（或复用已在等待的泳道）。

/// 一个提交节点的最小信息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitNode {
    /// 提交 id。
    pub id: String,
    /// 父提交 id，顺序即 first-parent 优先。
    pub parents: Vec<String>,
}

impl CommitNode {
    /// 新建节点。
    pub fn new(id: impl Into<String>, parents: Vec<String>) -> Self {
        Self {
            id: id.into(),
            parents,
        }
    }
}

/// 一行的布局结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphRow {
    /// 该提交占用的泳道。
    pub lane: usize,
    /// 父提交所在的泳道，顺序对应 [`CommitNode::parents`]。
    pub parent_lanes: Vec<usize>,
}

/// 一条需要绘制的边：子提交到父提交，**每条父子关系只出现一次**。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphEdge {
    /// 子提交所在行（显示顺序，0 = 最新）。
    pub child_row: usize,
    /// 子提交所在泳道。
    pub child_lane: usize,
    /// 父提交所在行（一定大于 `child_row`；缺失的父提交不产生边）。
    pub parent_row: usize,
    /// 父提交所在泳道。
    pub parent_lane: usize,
    /// 是否第一父提交边（决定画线形态：跨泳道时分支线沿子泳道垂直延伸）。
    pub first_parent: bool,
    /// 这条边用哪个泳道的颜色：第一父提交沿子泳道，合并进来的父提交沿父泳道。
    pub color_slot: usize,
}

/// 布局结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphLayout {
    /// 逐行结果，与输入等长。
    pub rows: Vec<GraphRow>,
    /// 需要绘制的泳道总数。
    pub lane_count: usize,
    /// 需要绘制的边。
    pub edges: Vec<GraphEdge>,
    /// 每条泳道的颜色序号（按分支创建顺序分配，UI 取 `palette[slot % len]`）。
    pub lane_colors: Vec<usize>,
}

/// 计算泳道布局。
pub fn layout(commits: &[CommitNode]) -> GraphLayout {
    // lanes[i] = 该泳道正在等待的提交 id
    let mut lanes: Vec<Option<String>> = Vec::new();
    // 泳道保留：侧分支汇入其它泳道后，回收曲线还要经过这条道，
    // 保留到父提交那一行（reserved_until = 父提交行号），期间禁止复用
    let mut reserved_until: Vec<usize> = Vec::new();
    let mut reserved_for: Vec<Option<String>> = Vec::new();
    let mut rows = Vec::with_capacity(commits.len());
    // 边先按 (子行, 泳道序号, 第几个父提交) 记录，父行号最后统一解析
    let mut pending: Vec<(usize, usize, usize, String)> = Vec::new();
    // 泳道颜色序号（setup 分配）
    let mut lane_colors: Vec<usize> = Vec::new();
    let mut color_seq: usize = 0;
    // hash -> 泳道；以及「作为第一父提交出现」的次数（>1 说明是分叉点）
    let mut lane_of: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut first_child_count: std::collections::HashMap<&str, usize> =
        std::collections::HashMap::new();
    for commit in commits {
        if let Some(p) = commit.parents.first() {
            *first_child_count.entry(p.as_str()).or_insert(0) += 1;
        }
    }

    // 主干 = 最新提交（HEAD）的第一父链，永远占用泳道 0；
    // 其余提交（侧分支、合并进来的远端链）从泳道 1 起分配。
    // 否则主干在公共祖先处会「换道」，图上的主线会扭来扭去。
    let by_id: std::collections::HashMap<&str, &CommitNode> =
        commits.iter().map(|c| (c.id.as_str(), c)).collect();
    let mut main_chain: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut cursor = commits.first().map(|c| c.id.as_str());
    while let Some(id) = cursor {
        if !main_chain.insert(id) {
            break; // 环路保护
        }
        cursor = by_id
            .get(id)
            .and_then(|c| c.parents.first())
            .map(|p| p.as_str());
    }

    for (i, commit) in commits.iter().enumerate() {
        // 等待本提交的保留泳道，从这一行起解除保留
        for slot in reserved_until.iter_mut().zip(reserved_for.iter_mut()) {
            let (until, waiting) = slot;
            if waiting.as_deref() == Some(commit.id.as_str()) {
                *until = i;
                *waiting = None;
            }
        }

        // 主干提交固定泳道 0；其余提交走「等待泳道 → 空闲泳道（≥1）→ 新增」
        let lane = if main_chain.contains(commit.id.as_str()) {
            if lanes.is_empty() {
                // 主干槽位（泳道 0，颜色 0）
                lanes.push(None);
                reserved_until.push(0);
                reserved_for.push(None);
                lane_colors.push(color_seq);
                color_seq += 1;
            }
            0
        } else {
            match lanes
                .iter()
                .position(|l| l.as_deref() == Some(commit.id.as_str()))
            {
                Some(l) => l,
                None => {
                    // 分支尖：父提交是分叉点时避开父提交的泳道
                    let avoid = commit
                        .parents
                        .first()
                        .filter(|p| first_child_count.get(p.as_str()).copied().unwrap_or(0) > 1)
                        .and_then(|p| lane_of.get(p.as_str()).copied());
                    let free = (1..lanes.len())
                        .find(|&l| Some(l) != avoid && lanes[l].is_none() && reserved_until[l] < i);
                    match free {
                        Some(l) => l,
                        None => {
                            lanes.push(None);
                            reserved_until.push(0);
                            reserved_for.push(None);
                            lane_colors.push(color_seq);
                            color_seq += 1;
                            lanes.len() - 1
                        }
                    }
                }
            }
        };
        lane_of.insert(commit.id.as_str(), lane);

        // 其他等待同一提交的泳道在此收束
        for (j, slot) in lanes.iter_mut().enumerate() {
            if j != lane && slot.as_deref() == Some(commit.id.as_str()) {
                *slot = None;
            }
        }

        // 记录父提交的泳道与边
        let mut parent_lanes = Vec::with_capacity(commit.parents.len());
        for (nth, parent) in commit.parents.iter().enumerate() {
            let existing = lanes
                .iter()
                .position(|l| l.as_deref() == Some(parent.as_str()));
            let pl = match existing {
                Some(p) => p,
                // 该父提交属于主干：一律指向泳道 0（主干槽位由主干提交自行维护）
                None if main_chain.contains(parent.as_str()) => 0,
                None if nth == 0 => {
                    // 第一父提交还没人等待：沿本泳道延续
                    lanes[lane] = Some(parent.clone());
                    lane
                }
                None => {
                    // 合并进来的父提交：没有泳道就新开一条
                    let free =
                        (0..lanes.len()).find(|&l| lanes[l].is_none() && reserved_until[l] < i);
                    let p = free.unwrap_or_else(|| {
                        lanes.push(None);
                        reserved_until.push(0);
                        reserved_for.push(None);
                        lane_colors.push(color_seq);
                        color_seq += 1;
                        lanes.len() - 1
                    });
                    lanes[p] = Some(parent.clone());
                    p
                }
            };
            parent_lanes.push(pl);
            pending.push((i, nth, lane, parent.clone()));
        }

        // 侧分支线在子提交行并入父泳道（短弯，不垂直到父提交），
        // 泳道随即释放，下一行起可复用
        match commit.parents.first().zip(parent_lanes.first()) {
            Some((_, &fl)) if fl != lane => {
                lanes[lane] = None;
                reserved_until[lane] = i;
                reserved_for[lane] = None;
            }
            Some((first, _)) => lanes[lane] = Some(first.clone()),
            None => lanes[lane] = None,
        }

        // 收掉尾部空泳道，保持图上不出现空列（保留期内的除外）
        rows.push(GraphRow { lane, parent_lanes });
    }

    // 父提交一定在更老的行；缺失（浅克隆等）则这条边不产生
    let row_of: std::collections::HashMap<&str, usize> = commits
        .iter()
        .enumerate()
        .map(|(i, c)| (c.id.as_str(), i))
        .collect();
    let edges: Vec<GraphEdge> = pending
        .into_iter()
        .filter_map(|(child_row, nth, child_lane, parent)| {
            let parent_row = *row_of.get(parent.as_str())?;
            let parent_lane = *rows.get(child_row)?.parent_lanes.get(nth)?;
            let color_slot = if nth == 0 { child_lane } else { parent_lane };
            Some(GraphEdge {
                child_row,
                child_lane,
                parent_row,
                parent_lane,
                first_parent: nth == 0,
                color_slot,
            })
        })
        .collect();

    let lane_count = rows
        .iter()
        .map(|r| r.lane + 1)
        .chain(
            edges
                .iter()
                .flat_map(|e| [e.child_lane + 1, e.parent_lane + 1]),
        )
        .max()
        .unwrap_or(1)
        .max(1);

    GraphLayout {
        rows,
        lane_count,
        edges,
        lane_colors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(id: &str, parents: &[&str]) -> CommitNode {
        CommitNode::new(id, parents.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn linear_history_stays_in_one_lane() {
        let commits = vec![n("c", &["b"]), n("b", &["a"]), n("a", &[])];
        let g = layout(&commits);
        assert_eq!(g.lane_count, 1);
        assert!(g.rows.iter().all(|r| r.lane == 0));
        assert!(g.edges.iter().all(|e| e.child_lane == e.parent_lane));
    }

    #[test]
    fn root_commit_releases_the_lane() {
        let commits = vec![n("b", &["a"]), n("a", &[])];
        let g = layout(&commits);
        assert_eq!(g.lane_count, 1);
        assert_eq!(g.edges.len(), 1);
        assert_eq!(g.edges[0].parent_row, 1);
    }

    #[test]
    fn side_branch_gets_its_own_lane_and_merges_back() {
        // 显示顺序：m 合并了 B；A、B 都基于 base
        let commits = vec![
            n("m", &["A", "B"]),
            n("A", &["base"]),
            n("B", &["base"]),
            n("base", &[]),
        ];
        let g = layout(&commits);
        assert_eq!(g.rows[0].lane, 0, "合并提交在主泳道");
        assert_eq!(g.rows[0].parent_lanes, vec![0, 1], "第二个父提交占新泳道");
        assert_eq!(g.rows[1].lane, 0);
        assert_eq!(g.rows[2].lane, 1);
        assert_eq!(g.rows[3].lane, 0);
        assert_eq!(g.lane_count, 2);
        // B → base 的回收边存在且跨泳道
        let back = g
            .edges
            .iter()
            .find(|e| e.child_row == 2)
            .expect("B 的父子边应存在");
        assert_eq!(back.parent_lane, 0);
        assert_eq!(back.parent_row, 3);
        assert_ne!(
            back.child_lane, back.parent_lane,
            "回收边应跨泳道（画曲线）"
        );
    }

    #[test]
    fn octopus_merge_allocates_extra_lanes() {
        let commits = vec![
            n("m", &["a", "b", "c"]),
            n("a", &["base"]),
            n("b", &["base"]),
            n("c", &["base"]),
            n("base", &[]),
        ];
        let g = layout(&commits);
        assert_eq!(g.rows[0].parent_lanes.len(), 3);
        assert_eq!(g.lane_count, 3);
    }

    #[test]
    fn lane_is_reused_when_parent_already_pending() {
        // B 已经在泳道 1 等待 base，A 的父也是 base，应复用而不是再开一条
        let commits = vec![
            n("m", &["A", "B"]),
            n("B", &["base"]),
            n("A", &["base"]),
            n("base", &[]),
        ];
        let g = layout(&commits);
        let used_lanes: std::collections::HashSet<usize> = g.rows.iter().map(|r| r.lane).collect();
        assert!(used_lanes.len() <= 2, "不应凭空多出泳道：{used_lanes:?}");
    }

    #[test]
    fn main_chain_stays_on_lane_zero_across_common_ancestor() {
        // 回归（真实仓库 lz-iot-pro 形状）：侧分支与主干共享公共祖先时，
        // 主干不得在公共祖先处「换道」——HEAD 第一父链永远在泳道 0。
        // 显示顺序：t1(HEAD) → m(合并) → side(远端链尖端) → c1(主干) → ca(公共祖先)
        let commits = vec![
            n("t1", &["m"]),
            n("m", &["c1", "side"]), // 主干上的合并提交
            n("side", &["ca"]),      // 远端分支尖端，父提交是公共祖先
            n("c1", &["ca"]),        // 主干
            n("ca", &[]),
        ];
        let g = layout(&commits);
        assert_eq!(g.rows[0].lane, 0);
        assert_eq!(g.rows[1].lane, 0, "合并提交在主干泳道 0");
        assert_eq!(g.rows[3].lane, 0, "主干 c1 不得换道");
        assert_eq!(g.rows[4].lane, 0, "公共祖先在主干泳道 0");
        assert_eq!(g.rows[2].lane, 1, "远端链走侧泳道");
        // 侧链汇回公共祖先的曲线存在
        let back = g.edges.iter().find(|e| e.child_row == 2).expect("侧链边");
        assert_eq!((back.child_lane, back.parent_lane), (1, 0));
        // 主干第一父边不得换道：m→c1、c1→ca 都在泳道 0 内直线延续
        assert_eq!(g.rows[1].parent_lanes[0], 0, "m 的第一父 c1 在主干泳道");
        assert_eq!(g.rows[3].parent_lanes[0], 0, "c1 的第一父 ca 在主干泳道");
    }

    #[test]
    fn merge_commit_on_main_keeps_second_parent_on_side_lane() {
        // 回归：合并提交恰好是侧链尖端时，它仍应留在主干泳道 0，
        // 第二父提交拿侧泳道，而不是主次颠倒
        let commits = vec![
            n("m", &["s1", "x"]), // HEAD：合并提交（第一父在侧链上）
            n("s1", &["base"]),
            n("x", &["base"]), // 被合并进来的另一条链
            n("base", &[]),
        ];
        let g = layout(&commits);
        assert_eq!(g.rows[0].lane, 0, "合并提交固定主干泳道");
        assert_eq!(g.rows[1].lane, 0, "第一父链是主干");
        assert_eq!(g.rows[2].lane, 1, "第二父提交走侧泳道");
        assert_eq!(g.rows[3].lane, 0);
    }

    #[test]
    fn branch_lane_reused_after_its_line_joins_trunk() {
        // 分支线在自己的最后一个提交处以短弯并入主干，泳道随即释放：
        // 未合并分支 U2 可以复用已合并分支 B 让出的泳道（GitLens 同款紧凑布局）。
        // 两者的区分靠画法：B 的线以短弯并入主干，U2 的线独立向下延伸。
        let commits = vec![
            n("m", &["base", "B"]), // 合并提交
            n("B", &["base"]),      // 已合并分支的提交
            n("U2", &["U1"]),       // 未合并分支（两个提交）
            n("U1", &["base"]),
            n("base", &[]),
        ];
        let g = layout(&commits);
        assert_eq!(g.rows[1].lane, 1, "已合并分支 B 占泳道 1");
        assert_eq!(g.rows[2].lane, 1, "B 的线已并入主干，泳道 1 可复用");
        assert_eq!(g.rows[3].lane, 1);
        // B 的回收边指向主干泳道
        let back = g
            .edges
            .iter()
            .find(|e| e.child_row == 1)
            .expect("B 的回收边应存在");
        assert_eq!((back.child_lane, back.parent_lane), (1, 0));
        assert_eq!(g.lane_count, 2);
    }

    #[test]
    fn freed_lane_is_reusable_after_merge_point() {
        // 回收边走完之后泳道可以复用：base 之后的分支应拿回泳道 1
        let commits = vec![
            n("m", &["base", "B"]),
            n("B", &["base"]),
            n("base", &[]),
            n("X", &["base"]), // 分叉自 base，此时泳道 1 已过保留期
        ];
        let g = layout(&commits);
        assert_eq!(g.rows[3].lane, 1, "保留期结束后泳道应被复用");
        assert_eq!(g.lane_count, 2);
    }

    #[test]
    fn empty_input_yields_single_lane() {
        let g = layout(&[]);
        assert_eq!(g.lane_count, 1);
        assert!(g.rows.is_empty());
        assert!(g.edges.is_empty());
    }

    #[test]
    fn row_count_matches_input() {
        let commits = vec![n("c", &["b"]), n("b", &["a"]), n("a", &[])];
        assert_eq!(layout(&commits).rows.len(), 3);
    }

    #[test]
    fn lane_indices_are_within_lane_count() {
        let commits = vec![
            n("m", &["A", "B"]),
            n("A", &["base"]),
            n("B", &["base"]),
            n("base", &[]),
        ];
        let g = layout(&commits);
        for row in &g.rows {
            assert!(row.lane < g.lane_count);
            for p in &row.parent_lanes {
                assert!(*p < g.lane_count, "父泳道越界：{p}");
            }
        }
        for e in &g.edges {
            assert!(e.child_lane < g.lane_count && e.parent_lane < g.lane_count);
            assert!(e.child_row < e.parent_row, "父提交一定在更老的行");
        }
    }
}
