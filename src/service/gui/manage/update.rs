use std::time::Duration;

use iced::{
    Event, Task,
    keyboard::{self, key},
};
use url::Url;

use crate::service::{
    audio::{enums::LoopPolicy, structs::AudioProgress},
    gui::{
        App,
        enums::{Action, DownloadState, EventMessage, Page, PlayingState},
        message::Message,
        modal::{Modal, new_playlist::NewPlaylistModal},
        structs::{PlaylistInitData, PlaylistRenderData},
        submit_playlist_url,
        util::{self, delay_task},
    },
    playlist::{enums::PlaylistInitStatus, structs::Tracklist},
};

pub fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::IconFontLoaded(result) => {
            //
            if result.is_err() {
                log::error!("Error loading icon font: {result}")
            }
            Task::none()
        }
        Message::PlaylistURLSubmit(s) => {
            log::info!("playlist url: {}", s);
            // try to create a url
            if let Ok(url) = Url::parse(&s) {
                Task::perform(
                    submit_playlist_url(
                        app.management.id_counter.next(),
                        app.management.playlist_init_id_counter.next(),
                        url,
                        app.communication.playlist_sender.clone(),
                    ),
                    |msg| msg,
                )
            } else {
                Task::none()
            }
        }
        Message::EventRecieved(msg) => {
            match msg {
                EventMessage::InitialPlaylistsInitalized(playlist_data) => {
                    app.general_cache.all_playlist_metadata = playlist_data;
                    // sort the data
                    util::sort_playlist_metadata(&mut app.general_cache.all_playlist_metadata);
                }
                EventMessage::TrackDownloadFinished { id, result } => {
                    // a given track finished downloading.
                    log::info!("Track download finished");
                    // add downloaded track to list and remove it from the downloading tracks list
                    app.general_cache.downloading_track_data.swap_remove(&id);
                    if result.is_ok() {
                        app.general_cache.downloaded_tracks.insert(id);
                    }
                }
                EventMessage::TrackUpdated { track } => {
                    log::info!("track updated in gui");
                    // A track's data just updated. If its in the current playlist, update it for rendering.
                    if let Page::Player { playlist_id } = &app.management.current_page {
                        // a page is currently loaded; ensure there's actually playlist data for this page
                        if let Some(render_data) = app.playlist_render_data.get_mut(playlist_id) {
                            // a playlist is here; update it
                            if let Some(pos) = render_data
                                .owned_playlist
                                .tracks
                                .0
                                .iter()
                                .position(|t| t.id() == track.id())
                            {
                                // replace the current track with the new one
                                log::info!("updating playlist @ gui");
                                render_data.owned_playlist.tracks.0[pos] = track;
                                // update tracklist
                                render_data
                                    .current_tracklist
                                    .replace_tracks(render_data.owned_playlist.tracks.clone());
                            }
                        }
                    }
                }
                EventMessage::DownloadedAlbumsReceived(albums) => {
                    // convert hashmap to vec
                    let mut album_vec = albums.into_values().collect();
                    app.general_cache.all_albums.append(&mut album_vec);
                    // sort albums
                    util::sort_albums(&mut app.general_cache.all_albums);
                }
                EventMessage::AlbumDataDownloaded { album } => {
                    if !app.general_cache.all_albums.contains(&album) {
                        app.general_cache.all_albums.push(album);
                        util::sort_albums(&mut app.general_cache.all_albums);
                    }
                }
                EventMessage::TrackCacheUpdated {
                    tracks_added,
                    tracks_removed,
                } => {
                    if let Some(added_tracks) = tracks_added {
                        // convert hashmap to vec
                        let t_vec: Vec<_> = added_tracks.into_values().collect();
                        app.general_cache.all_tracks.extend(t_vec);
                        // organize
                        util::sort_track_cache(app);
                    }
                    if let Some(removed_tracks) = tracks_removed {
                        for t in removed_tracks.iter() {
                            if let Some(i) = app
                                .general_cache
                                .all_tracks
                                .iter()
                                .position(|s| s.id() == t)
                            {
                                app.general_cache.all_tracks.remove(i);
                            }
                        }
                    }
                }
            };
            Task::none()
        }
        Message::EventBusClosed => {
            log::info!("Event bus closed");
            Task::none()
        }
        Message::TaskFinished(id) => {
            app.communication.active_tasks.remove(&id);
            log::info!("Task with id {id:?} finished");
            Task::none()
        }
        Message::PlaylistInitTaskStarted(task_id, playlist_init_id, handle) => {
            app.communication.active_tasks.insert(task_id, handle);
            let init_data = PlaylistInitData {
                current_init_track_count: Some(0),
                total_track_count: None,
                name: None,
                platform_display_id: None,
            };
            app.playlist_init_data.insert(playlist_init_id, init_data);
            Task::none()
        }
        Message::PlaylistInitStatus { status, id } => {
            // pull data for this init
            let init_data = match app.playlist_init_data.get_mut(&id) {
                Some(d) => d,
                None => return Task::none(),
            };
            let mut end_task = Task::none();
            if !matches!(status, PlaylistInitStatus::Progress { .. }) {
                // Playlist init finished somehow; schedule a removal
                end_task = delay_task(
                    Duration::from_secs(1),
                    Message::RemovePlaylistInitData { init_id: id },
                )
            }
            // handle every type
            match status {
                PlaylistInitStatus::Progress { current, total } => {
                    init_data.current_init_track_count = Some(current);
                    init_data.total_track_count = Some(total);
                }
                PlaylistInitStatus::Complete(metadata) => {
                    app.general_cache.all_playlist_metadata.push(metadata);
                    // sort the data
                    util::sort_playlist_metadata(&mut app.general_cache.all_playlist_metadata);
                }
                PlaylistInitStatus::Fail => {
                    log::info!("received msg that playlist init failed");
                }
                PlaylistInitStatus::Duplicate(metadata) => {
                    log::info!(
                        "received msg that playlist {} was a duplicate",
                        metadata.title
                    );
                }
            }
            end_task
        }
        Message::PlaylistSelect(playlist_metadata) => {
            log::info!("selected metadata: {playlist_metadata:?}");

            // if there's already render data and it isn't unloaded, don't send a request
            if let Some(render_data) = app.playlist_render_data.get(playlist_metadata.id())
                && !matches!(render_data.playing_state, PlayingState::Unloaded)
            {
                log::info!("Loaded playlist already exists; doing nothing");
                util::handle_playlist_load(app, None, playlist_metadata);
                return Task::none();
            }

            let playlist_sender_clone = app.communication.playlist_sender.clone();
            Task::perform(
                util::request_owned_playlist(playlist_metadata.id().clone(), playlist_sender_clone),
                |output| Message::PlaylistSelectAccepted(output.unwrap().unwrap()),
            )
        }
        Message::PlaylistSelectAccepted(owned_playlist) => {
            // change the page + set the current playlist + start 'playing' the playlist
            let task = Task::perform(
                util::play_playlist(
                    owned_playlist.metadata.id().clone(),
                    app.management.id_counter.next(),
                    app.communication.playlist_sender.clone(),
                    None,
                    app.settings.volume,
                ),
                |handle| Message::TaskStarted {
                    handle: handle.unwrap(),
                },
            );

            let current_tracklist = Tracklist::from_owned_playlist_ref(&owned_playlist);
            let new_metadata = owned_playlist.metadata.clone();
            let render_data = PlaylistRenderData {
                playlist_id: owned_playlist.metadata.id().clone(),
                current_track: None,
                owned_playlist: owned_playlist,
                playing_track_loop_policy: LoopPolicy::NoLooping,
                playing_track_progress: AudioProgress::new(Duration::ZERO, Duration::ZERO),
                current_tracklist,
                playing_state: PlayingState::None,
                download_state: DownloadState::Idle,
                scroll_offset: 0.0,
                track_search_text: String::new(),
                editing: false,
            };

            util::handle_playlist_load(app, Some(render_data), new_metadata);

            task
        }
        Message::DownloadedTracklistReceived(tracks) => {
            // add to the list of downloaded tracks
            app.general_cache.downloaded_tracks.extend(tracks);
            Task::none()
        }
        Message::Action(action) => {
            match action {
                Action::Home => {
                    // reset everything player-wise
                    app.management.current_page = Page::Home;
                    // clear any playlist data that is unloaded to save memory
                    app.playlist_render_data
                        .retain(|_, rdata| !matches!(rdata.playing_state, PlayingState::Unloaded));
                    Task::none()
                }
                Action::DownloadPlaylist { playlist_id } => {
                    // send request to playlist service to download
                    let playlist_sender_clone = app.communication.playlist_sender.clone();
                    let next_id = app.management.id_counter.next();
                    // get the current tracklist for this playlist
                    let tracklist = {
                        match &app.management.current_page {
                            Page::Home => {
                                log::info!("Download attempted when in home page");
                                return Task::none();
                            }
                            Page::Player { playlist_id } => {
                                if let Some(rdata) = app.playlist_render_data.get(playlist_id) {
                                    rdata.current_tracklist.clone()
                                } else {
                                    log::info!("Render data not found while in home page??");
                                    return Task::none();
                                }
                            }
                        }
                    };
                    Task::perform(
                        util::download_playlist(
                            playlist_id,
                            playlist_sender_clone.clone(),
                            next_id,
                            tracklist,
                        ),
                        |maybe_msg| {
                            if let Ok(msg) = maybe_msg {
                                msg
                            } else {
                                log::info!(
                                    "Message from download playlist was an error; probably channel dropped"
                                );
                                Message::None
                            }
                        },
                    )
                }
                Action::StopPlaylistDownload { playlist_id } => {
                    let playlist_sender_clone = app.communication.playlist_sender.clone();
                    Task::perform(
                        util::stop_playlist_download(playlist_id.clone(), playlist_sender_clone),
                        |result| {
                            if let Err(e) = result {
                                log::info!(
                                    "An error occured while stopping the playlist download: {}",
                                    e
                                )
                            }
                            Message::PlaylistDownloadCancelStarted { id: playlist_id }
                        },
                    )
                }
                Action::ShufflePlaylist { playlist_id } => {
                    log::info!("shuffle playlist on gui end");
                    let playlist_sender_clone = app.communication.playlist_sender.clone();
                    Task::perform(
                        util::shuffle_playlist(playlist_id.clone(), playlist_sender_clone, None),
                        |result| {
                            if let Ok(tracklist) = result {
                                Message::PlaylistOrderUpdated {
                                    id: playlist_id,
                                    tracklist,
                                }
                            } else {
                                Message::None
                            }
                        },
                    )
                }
                Action::OrganizePlaylist { playlist_id } => {
                    log::info!("organize playlist on gui end");
                    let playlist_sender_clone = app.communication.playlist_sender.clone();
                    Task::perform(
                        util::organize_playlist(playlist_id.clone(), playlist_sender_clone, None),
                        |result| {
                            if let Ok(tracklist) = result {
                                Message::PlaylistOrderUpdated {
                                    id: playlist_id,
                                    tracklist,
                                }
                            } else {
                                Message::None
                            }
                        },
                    )
                }
                Action::ResumeTrack { playlist_id } => {
                    let playlist_sender_clone = app.communication.playlist_sender.clone();
                    Task::perform(
                        util::resume_current_playlist_track(
                            playlist_id.clone(),
                            playlist_sender_clone,
                            None,
                        ),
                        |_result| Message::TrackAudioResumeResult { playlist_id },
                    )
                }
                Action::PauseTrack { playlist_id } => {
                    let playlist_sender_clone = app.communication.playlist_sender.clone();
                    Task::perform(
                        util::pause_current_playlist_track(
                            playlist_id.clone(),
                            playlist_sender_clone,
                        ),
                        |_result| Message::TrackAudioPauseResult { playlist_id },
                    )
                }
                Action::NextTrack { playlist_id } => {
                    let playlist_sender_clone = app.communication.playlist_sender.clone();
                    Task::perform(
                        util::skip_current_playlist_track(
                            playlist_id.clone(),
                            playlist_sender_clone,
                        ),
                        |_result| Message::TrackAudioResumeResult { playlist_id },
                    )
                }
                Action::PreviousTrack { playlist_id } => {
                    let playlist_sender_clone = app.communication.playlist_sender.clone();
                    Task::perform(
                        util::previous_current_playlist_track(
                            playlist_id.clone(),
                            playlist_sender_clone,
                        ),
                        |_result| Message::TrackAudioResumeResult { playlist_id },
                    )
                }
                Action::PlayTrack {
                    playlist_id,
                    track_index,
                } => {
                    let playlist_sender_clone = app.communication.playlist_sender.clone();
                    Task::perform(
                        util::play_track_in_playlist(
                            playlist_id.clone(),
                            playlist_sender_clone,
                            track_index,
                        ),
                        |_result| Message::PlayTrackResult {
                            playlist_id: Some(playlist_id),
                        },
                    )
                }
                Action::SeekAudio {
                    playlist_id,
                    progress,
                } => {
                    // set the internal progress
                    if let Some(render_data) = app.playlist_render_data.get_mut(&playlist_id) {
                        render_data.playing_track_progress.update_progress(progress);
                        // if the playlist is currently playing, pause it
                        let t = if matches!(render_data.playing_state, PlayingState::Playing) {
                            let playlist_sender_clone = app.communication.playlist_sender.clone();
                            return Task::perform(
                                util::pause_current_playlist_track(
                                    playlist_id.clone(),
                                    playlist_sender_clone,
                                ),
                                |_result| Message::TrackAudioPauseResult { playlist_id },
                            );
                        } else {
                            Task::none()
                        };
                        // update playing state
                        render_data.playing_state = PlayingState::Seeking;
                        return t;
                    }
                    Task::none()
                }
                Action::StopSeekingAudio { playlist_id } => {
                    // if the playlist is currently paused, then resume it
                    if let Some(render_data) = app.playlist_render_data.get_mut(&playlist_id) {
                        if !matches!(render_data.playing_state, PlayingState::Playing) {
                            let playlist_sender_clone = app.communication.playlist_sender.clone();
                            return Task::perform(
                                util::resume_current_playlist_track(
                                    playlist_id.clone(),
                                    playlist_sender_clone,
                                    Some(render_data.playing_track_progress.progress()),
                                ),
                                |_result| Message::TrackAudioResumeResult { playlist_id },
                            );
                        }
                    }
                    Task::none()
                }
                Action::LoopTrack { playlist_id } => {
                    // loop button pressed; advance policy to next one
                    if let Some(render_data) = app.playlist_render_data.get_mut(&playlist_id) {
                        let next_policy = render_data.playing_track_loop_policy.next();

                        // send request to playlist service
                        let playlist_sender_clone = app.communication.playlist_sender.clone();
                        let playlist_id_clone = playlist_id.clone();
                        let task = Task::perform(
                            util::set_playlist_loop_policy(
                                playlist_id.clone(),
                                next_policy.clone(),
                                playlist_sender_clone,
                            ),
                            |_r| Message::SetPlaylistLoopPolicyResult {
                                playlist_id: playlist_id_clone,
                            },
                        );

                        render_data.playing_track_loop_policy = next_policy;
                        task
                    } else {
                        Task::none()
                    }
                }
                Action::SetVolume { volume } => {
                    // if the volume here is different, send a req
                    if app.settings.volume != volume {
                        let playlist_sender_clone = app.communication.playlist_sender.clone();
                        app.settings.volume = volume;
                        return Task::perform(
                            util::update_volume_in_playlist_service(volume, playlist_sender_clone),
                            |_r| Message::SetGlobalVolumeResult,
                        );
                    }
                    Task::none()
                }
            }
        }
        Message::DownloadPlaylistStarted {
            id,
            receiver_handle,
        } => {
            log::info!(
                "Download playlist started. Task id: {:?}",
                receiver_handle.id()
            );
            // start the (listening) task
            app.communication
                .active_tasks
                .insert(receiver_handle.id(), receiver_handle);
            // mark this playlist as downloading
            if let Some(render_data) = app.playlist_render_data.get_mut(&id) {
                render_data.download_state = DownloadState::Downloding;
            }
            Task::none()
        }
        Message::DownloadPlaylistEnded { id } => {
            if let Some(render_data) = app.playlist_render_data.get_mut(&id) {
                log::info!("Setting download state to idle");
                render_data.download_state = DownloadState::Idle;
            }
            log::info!("Download ended");
            Task::none()
        }
        Message::PlaylistDownloadCancelStarted { id } => {
            if let Some(render_data) = app.playlist_render_data.get_mut(&id) {
                render_data.download_state = DownloadState::StopPending;
            }
            log::info!("Cancel started");
            Task::none()
        }
        Message::TrackDownloadStarted { id, data } => {
            // a given track started downloading.
            log::info!("track download started");
            app.general_cache.downloading_track_data.insert(id, data);
            Task::none()
        }
        Message::TrackDownloadStatus { id, data } => {
            // A given track's download status updated.
            app.general_cache.downloading_track_data.insert(id, data);
            Task::none()
        }
        Message::PlaylistOrderUpdated { id, tracklist } => {
            log::info!("Playlist order updated");
            if let Some(render_data) = app.playlist_render_data.get_mut(&id) {
                render_data.current_tracklist = tracklist;
                // mark the playlist as playing because thats what happens
                render_data.playing_state = PlayingState::Paused;
            }
            Task::none()
        }
        Message::TrackAudioProgress {
            id: _,
            progress,
            maybe_playlist_id,
        } => {
            if let Some(playlist_id) = maybe_playlist_id
                && let Some(render_data) = app.playlist_render_data.get_mut(&playlist_id)
            {
                // if the user is currently seeking (includes single clicks), ignore this
                if matches!(render_data.playing_state, PlayingState::Seeking)
                    || matches!(render_data.playing_state, PlayingState::Paused)
                {
                    return Task::none();
                }
                render_data.playing_track_progress = progress;
            }
            Task::none()
        }
        Message::TrackAudioStart {
            id,
            maybe_playlist_id,
            start_paused,
        } => {
            log::info!("track audio start");
            if let Some(pid) = maybe_playlist_id {
                if let Some(render_data) = app.playlist_render_data.get_mut(&pid) {
                    // update the playing status
                    if start_paused {
                        render_data.playing_state = PlayingState::Paused;
                    } else {
                        render_data.playing_state = PlayingState::Playing;
                    }
                    if let Some(track) = render_data
                        .owned_playlist
                        .tracks
                        .0
                        .iter()
                        .find(|t| *t.id() == id)
                    {
                        render_data.current_track = Some(track.clone());
                    }
                }
            }
            Task::none()
        }
        Message::TrackAudioEnd {
            id: _,
            maybe_playlist_id,
        } => {
            log::info!("track audio end");
            // remove the loop policy from the playlist this was in if it exists
            if let Some(pid) = &maybe_playlist_id {
                if let Some(render_data) = app.playlist_render_data.get_mut(pid) {
                    render_data.playing_state = PlayingState::None;
                    render_data.playing_track_loop_policy = LoopPolicy::NoLooping;
                    render_data.current_track = None;
                }
            }
            Task::none()
        }
        Message::TaskStarted { handle } => {
            app.communication.active_tasks.insert(handle.id(), handle);
            Task::none()
        }
        Message::TrackAudioPauseResult { playlist_id } => {
            if let Some(render_data) = app.playlist_render_data.get_mut(&playlist_id) {
                render_data.playing_state = PlayingState::Paused;
            }
            Task::none()
        }
        Message::TrackAudioPreviousResult { playlist_id: _ } => Task::none(),
        Message::TrackAudioSkipResult { playlist_id: _ } => Task::none(),
        Message::TrackAudioResumeResult { playlist_id } => {
            // when playing audio seeking cannot happen
            if let Some(render_data) = app.playlist_render_data.get_mut(&playlist_id) {
                render_data.playing_state = PlayingState::Playing;
            }
            Task::none()
        }
        Message::PlayPlaylistEnded { playlist_id } => {
            if let Some(render_data) = app.playlist_render_data.get_mut(&playlist_id) {
                render_data.playing_state = PlayingState::Unloaded;
            }
            Task::none()
        }
        Message::TrackLooped {
            maybe_playlist_id,
            track_id: _,
        } => {
            log::info!("Track looped");
            if let Some(pid) = maybe_playlist_id
                && let Some(render_data) = app.playlist_render_data.get_mut(&pid)
            {
                render_data.playing_track_loop_policy =
                    render_data.playing_track_loop_policy.looped();
            }
            Task::none()
        }
        Message::PlayTrackResult { playlist_id } => {
            if let Some(pid) = playlist_id
                && let Some(render_data) = app.playlist_render_data.get_mut(&pid)
            {
                render_data.playing_state = PlayingState::Playing;
            }
            Task::none()
        }
        Message::TrackSearchTextEdit {
            playlist_id,
            search_text,
        } => {
            if let Some(render_data) = app.playlist_render_data.get_mut(&playlist_id) {
                render_data.track_search_text = search_text
            }
            Task::none()
        }
        // For player tracklist only
        Message::TracklistScrolled {
            playlist_id,
            scrollable_viewport,
        } => {
            if let Some(render_data) = app.playlist_render_data.get_mut(&playlist_id) {
                render_data.scroll_offset = scrollable_viewport.absolute_offset().y;
            }
            Task::none()
        }
        Message::HomeAlbumsScrolled {
            scrollable_viewport,
        } => {
            app.home_albums_widget_data.scrolling_offset = scrollable_viewport.absolute_offset().y;
            Task::none()
        }
        Message::HomeTracksScrolled {
            scrollable_viewport,
        } => {
            app.home_tracks_widget_data.scrolling_offset = scrollable_viewport.absolute_offset().y;
            Task::none()
        }
        Message::HomePlaylistsScrolled {
            scrollable_viewport,
        } => {
            app.home_playlists_widget_data.scrolling_offset =
                scrollable_viewport.absolute_offset().y;
            Task::none()
        }
        Message::SetGlobalVolumeResult => Task::none(),
        Message::SetPlaylistLoopPolicyResult { playlist_id: _ } => Task::none(),
        Message::RemovePlaylistInitData { init_id } => {
            app.playlist_init_data.swap_remove(&init_id);
            Task::none()
        }
        Message::StopPlaylist { playlist_id } => {
            let playlist_sender = app.communication.playlist_sender.clone();
            Task::perform(
                util::stop_playlist(playlist_id.clone(), playlist_sender),
                |r| {
                    if let Err(e) = r {
                        log::error!("An error occured while stopping the playlist: {e}")
                    }
                    Message::ManualPlaylistEnded { playlist_id }
                },
            )
        }
        Message::ManualPlaylistEnded { playlist_id } => {
            // this playlist was stopped by the user. remove any relevant data
            if let Page::Home = app.management.current_page {
                app.playlist_render_data.swap_remove(&playlist_id);
            } else {
                if let Some(d) = app.playlist_render_data.get_mut(&playlist_id) {
                    d.playing_state = PlayingState::Unloaded
                }
            }
            Task::none()
        }
        Message::ModalMessage(mmsg) => {
            if let Some(mut modal) = app.general_cache.active_modal.take() {
                let t = modal.update(app, mmsg.msg);
                app.general_cache.active_modal = Some(modal);
                t
            } else {
                Task::none()
            }
        }
        Message::NewPlaylist => {
            // set the current modal to the new playlist modal,
            // regardless of what was previously there
            app.general_cache.active_modal = Some(Modal::new(NewPlaylistModal::new()));
            Task::none()
        }
        Message::HideModal => {
            // Note: this clears all the modal data
            util::hide_modal(app);
            Task::none()
        }
        Message::SystemEvent(e) => {
            // log::info!("got event: {e:?}");
            match e {
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(key::Named::Escape),
                    ..
                }) => {
                    // Hide modal
                    util::hide_modal(app);
                    Task::none()
                }
                _ => Task::none(),
            }
        }
        Message::Log(log) => {
            // TODO: handle log
            let _ = log;
            Task::none()
        }
        Message::Test => {
            log::info!("Test message!");
            Task::none()
        }
        // TODO: fix tiny memory leak here with storing useless button
        // mouse data
        Message::ButtonMouseData(change) => {
            // modify the data or generate new data
            let mut data = app.button_anim_data.remove(&change.id).unwrap_or_default();
            data.change(change.change);
            app.button_anim_data.insert(change.id, data);
            Task::none()
        }
        Message::None => Task::none(),
    }
}
