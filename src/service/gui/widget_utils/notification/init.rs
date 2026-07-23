use crate::service::gui::message::Message;
use crate::service::gui::structs::{PlaylistInitData, PlaylistInitId};
use crate::service::gui::styler::{AbstractNotification, NotificationStyler};

use indexmap::IndexMap;

/// Prebuilds a notification for showing actively downloading (initializing) playlists.
pub fn initialization_notification<'a>(
    playlist_init_data: &PlaylistInitData,
    notification_styler: &NotificationStyler<'a>,
) -> AbstractNotification<'a, Message> {
    let text = if let Some(ct) = playlist_init_data.current_init_track_count
        && let Some(tt) = playlist_init_data.total_track_count
    {
        format!("Loading Playlist... ({}/{})", ct, tt)
    } else {
        format!("Loading Playlist... (Collecting data)")
    };
    let bar_progress = {
        let ct = match playlist_init_data.current_init_track_count {
            Some(v) => v,
            None => 0,
        };
        let tt = match playlist_init_data.total_track_count {
            Some(v) => v,
            None => 1,
        };
        (ct as f32) / (tt as f32)
    };
    notification_styler.text_with_progress(text, 0.0..=100.0, bar_progress * 100.0)
}

pub fn initialization_notification_list<'a>(
    playlist_init_data: &'a IndexMap<PlaylistInitId, PlaylistInitData>,
    notification_styler: &NotificationStyler<'a>,
) -> Vec<AbstractNotification<'a, Message>> {
    playlist_init_data
        .iter()
        .map(|(_, idata)| initialization_notification(idata, notification_styler))
        .collect()
}
