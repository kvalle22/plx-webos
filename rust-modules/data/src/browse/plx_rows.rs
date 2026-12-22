//! PlxTizen fork: the four rows of our Movies / TV Shows tab (plx-tizen `src/plex/servers.ts`
//! `listSectionHubs`), published where upstream publishes the server's own hubs for the library.
//!
//! Continue Watching, Recently Released, Recently Added, Recently Watched. The last three are ordinary
//! listings of the library, so each row pages by its own key like any hub's.
use super::*;
use plx_plex::plex::MediaContainer;

/// Our four rows instead of the server's hubs.
pub const OUR_ROWS: bool = true;

/// A TV library's Recently Added is read whole up to here, so a show's run of new episodes is grouped over
/// the whole stretch (`servers.ts` RECENT_WINDOW). The row ends at it.
const RECENT_WINDOW: usize = 100;

fn es() -> bool { plx_os::i18n::current().language() == plx_os::i18n::Language::Es }
fn released() -> &'static str { if es() { "Estrenos recientes" } else { "Recently Released" } }
fn watched() -> &'static str { if es() { "Visto recientemente" } else { "Recently Watched" } }

/// The rows of library `section`, a TV one when `show`; `read(key, start, size)` is one page of a listing.
/// `None` when any of them could not be read: the store asks for the list again. A row with nothing is left out.
pub(super) fn rows(sid: ServerId, section: i64, show: bool, tidy: fn(Vec<PmsMovie>) -> Vec<PmsMovie>,
    mut read: impl FnMut(&str, usize, usize) -> Option<MediaContainer>) -> Option<Parsed> {
    use plx_os::i18n::msg;
    // A TV library lists shows by default; `type=4` lists its episodes, so a new episode of an old show counts.
    let episodes = if show { "&type=4" } else { "" };
    let all = |terms: &str| format!("/library/sections/{section}/all?sort={terms}{episodes}");
    let page = HUB_FETCH_COUNT as usize;
    let mut shelves = Vec::new();
    for (id, title, key, size) in [
        // the id is what says "this is the deck" (`shelf_is_continue`)
        ("section.inprogress", msg::browse_home_continue_watching(), format!("/hubs/sections/{section}/continueWatching/items"), page),
        ("section.released", released(), all("originallyAvailableAt:desc"), page),
        ("section.added", msg::browse_library_hub_recently_added(), all("addedAt:desc"), if show { RECENT_WINDOW } else { page }),
        ("section.watched", watched(), all("lastViewedAt:desc&lastViewedAt%3E%3E=1"), page),
    ] {
        let mc = read(&key, 0, size)?;
        let sent = mc.metadata.len();
        let total = usize::try_from(mc.total_size).unwrap_or(0).max(sent);
        let (positions, items): (Vec<usize>, Vec<PmsMovie>) = mc.metadata.iter().enumerate()
            .filter_map(|(i, item)| crate::pms::shelf_card(item, sid).map(|card| (i, card))).unzip();
        let mut shelf = Shelf {
            is_continue: id == "section.inprogress", id: format!("{id}.{section}"), title: title.to_owned(), key,
            total, items, positions, end: sent, more: sent >= size && sent < total, ..Shelf::default()
        };
        if size == RECENT_WINDOW {
            // grouped tiles have no place in the listing: the row is its window, never paged
            shelf.items = tidy(std::mem::take(&mut shelf.items));
            shelf.positions = (0..shelf.items.len()).collect();
            shelf.end = shelf.items.len();
            shelf.total = shelf.end;
            shelf.more = false;
            shelf.key = String::new();
        }
        if !shelf.items.is_empty() { shelves.push(shelf); }
    }
    Some(Parsed { shelves })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(kind: &str, n: usize, total: usize) -> MediaContainer {
        let items = (0..n).map(|i| format!(r#"{{"ratingKey":"{i}","type":"{kind}","title":"T{i}","thumb":"/t{i}"}}"#)).collect::<Vec<_>>().join(",");
        serde_json::from_str(&format!(r#"{{"totalSize":{total},"Metadata":[{items}]}}"#)).unwrap()
    }

    #[test]
    fn four_rows_in_our_order_with_the_empty_one_left_out() {
        let mut asked = Vec::new();
        let got = rows(ServerId::default(), 7, true, |items| items.into_iter().take(3).collect(), |key, _, size| {
            asked.push((key.to_owned(), size));
            Some(if key.contains("continueWatching") { page("episode", 0, 0) } else { page("episode", size, 500) })
        }).unwrap().shelves;
        let shape: Vec<_> = got.iter().map(|s| (s.id.as_str(), s.items.len(), s.more, s.landscape)).collect();
        assert_eq!(shape, [("section.released.7", 12, true, false), ("section.added.7", 3, false, false), ("section.watched.7", 12, true, false)]);
        assert_eq!(asked[1], ("/library/sections/7/all?sort=originallyAvailableAt:desc&type=4".into(), 12));
        assert_eq!(asked[2].1, 100);
        assert_eq!(asked[3].0, "/library/sections/7/all?sort=lastViewedAt:desc&lastViewedAt%3E%3E=1&type=4");
    }

    #[test]
    fn a_row_that_cannot_be_read_fails_the_list() {
        assert!(rows(ServerId::default(), 7, false, |items| items, |key, _, size|
            (!key.contains("addedAt")).then(|| page("movie", size, 500))).is_none());
    }
}
