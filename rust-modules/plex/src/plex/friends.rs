//! PlxTizen fork: the account's Plex friends, from Plex's community API (plx-tizen `src/plex/community.ts` `listFriends`), for
//! inviting them to a Watch together room.
use super::account::{discover_read_allowed, AccountClient, COMMUNITY};
use serde_json::Value;

pub struct PlexFriend {
    /// Their Plex user id: the inbox their invites go to.
    pub uuid: String,
    pub name: String,
    pub thumb: String,
}

impl AccountClient {
    /// `None`: Plex didn't answer, or refused.
    pub fn friends(&self) -> Option<Vec<PlexFriend>> {
        let url = format!("{COMMUNITY}/api");
        if !discover_read_allowed(&url) { return None }
        let mut headers = self.headers_for(&url)?;
        headers.push("Content-Type: application/json".to_owned());
        let query = br#"{"query":"query GetAllFriends { allFriendsV2 { user { id username displayName avatar } } }"}"#;
        let answer = plx_net::net::request_evidence(&url, &headers, "POST", Some(query), plx_net::net::API, false, Some(1 << 20), None).ok()?;
        if answer.status != 200 {
            plx_base::eventlog::log(&format!("friends: HTTP {}", answer.status));
            return None;
        }
        read(&answer.body)
    }
}

fn read(body: &[u8]) -> Option<Vec<PlexFriend>> {
    let answer: Value = serde_json::from_slice(body).ok()?;
    let list = answer.get("data")?.get("allFriendsV2")?.as_array()?;
    Some(list.iter().filter_map(|friend| {
        let user = friend.get("user")?;
        let text = |key: &str| user.get(key).and_then(Value::as_str).filter(|t| !t.is_empty()).map(str::to_owned);
        Some(PlexFriend { uuid: text("id")?, name: text("displayName").or_else(|| text("username"))?, thumb: text("avatar").unwrap_or_default() })
    }).collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn friends_are_read_by_the_name_they_show() {
        let body = br#"{"data":{"allFriendsV2":[{"user":{"id":"a1","username":"ana","displayName":"Ana"}},{"user":{"id":"b2","username":"leo","displayName":null}},{"user":{"id":null}}]}}"#;
        let got: Vec<_> = super::read(body).unwrap().into_iter().map(|f| (f.uuid, f.name)).collect();
        assert_eq!(got, [("a1".into(), "Ana".into()), ("b2".into(), "leo".into())]);
        assert!(super::read(br#"{"errors":[{"message":"no"}]}"#).is_none());
    }
}
