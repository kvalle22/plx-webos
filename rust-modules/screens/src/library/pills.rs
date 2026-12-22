//! PlxTizen fork: the bar of pills above our rows and our grid (style.css `.lib-bar`, `.lib-count`).
//!
//! It is a `page_header::HeaderRow` with pill rectangles, so focus travel, stops, hit rectangles and
//! accessibility ids are the header row's own; only the layout and the drawing are ours.
use plx_machine::machine::Measure;
use plx_ui::icons::{Icon, Svg};
use plx_ui::page_header::{HeaderItem, HeaderLayout, HeaderRow, ItemRect, PageHeader, PageHeaderSpec, Slot};
use plx_ui::plx_look::library as look;
use plx_ui::plx_widgets::{Pill, PillSize, PILL_H, PILL_SIZES};
use plx_ui::{Painter, Rect};

const COUNT_SIZE: i32 = 25;

/// A pill: `label`, or `label · value`, with a chevron when it opens a list.
pub(super) fn pill(name: Option<&'static str>, label: impl Into<String>, value: Option<String>, opens: bool) -> HeaderItem {
    HeaderItem { label: label.into(), value, fold_glyph: opens, focusable: true, a11y: name, ..Default::default() }
}

/// Shuffle wears its arrows; no other pill has a mark.
fn mark(item: &HeaderItem) -> Option<Svg<'static>> { (item.a11y == Some("shuffle")).then(|| Svg::new(look::ICON_SHUFFLE)) }

fn face(item: &HeaderItem) -> Pill<'_> {
    Pill { label: &item.label, value: item.value.as_deref(), icon: item.fold_glyph.then_some(Icon::ChevronDown) }
}

fn bar_w(widths: &[f32], size: PillSize) -> f32 { widths.iter().sum::<f32>() + size.gap * widths.len().saturating_sub(1) as f32 }

/// The first of the three sizes whose bar fits in `room`, else the smallest.
fn fit(room: f32, widths_at: impl Fn(PillSize) -> Vec<f32>) -> (PillSize, Vec<f32>) {
    let mut last = (PILL_SIZES[0], Vec::new());
    for size in PILL_SIZES {
        last = (size, widths_at(size));
        if bar_w(&last.1, size) <= room { break; }
    }
    last
}

/// The bar of `pills` (each with its element), and the count at its right end.
pub(super) fn row(pills: Vec<(u32, HeaderItem)>, count: &str, measure: &dyn Measure) -> HeaderRow {
    let count_w = if count.is_empty() { 0.0 } else { measure.fit_line_measured(count, f32::INFINITY, COUNT_SIZE, false).1 };
    let room = look::BAR_RIGHT - count_w - look::BAR_X - look::BAR_AIR;
    let (elems, items): (Vec<u32>, Vec<HeaderItem>) = pills.into_iter().unzip();
    let (size, widths) = fit(room, |size| items.iter().map(|item| face(item).width_at(size, mark(item), measure)).collect());
    let mut x = look::BAR_X;
    let rects = widths.iter().enumerate().map(|(i, &w)| {
        let plate = Rect::new(x, look::BAR_Y, w, PILL_H);
        x += w + size.gap;
        ItemRect { slot: Slot::Left(i), text: plate, plate, focusable: true }
    }).collect();
    let right = if count.is_empty() { Vec::new() } else { vec![HeaderItem { label: count.to_owned(), readout: true, ..Default::default() }] };
    let page = PageHeader::new(PageHeaderSpec { left: items, right, ..Default::default() }, &[], measure);
    // a bar has no cluster budget: the field carries the type size the bar settled on, for `draw`
    let layout = HeaderLayout { items: rects, glyph: None, cluster_w: size.text as f32, left_budget: 0.0 };
    HeaderRow::new(page, layout, elems.into_iter().enumerate().map(|(i, elem)| (elem, i)).collect())
}

/// Paint the bar `scroll` px up from its place. `open` is the pill whose menu is up.
pub(super) fn draw(row: &HeaderRow, p: Painter, scroll: f32, focused: Option<u32>, open: Option<u32>, measure: &dyn Measure) {
    let size = PILL_SIZES.into_iter().find(|size| size.text as f32 == row.layout.cluster_w).unwrap_or(PILL_SIZES[0]);
    for (elem, at) in &row.stops {
        let (Some(item), Some(rect)) = (row.page.spec().left.get(*at), row.layout.items.get(*at)) else { continue };
        let lit = focused == Some(*elem) && open.is_none();
        face(item).draw_at(p, rect.plate.x, rect.plate.y - scroll, size, mark(item), lit, item.selected_plate || open == Some(*elem), measure);
    }
    if let Some(count) = row.readout() {
        let (run, w) = measure.fit_line_measured(count, f32::INFINITY, COUNT_SIZE, false);
        let y = plx_gfx::text::text_vcenter_y(COUNT_SIZE, 0, look::BAR_Y + PILL_H * 0.5 - scroll);
        p.text(run.as_ptr(), look::BAR_RIGHT - w, y, COUNT_SIZE, [1.0, 1.0, 1.0, 0.75], 0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_bar_steps_its_type_down_and_never_past_the_smallest() {
        let at = |room: f32| fit(room, |size| vec![size.text as f32 * 10.0; 3]).0.text;
        assert_eq!((at(900.0), at(800.0), at(700.0), at(10.0)), (28, 24, 21, 21));
    }
}
