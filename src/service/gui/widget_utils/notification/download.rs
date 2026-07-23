use indexmap::IndexMap;

use crate::service::{
    gui::{
        message::Message,
        styler::{AbstractNotification, NotificationStyler},
        util::truncate_with_ellipsis,
    },
    id::structs::Id,
    playlist::structs::TrackDownloadData,
};

/// Prebuilds a notification for showing actively downloading tracks.
pub fn download_notification<'a>(
    track_download_data: &TrackDownloadData,
    notification_styler: &NotificationStyler<'a>,
) -> AbstractNotification<'a, Message> {
    const MAX_TRACK_CHARS: usize = 35;
    let shortened_track_title =
        truncate_with_ellipsis(&track_download_data.track.title, MAX_TRACK_CHARS);
    let text = format!("Downloading {}", shortened_track_title);
    notification_styler.text_with_progress(
        text,
        0.0..=100.0,
        track_download_data.progress.unwrap_or(0.0),
    )
}

/// Creates a list of download notifications.
pub fn download_notification_list<'a>(
    downloading_track_data: &IndexMap<Id, TrackDownloadData>,
    notification_styler: &NotificationStyler<'a>,
) -> Vec<AbstractNotification<'a, Message>> {
    downloading_track_data
        .iter()
        .map(|(_, tdata)| download_notification(&tdata, notification_styler))
        .collect()
}
