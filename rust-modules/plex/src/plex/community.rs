//! PlxTizen fork: plex.tv's social side, the API Plex Web uses (plx-tizen `src/plex/community.ts`): who watched, rated or reviewed a title,
//! and the signed-in profile's own history, ratings and reviews. Asked with the profile's plex.tv token, read only.
use super::account::{discover_read_allowed, plex_tv, AccountClient, COMMUNITY};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Did { Watched, Watchlisted, Rated, Reviewed, Commented }

/// What someone did with a title, newest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Activity {
    /// Their Plex username.
    pub who: String,
    pub avatar: String,
    pub did: Did,
    /// Of a show: season, number, title.
    pub episode: Option<(i64, i64, String)>,
    /// Out of five, 0 for none.
    pub stars: f32,
    /// A review's or a comment's words; empty when they give the title away.
    pub text: String,
    pub spoiler: bool,
    /// ISO 8601, UTC.
    pub date: String,
}

/// A title of the profile's own page: an episode stands as its show.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Entry {
    /// `plex://movie/<hex>`.
    pub guid: String,
    pub show: bool,
    pub title: String,
    pub episode: Option<(i64, i64, String)>,
    pub year: i64,
    pub poster: String,
    /// Wide.
    pub art: String,
    pub date: String,
    pub stars: f32,
    pub text: String,
    pub spoiler: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Profile {
    pub uuid: String,
    /// The Plex Pass plan (`lifetime`…), while there is one.
    pub plan: Option<String>,
    /// Seconds since 1970; 0 when unknown.
    pub joined: i64,
}

const FEED: &str = "query GetActivityFeed($first: PaginationInt!, $types: [ActivityType!]!, $metadataID: ID, $includeDescendants: Boolean) { \
activityFeed(first: $first, types: $types, metadataID: $metadataID, includeDescendants: $includeDescendants) { nodes { __typename date \
userV2 { username avatar } metadataItem { type title index parent { index } } \
... on ActivityReview { reviewRating: rating reviewText: message reviewSpoilers: hasSpoilers } \
... on ActivityWatchReview { watchReviewRating: rating watchReviewText: message watchReviewSpoilers: hasSpoilers } \
... on ActivityRating { ratingValue: rating } ... on ActivityWatchRating { watchRatingValue: rating } \
... on ActivityPost { postText: message } ... on ActivityMetadataMessage { messageText: message } } } }";
const FEED_TYPES: [&str; 8] = ["WATCH_HISTORY", "RATING", "WATCHLIST", "REVIEW", "WATCH_REVIEW", "WATCH_RATING", "POST", "METADATA_MESSAGE"];
const META: &str = "type title index year guid parent { index } grandparent { title guid images { coverPoster coverArt background art } } \
images { coverPoster coverArt background art }";
/// A page of the watch history.
const HISTORY_PAGE: i64 = 20;

impl AccountClient {
    /// The answer's `data`. `None`: Plex didn't answer, or refused (the log says how).
    fn community(&self, query: &str, variables: Value) -> Option<Value> {
        let url = format!("{COMMUNITY}/api");
        if !discover_read_allowed(&url) { return None }
        let mut headers = self.headers_for(&url)?;
        headers.push("Content-Type: application/json".to_owned());
        let body = json!({ "query": query, "variables": variables }).to_string();
        let answer = plx_net::net::request_evidence(&url, &headers, "POST", Some(body.as_bytes()), plx_net::net::API, false, Some(1 << 21), None).ok()?;
        let read: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
        if answer.status != 200 || read.get("errors").is_some() {
            let why: String = read["errors"][0]["message"].as_str().unwrap_or_default().chars().take(120).collect();
            plx_base::eventlog::log(&format!("community: HTTP {} {why}", answer.status));
        }
        read.get("data").filter(|d| !d.is_null()).cloned()
    }

    /// What this profile and its Plex friends did with a catalogue title, its episodes included. `hex`: the end of its `plex://` guid.
    pub fn title_activity(&self, hex: &str) -> Option<Vec<Activity>> {
        let data = self.community(FEED, json!({ "first": 50, "types": FEED_TYPES, "metadataID": hex, "includeDescendants": true }))?;
        Some(data["activityFeed"]["nodes"].as_array()?.iter().filter_map(activity).collect())
    }

    pub fn profile(&self) -> Option<Profile> {
        let url = format!("{}/api/v2/user", plex_tv());
        let user: Value = self.get_evidence(&url).ok()?;
        let plan = user["subscription"]["active"].as_bool().unwrap_or(false).then(|| text(&user["subscription"], "plan"));
        Some(Profile { uuid: text(&user, "uuid"), plan, joined: user["joinedAt"].as_i64().unwrap_or(0) }).filter(|p| !p.uuid.is_empty())
    }

    /// A page of what `id` watched, and where the next one starts (`None`: no more).
    pub fn watch_history(&self, id: &str, after: Option<&str>) -> Option<(Vec<Entry>, Option<String>)> {
        let query = format!("query MyHistory($id: ID!, $first: PaginationInt!, $after: String) {{ user(id: $id) {{ watchHistory(first: $first, after: $after) \
{{ nodes {{ date metadataItem {{ {META} }} }} pageInfo {{ hasNextPage endCursor }} }} }} }}");
        let data = self.community(&query, json!({ "id": id, "first": HISTORY_PAGE, "after": after }))?;
        let history = &data["user"]["watchHistory"];
        let next = history["pageInfo"]["hasNextPage"].as_bool().unwrap_or(false).then(|| text(&history["pageInfo"], "endCursor")).filter(|c| !c.is_empty());
        Some((entries(&history["nodes"]), next))
    }

    pub fn ratings(&self, id: &str) -> Option<Vec<Entry>> {
        let query = format!("query MyRatings($id: ID!, $first: PaginationInt!) {{ user(id: $id) {{ ratingsV2(first: $first) {{ nodes {{ ... on ActivityRating \
{{ date rating metadataItem {{ {META} }} }} }} }} }} }}");
        let data = self.community(&query, json!({ "id": id, "first": 30 }))?;
        Some(entries(&data["user"]["ratingsV2"]["nodes"]).into_iter().filter(|e| e.stars > 0.0).collect())
    }

    /// Only those with words: the same list holds ratings given while watching.
    pub fn reviews(&self, id: &str) -> Option<Vec<Entry>> {
        let node = format!("date rating message hasSpoilers metadataItem {{ {META} }}");
        let query = format!("query MyReviews($id: ID!, $first: PaginationInt!) {{ user(id: $id) {{ reviews(first: $first) {{ nodes {{ ... on ActivityReview \
{{ {node} }} ... on ActivityWatchReview {{ {node} }} }} }} }} }}");
        let data = self.community(&query, json!({ "id": id, "first": 20 }))?;
        Some(entries(&data["user"]["reviews"]["nodes"]).into_iter().filter(|e| !e.text.is_empty() || e.spoiler).collect())
    }
}

fn text(v: &Value, key: &str) -> String { v.get(key).and_then(Value::as_str).unwrap_or_default().trim().to_owned() }

/// Plex keeps 0–10 (five stars are 10).
fn stars(rating: f64) -> f32 { (if rating > 5.0 { rating / 2.0 } else { rating }) as f32 }

fn episode(item: &Value) -> Option<(i64, i64, String)> {
    text(item, "type").eq_ignore_ascii_case("episode").then(|| (item["parent"]["index"].as_i64().unwrap_or(0), item["index"].as_i64().unwrap_or(0), text(item, "title")))
}

fn activity(node: &Value) -> Option<Activity> {
    let kind = text(node, "__typename");
    let did = if kind.contains("Watchlist") { Did::Watchlisted } else if kind.contains("Review") { Did::Reviewed } else if kind.contains("Rating") { Did::Rated }
        else if ["Message", "Post", "Comment"].iter().any(|w| kind.contains(w)) { Did::Commented } else { Did::Watched };
    let first = |keys: &[&str]| keys.iter().map(|k| text(node, k)).find(|t| !t.is_empty()).unwrap_or_default();
    let rating = ["reviewRating", "watchReviewRating", "ratingValue", "watchRatingValue"].iter().find_map(|k| node[*k].as_f64().filter(|r| *r > 0.0)).unwrap_or(0.0);
    let words = first(&["reviewText", "watchReviewText", "postText", "messageText"]);
    let spoiler = !words.is_empty() && (node["reviewSpoilers"] == true || node["watchReviewSpoilers"] == true);
    Some(Activity {
        who: Some(text(&node["userV2"], "username")).filter(|n| !n.is_empty())?, avatar: text(&node["userV2"], "avatar"), did,
        episode: episode(&node["metadataItem"]), stars: stars(rating), text: if spoiler { String::new() } else { words }, spoiler, date: text(node, "date"),
    })
}

fn entries(nodes: &Value) -> Vec<Entry> {
    nodes.as_array().into_iter().flatten().filter_map(|node| {
        let item = &node["metadataItem"];
        let episode = episode(item);
        let title = if episode.is_some() { &item["grandparent"] } else { item };
        let guid = text(title, "guid");
        let show = guid.starts_with("plex://show/");
        if !show && !guid.starts_with("plex://movie/") { return None } // a season, a clip
        let images = &title["images"];
        let wide = ["background", "art", "coverArt"].iter().map(|k| text(images, k)).find(|u| !u.is_empty()).unwrap_or_default();
        let words = text(node, "message");
        let spoiler = !words.is_empty() && node["hasSpoilers"] == true;
        Some(Entry {
            guid, show, title: text(title, "title"), year: item["year"].as_i64().unwrap_or(0), poster: text(images, "coverPoster"), art: wide, episode,
            date: text(node, "date"), stars: stars(node["rating"].as_f64().unwrap_or(0.0)), text: if spoiler { String::new() } else { words }, spoiler,
        })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feed_says_who_did_what() {
        let feed = json!([
            { "__typename": "ActivityReview", "date": "2026-09-26T01:02:03Z", "userV2": { "username": "ana", "avatar": "https://p/a" }, "metadataItem": { "type": "MOVIE", "title": "Heat" }, "reviewRating": 9, "reviewText": " Great ", "reviewSpoilers": false },
            { "__typename": "ActivityWatchReview", "date": "d", "userV2": { "username": "leo" }, "metadataItem": {}, "watchReviewText": "He dies", "watchReviewSpoilers": true },
            { "__typename": "ActivityWatchHistory", "date": "d", "userV2": { "username": "ana" }, "metadataItem": { "type": "EPISODE", "title": "Pilot", "index": 1, "parent": { "index": 2 } } },
            { "__typename": "ActivityWatchlist", "date": "d", "userV2": {} }]);
        let got: Vec<_> = feed.as_array().unwrap().iter().filter_map(activity).collect();
        assert_eq!(got.len(), 3, "nobody's is left out");
        assert_eq!((got[0].who.as_str(), got[0].did, got[0].stars, got[0].text.as_str()), ("ana", Did::Reviewed, 4.5, "Great"));
        assert_eq!((got[1].text.as_str(), got[1].spoiler), ("", true), "a spoiler stays unsaid");
        assert_eq!((got[2].did, got[2].episode.clone()), (Did::Watched, Some((2, 1, "Pilot".into()))));
    }

    #[test]
    fn an_episode_stands_as_its_show() {
        let nodes = json!([
            { "date": "2026-12-24T01:00:00Z", "metadataItem": { "type": "EPISODE", "title": "Pilot", "index": 1, "parent": { "index": 2 }, "guid": "plex://episode/9",
                "grandparent": { "title": "Lost", "guid": "plex://show/5d9c0850aa", "images": { "coverPoster": "https://p/s", "art": "https://p/wide" } } } },
            { "date": "d", "rating": 4, "message": "Nice", "metadataItem": { "type": "MOVIE", "title": "Heat", "year": 1995, "guid": "plex://movie/5d7768", "images": null } },
            { "date": "d", "metadataItem": { "type": "SEASON", "title": "Season 1", "guid": "plex://season/1" } }]);
        let got = entries(&nodes);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].title.as_str(), got[0].show, got[0].art.as_str(), got[0].episode.as_ref().map(|e| (e.0, e.1))), ("Lost", true, "https://p/wide", Some((2, 1))));
        assert_eq!((got[1].guid.as_str(), got[1].stars, got[1].text.as_str(), got[1].year), ("plex://movie/5d7768", 4.0, "Nice", 1995));
    }
}
