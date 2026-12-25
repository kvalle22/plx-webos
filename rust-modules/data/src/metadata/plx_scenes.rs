//! PlxTizen fork: a video without chapters of its own gets "Scenes" (plx-tizen `src/main.ts` `chaptersFor`): one every ten minutes, five for a
//! short video, with the frames the server keeps for the timeline's preview. No frames there: no row, as before.
use super::Chapter;
use plx_plex::plex::{Media, Metadata};

const MINUTE: i64 = 60_000;

/// The item's own chapters, or the scenes of the version being played.
pub(super) fn or_scenes(own: Vec<Chapter>, it: Option<&Metadata>, media: Option<&Media>) -> Vec<Chapter> {
    let Some(part) = media.and_then(|m| m.part.first()).filter(|p| own.is_empty() && !p.indexes.is_empty()) else { return own };
    let length = Some(part.duration).filter(|ms| *ms > 0).or_else(|| it.map(|it| it.duration)).unwrap_or(0);
    let step = if length > 40 * MINUTE { 10 * MINUTE } else { 5 * MINUTE };
    (0..).map(|n| n * step).take_while(|start| *start < length - MINUTE).zip(1..)
        // a little into the scene: its very first frame is often black
        .map(|(start_ms, index)| Chapter { index, start_ms, title: String::new(), thumb: format!("/library/parts/{}/indexes/sd/{}", part.id, (start_ms + 30_000).min(length - 1000)) })
        .collect()
}

impl Chapter {
    /// One of ours, not the file's: it is called "Scene", not "Chapter".
    pub fn is_scene(&self) -> bool { self.thumb.contains("/indexes/sd/") }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn starts(minutes: i64, indexes: &str) -> Vec<i64> {
        let part = plx_plex::plex::MediaPart { id: 7, duration: minutes * MINUTE, indexes: indexes.into(), ..Default::default() };
        or_scenes(Vec::new(), None, Some(&Media { part: vec![part], ..Default::default() })).iter().map(|c| c.start_ms / MINUTE).collect()
    }

    #[test]
    fn scenes_stand_in_for_missing_chapters() {
        assert_eq!(starts(45, "sd"), [0, 10, 20, 30, 40]);
        assert_eq!(starts(22, "sd"), [0, 5, 10, 15, 20]);
        assert_eq!(starts(41, "sd"), [0, 10, 20, 30], "none in the last minute");
        assert_eq!((starts(45, ""), starts(0, "sd")), (vec![], vec![]), "no frames on the server; no length");
        let part = plx_plex::plex::MediaPart { id: 7, duration: 45 * MINUTE, indexes: "sd".into(), ..Default::default() };
        let media = Media { part: vec![part], ..Default::default() };
        let scenes = or_scenes(Vec::new(), None, Some(&media));
        assert_eq!((scenes[1].thumb.as_str(), scenes[1].index, scenes[1].is_scene()), ("/library/parts/7/indexes/sd/630000", 2, true));
        let own = vec![Chapter { index: 1, start_ms: 0, title: "Opening".into(), thumb: "/library/metadata/1/chapterImages/1".into() }];
        assert!(!or_scenes(own, None, Some(&media))[0].is_scene(), "the file's own stay");
    }
}
