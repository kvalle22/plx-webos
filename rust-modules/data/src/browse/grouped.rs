//! PlxTizen fork: **one poster per film** (plx-tizen `src/plex/editions.ts`, `servers.ts` `groupedList`). A film's editions are library
//! items with one catalogue guid. The whole listing is read once in its thinnest form (keys, guids, edition names), which says what each
//! page of the grid leaves out and which edition stands for the film; the pages themselves are read as before.
use super::SectionQuery;
use plx_plex::plex::{Client, LibrarySection, MediaContainer, ServerId};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static ON: AtomicBool = AtomicBool::new(false);
/// "Group editions" of the seated profile.
pub fn set(on: bool) { ON.store(on, Ordering::Relaxed) }
pub(super) fn on() -> bool { ON.load(Ordering::Relaxed) }
/// Is the listing with these terms a film library's own? It alone sends no `type=` (`LibraryType::plex_type`).
pub(super) fn applies(filters: &[(String, String)]) -> bool { on() && filters.iter().all(|(key, _)| key != "type") }

/// A listing's first page reads the keys again when they are older than this.
const FRESH: Duration = Duration::from_secs(30);
const KEPT: usize = 4;
const CHUNK: i64 = 2_000;

/// One title of a listing, as much as grouping asks of it.
#[derive(Clone, Default)]
struct Title { rk: String, guid: String, plain: bool, seen: i64 }

/// A listing with each film's editions in one place, the first's.
#[derive(Default)]
struct Grouped {
    /// Every title's key, as the server lists them.
    all: Vec<String>,
    /// The titles that stay, by their place in `all`.
    kept: Vec<usize>,
    dropped: HashSet<String>,
    /// The edition that stands in a kept title's place, where it is another one.
    shown: HashMap<String, String>,
    /// How many editions a kept title stands for, where they are several.
    editions: HashMap<String, u32>,
}

/// The edition on the poster: the one watched last (Resume and the check follow it), else the one with no edition name, else the first.
fn pick(group: &[&Title]) -> usize {
    let last = group.iter().enumerate().filter(|(_, t)| t.seen > 0).max_by_key(|(i, t)| (t.seen, std::cmp::Reverse(*i))).map(|(i, _)| i);
    last.or_else(|| group.iter().position(|t| t.plain)).unwrap_or(0)
}

fn group(titles: &[Title]) -> Grouped {
    let mut by_guid: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, t) in titles.iter().enumerate().filter(|(_, t)| !t.guid.is_empty()) { by_guid.entry(&t.guid).or_default().push(i) }
    let mut out = Grouped { all: titles.iter().map(|t| t.rk.clone()).collect(), ..Grouped::default() };
    for (i, t) in titles.iter().enumerate() {
        let editions = by_guid.get(t.guid.as_str()).filter(|e| e.len() > 1);
        if editions.is_some_and(|e| e[0] != i) { out.dropped.insert(t.rk.clone()); continue }
        out.kept.push(i);
        if let Some(editions) = editions {
            let shown = editions[pick(&editions.iter().map(|e| &titles[*e]).collect::<Vec<_>>())];
            out.editions.insert(t.rk.clone(), editions.len() as u32);
            if shown != i { out.shown.insert(t.rk.clone(), titles[shown].rk.clone()); }
        }
    }
    out
}

impl Grouped {
    /// How many of the first `n` titles stay.
    fn within(&self, n: usize) -> usize { self.kept.partition_point(|at| *at < n) }
}

#[derive(PartialEq, Clone)]
struct Key { server: ServerId, client: usize, section: i64, sort: String, filters: Vec<(String, String)> }

static READING: Mutex<()> = Mutex::new(());
static LISTS: Mutex<Vec<(Key, Instant, Arc<Grouped>)>> = Mutex::new(Vec::new());

fn read(client: &Client, section: i64, sort: &str, filters: &[(String, String)]) -> Option<Grouped> {
    let thin = [("excludeElements", "Media,Genre,Country,Collection,Director,Writer,Producer,Role,Guid,Rating,Image,UltraBlurColors"),
        ("excludeFields", "summary,tagline,thumb,art"), ("includeFields", "ratingKey,guid,editionTitle,lastViewedAt")];
    let filters: Vec<_> = filters.iter().cloned().chain(thin.map(|(k, v)| (k.to_owned(), v.to_owned()))).collect();
    let mut titles: Vec<Title> = Vec::new();
    loop {
        let query = SectionQuery { section_key: section, sort, filters: &filters, start: titles.len() as i64, size: CHUNK, include_meta: false };
        let page = client.section_items_query(&query)?;
        let got = page.metadata.len();
        titles.extend(page.metadata.into_iter().map(|m| Title { rk: m.rating_key, guid: m.guid, plain: m.edition_title.is_empty(), seen: m.last_viewed_at }));
        if got == 0 || titles.len() as i64 >= page.total_size { return Some(group(&titles)) }
    }
}

/// The listing's grouping: read now, or for a later page of a listing the one its first page read.
fn listing(client: &Client, server: ServerId, section: i64, sort: &str, filters: &[(String, String)], fresh: bool) -> Option<Arc<Grouped>> {
    // the server's own order is the title's, whichever way it is asked
    let sort = if matches!(sort, "" | "titleSort:asc") { "titleSort" } else { sort };
    let key = Key { server, client: std::ptr::from_ref(client) as usize, section, sort: sort.to_owned(), filters: filters.to_vec() };
    let lists = || LISTS.lock().unwrap_or_else(|e| e.into_inner());
    let kept = || lists().iter().find(|(k, at, _)| *k == key && (!fresh || at.elapsed() < FRESH)).map(|(_, _, list)| list.clone());
    if let Some(list) = kept() { return Some(list) }
    // the grid and its letters ask at the same moment: one of them reads
    let _reading = READING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(list) = kept() { return Some(list) }
    let lap = Instant::now();
    let list = Arc::new(read(client, section, sort, filters)?);
    plx_base::eventlog::log(&format!("editions: {} titles, {} posters in {} ms", list.all.len(), list.kept.len(), lap.elapsed().as_millis()));
    let mut lists = lists();
    lists.retain(|(k, _, _)| *k != key);
    if lists.len() >= KEPT { lists.remove(0); }
    lists.push((key, lap, list.clone()));
    Some(list)
}

/// A page of the grouped listing, in the server's answer's own shape. `None`: the read failed.
pub(super) fn page(client: &Client, server: ServerId, query: &SectionQuery<'_>) -> Option<MediaContainer> {
    let list = listing(client, server, query.section_key, query.sort, query.filters, query.start == 0)?;
    let from = query.start as usize;
    let places = list.kept.get(from..(from + query.size as usize).min(list.kept.len())).unwrap_or_default();
    let (start, size) = places.first().zip(places.last()).map_or((0, 0), |(a, b)| (*a as i64, (b - a + 1) as i64));
    let mut answer = client.section_items_query(&SectionQuery { start, size, ..*query })?;
    answer.metadata.retain(|m| !list.dropped.contains(&m.rating_key));
    for m in &mut answer.metadata { m.editions = list.editions.get(&m.rating_key).copied().unwrap_or(0) }
    let others: Vec<&str> = answer.metadata.iter().filter_map(|m| list.shown.get(&m.rating_key)).map(String::as_str).collect();
    if !others.is_empty() {
        // read as the listing reads them, by their keys
        let mut asked = client.metadata_many(&others).map(|c| c.metadata).unwrap_or_default();
        for m in &mut answer.metadata {
            let Some(at) = list.shown.get(&m.rating_key).and_then(|rk| asked.iter().position(|o| o.rating_key == *rk)) else { continue };
            let editions = m.editions;
            *m = asked.swap_remove(at);
            m.editions = editions;
        }
    }
    answer.total_size = list.kept.len() as i64;
    Some(answer)
}

/// The letters' sizes, in title order, less what the grouping leaves out.
pub(super) fn letters(client: &Client, server: ServerId, section: i64, filters: &[(String, String)], letters: &mut [LibrarySection]) {
    let Some(list) = listing(client, server, section, "titleSort", filters, false) else { return };
    let sizes: Vec<i64> = letters.iter().map(|l| l.size).collect();
    for (letter, size) in letters.iter_mut().zip(fewer(&list, &sizes)) { letter.size = size }
}

fn fewer(list: &Grouped, sizes: &[i64]) -> Vec<i64> {
    let mut at = 0;
    sizes.iter().map(|size| {
        let from = at;
        at += (*size).max(0) as usize;
        (list.within(at) - list.within(from)) as i64
    }).collect()
}

/// How many posters the first `n` titles of a listing sorted down by `field` are.
pub(super) fn count(client: &Client, server: ServerId, section: i64, field: &str, filters: &[(String, String)], n: i64) -> i64 {
    listing(client, server, section, &format!("{field}:desc"), filters, false).map_or(n, |list| list.within(n.max(0) as usize) as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(rk: &str, guid: &str, plain: bool, seen: i64) -> Title { Title { rk: rk.into(), guid: guid.into(), plain, seen } }

    #[test]
    fn a_films_editions_are_one_poster_where_the_first_stood() {
        let list = group(&[title("1", "a", true, 0), title("2", "b", false, 0), title("3", "", true, 0), title("4", "b", true, 0), title("5", "", true, 0),
            title("6", "c", true, 5), title("7", "c", false, 9)]);
        assert_eq!(list.kept, [0, 1, 2, 4, 5]);
        assert_eq!(list.shown.get("2").map(String::as_str), Some("4"), "the one without an edition's name");
        assert_eq!(list.shown.get("6").map(String::as_str), Some("7"), "the one watched last");
        assert!(list.dropped.contains("4") && list.dropped.contains("7") && list.dropped.len() == 2);
        assert_eq!((list.editions.get("2"), list.editions.get("1")), (Some(&2), None));
        assert_eq!((list.within(4), list.within(7)), (3, 5));
        assert_eq!(fewer(&list, &[3, 1, 3]), [3, 0, 2]);
    }

    #[test]
    fn a_library_without_editions_is_as_it_was() {
        let list = group(&[title("1", "a", true, 0), title("2", "b", true, 3)]);
        assert_eq!((list.kept.len(), list.dropped.len(), list.shown.len()), (2, 0, 0));
    }
}
