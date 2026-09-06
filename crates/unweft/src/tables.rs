use crate::{
    lines::Line,
    model::{PageEvidence, Rect},
};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Cell {
    pub column: usize,
    pub columns: usize,
    pub rows: usize,
    pub lines: Vec<Line>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Table {
    pub rect: Rect,
    pub columns: usize,
    pub rows: Vec<Vec<Cell>>,
    pub claimed: Vec<usize>,
}

pub fn detect(page: &PageEvidence, lines: &[Line]) -> Vec<Table> {
    let mut tables = Vec::new();
    for (rect, rules, grid) in crate::table_rules::regions(page) {
        if let Some(table) = crate::table_grid::detect(page, rect, lines) {
            if !tables.iter().any(|t: &Table| t.claimed.iter().any(|i| table.claimed.contains(i))) {
                tables.push(table);
            }
            continue;
        }
        let mut ids: Vec<usize> = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| {
                !l.rotated
                    && l.rect.left >= rect.left - 2.0
                    && l.rect.right <= rect.right + 2.0
                    && l.baseline > rect.top
                    && l.baseline < rect.bottom
            })
            .map(|(i, _)| i)
            .collect();
        ids.sort_by(|&a, &b| lines[a].baseline.total_cmp(&lines[b].baseline));
        let mut baselines: Vec<Vec<usize>> = Vec::new();
        for &i in &ids {
            if let Some(row) =
                baselines.last_mut().filter(|r| (lines[r[0]].baseline - lines[i].baseline).abs() < lines[i].size * 0.5)
            {
                row.push(i);
            } else {
                baselines.push(vec![i]);
            }
        }
        if baselines.iter().filter(|r| r.len() >= 2).count() < 3 {
            continue;
        }
        let mut seed = baselines.iter().max_by_key(|r| r.len()).unwrap().clone();
        if seed.len() > 12 {
            continue;
        }
        seed.sort_by(|&a, &b| lines[a].rect.left.total_cmp(&lines[b].rect.left));
        let mut edges = vec![rect.left];
        for (column, pair) in seed.windows(2).enumerate() {
            let mut left = lines[pair[0]].rect.right;
            let mut right = lines[pair[1]].rect.left;
            for row in baselines.iter().filter(|r| r.len() == seed.len()) {
                let mut row = row.clone();
                row.sort_by(|&a, &b| lines[a].rect.left.total_cmp(&lines[b].rect.left));
                left = left.max(lines[row[column]].rect.right);
                right = right.min(lines[row[column + 1]].rect.left);
            }
            edges.push((left + right) / 2.0);
        }
        edges.push(rect.right);
        if edges.windows(2).any(|e| e[0] >= e[1]) {
            continue;
        }
        let title: Vec<_> =
            ids.iter().copied().filter(|&i| lines[i].baseline > rules[0] && lines[i].baseline < rules[1]).collect();
        let section_title = title.len() == 1 && lines[title[0]].rect.width() > rect.width() * 0.3;
        let mut bands: Vec<Vec<usize>> = Vec::new();
        for (n, pair) in rules.windows(2).enumerate() {
            let members: Vec<_> =
                ids.iter().copied().filter(|&i| lines[i].baseline > pair[0] && lines[i].baseline < pair[1]).collect();
            if members.is_empty() {
                continue;
            }
            let header = n == 1
                && section_title
                && members
                    .iter()
                    .all(|&i| !lines[i].text().chars().any(|c| c.is_ascii_digit() || matches!(c, '✓' | '✗')));
            if grid || n == 0 || header {
                bands.push(members);
            } else {
                for row in &baselines {
                    if members.contains(&row[0]) {
                        bands.push(row.clone());
                    }
                }
            }
        }
        let mut rows = Vec::new();
        let mut valid = true;
        for band in bands {
            let mut cells: Vec<Cell> = Vec::new();
            for i in band {
                let line = &lines[i];
                let first = edges.windows(2).position(|e| line.rect.left < e[1] && line.rect.right > e[0]).unwrap_or(0);
                let last =
                    edges.windows(2).rposition(|e| line.rect.left < e[1] && line.rect.right > e[0]).unwrap_or(first);
                if let Some(cell) = cells.iter_mut().find(|c| c.column == first && c.columns == last - first + 1) {
                    cell.lines.push(line.clone());
                } else {
                    cells.push(Cell { column: first, columns: last - first + 1, rows: 1, lines: vec![line.clone()] });
                }
            }
            cells.sort_by_key(|c| c.column);
            if rows.is_empty() && section_title && cells.len() == 1 {
                cells[0].column = 0;
                cells[0].columns = seed.len();
            }
            if cells.windows(2).any(|p| p[0].column + p[0].columns > p[1].column) {
                valid = false;
                break;
            }
            rows.push(cells);
        }
        if valid && rows.len() >= 3 && !tables.iter().any(|t: &Table| t.claimed.iter().any(|i| ids.contains(i))) {
            let mut table = Table { rect, columns: seed.len(), rows, claimed: ids };
            split_header(&mut table, page, &edges);
            span_row_labels(&mut table, &rules);
            tables.push(table);
        }
    }
    tables
}

/// A centered category label between full-width rules belongs to that whole band.
fn span_row_labels(table: &mut Table, rules: &[f32]) {
    for pair in rules.windows(2).skip(1) {
        let rows: Vec<_> = table
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.iter().any(|c| c.lines.iter().any(|l| l.baseline > pair[0] && l.baseline < pair[1])))
            .map(|(i, _)| i)
            .collect();
        if rows.len() < 3 {
            continue;
        }
        let labels: Vec<_> = rows
            .iter()
            .flat_map(|&i| {
                table.rows[i]
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.column == 0 && c.columns == 1 && c.rows == 1)
                    .map(move |(j, _)| (i, j))
            })
            .collect();
        if let [(row, cell)] = labels.as_slice() {
            let label = &table.rows[*row][*cell];
            let Some(line) = label.lines.first().filter(|_| label.lines.len() == 1) else { continue };
            if ((line.rect.top + line.rect.bottom) / 2.0 - (pair[0] + pair[1]) / 2.0).abs() > line.size {
                continue;
            }
            let mut label = table.rows[*row].remove(*cell);
            label.rows = rows.len();
            table.rows[rows[0]].insert(0, label);
        }
    }
}

/// A partial rule separates a shared header from its child columns in an open table.
fn split_header(table: &mut Table, page: &PageEvidence, edges: &[f32]) {
    for rule in crate::table_rules::horizontal(page) {
        let first = edges.windows(2).position(|e| (e[0] + e[1]) / 2.0 > rule.left && (e[0] + e[1]) / 2.0 < rule.right);
        let last = edges.windows(2).rposition(|e| (e[0] + e[1]) / 2.0 > rule.left && (e[0] + e[1]) / 2.0 < rule.right);
        let (Some(first), Some(last)) = (first, last) else { continue };
        if last <= first || first == 0 && last + 1 == table.columns {
            continue;
        }
        let row = &table.rows[0];
        let parents: Vec<_> = row
            .iter()
            .filter(|c| c.column >= first && c.column <= last)
            .flat_map(|c| &c.lines)
            .filter(|l| l.rect.bottom < rule.top && l.baseline > table.rect.top)
            .collect();
        let children = row
            .iter()
            .filter(|c| c.column >= first && c.column <= last)
            .filter(|c| c.lines.iter().any(|l| l.rect.top > rule.bottom))
            .count();
        if parents.len() != 1 || children != last - first + 1 {
            continue;
        }
        let parent = parents[0].clone();
        let mut top = Vec::new();
        let mut bottom = Vec::new();
        for mut cell in table.rows.remove(0) {
            if cell.column >= first && cell.column <= last {
                cell.lines.retain(|l| l.baseline != parent.baseline);
                if !cell.lines.is_empty() {
                    bottom.push(cell);
                }
            } else {
                cell.rows = 2;
                top.push(cell);
            }
        }
        top.push(Cell { column: first, columns: last - first + 1, rows: 1, lines: vec![parent] });
        top.sort_by_key(|c| c.column);
        table.rows.insert(0, bottom);
        table.rows.insert(0, top);
        // ponytail: one shared header band; nested open headers need another evidence-backed pass.
        return;
    }
}
