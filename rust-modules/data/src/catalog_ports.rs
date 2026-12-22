//! Catalog worker transport; the store never calls these methods while stepping.
use crate::catalog::CatalogIo;
use crate::watchlist::WatchlistAuth;
use plx_plex::plex::account::AccountClient;
use plx_plex::plex::watchlist::{CatalogItem, WatchlistError};
pub struct LiveCatalogIo;
impl CatalogIo for LiveCatalogIo {
    fn fetch(&self, auth: &WatchlistAuth, hex: &str) -> Result<CatalogItem, WatchlistError> {
        let client = AccountClient::new(&auth.client_id, Some(&auth.credential));
        let mut transport = client.watchlist_transport();
        let mut item = client.catalog_item(hex, &mut transport)?;
        // PlxTizen fork: the page says where else to watch; no answer costs that row alone
        item.more.places = client.catalog_places(hex, &mut transport).unwrap_or_default();
        Ok(item)
    }
    fn today(&self) -> Option<String> {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
        Some(crate::watchlist::ymd_of_unix_days((secs / 86_400) as i64))
    }
}
