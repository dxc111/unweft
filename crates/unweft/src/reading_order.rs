use crate::semantic::Block;

/// Geometric slots position untagged regions; verified text keeps structural order.
pub fn apply_structure(order: &mut [usize], blocks: &[Block]) {
    let mut tagged: Vec<_> = order.iter().copied().filter(|&i| blocks[i].structure_key.is_some()).collect();
    tagged.sort_by_key(|&i| blocks[i].structure_key);
    let mut tagged = tagged.into_iter();
    for i in order {
        if blocks[*i].structure_key.is_some() {
            *i = tagged.next().unwrap();
        }
    }
}

/// A continued paragraph has one or more source regions, never a cross-page rectangle.
pub fn source_regions(block: &Block) -> Vec<crate::model::SourceRegion> {
    use crate::model::SourceRegion;
    if block.lines.is_empty() {
        return vec![SourceRegion { page: block.page, rect: block.rect }];
    }
    let mut result: Vec<SourceRegion> = Vec::new();
    for line in &block.lines {
        let page = line.spans.iter().flat_map(|s| &s.sources).next().map_or(block.page, |s| s.page);
        if let Some(region) = result.last_mut().filter(|r| {
            r.page == page
                && crate::figures::horizontal_overlap(r.rect, line.rect) > 0.5
                && line.rect.top >= r.rect.top
                && line.rect.top - r.rect.bottom < line.size * 2.4
        }) {
            region.rect = region.rect.union(line.rect);
        } else {
            result.push(SourceRegion { page, rect: line.rect });
        }
    }
    result
}
