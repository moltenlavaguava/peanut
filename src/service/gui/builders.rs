use super::App;
use crate::service::audio::enums::AlbumKind;
use crate::service::file;
use crate::service::file::enums::TrackDownloadState;
use crate::service::gui::enums::{Action, DownloadState, Page, PlayingState};
use crate::service::gui::message::Message;
use crate::service::gui::util::{self, format_duration};
use crate::service::gui::widget_utils::notification::NotificationRenderData;
use crate::service::gui::widget_utils::notification::download::download_notification_list;
use crate::service::gui::widget_utils::notification::init::initialization_notification_list;
use crate::service::gui::widget_utils::notification::playing::playing_notification_list;
use crate::service::gui::widget_utils::page::build_page;
use crate::service::playlist::enums::Artist;
use crate::service::playlist::structs::Track;
use crate::unique_id;
use iced::widget::{self, Column, Image, Row, column, hover, row, space, tooltip};
use iced::{Alignment, Element, Length, Padding};
use peanut_gui_utils::custom_widgets::virtualized_scrollable::VirtualScrollableData;
use peanut_gui_utils::icons;
use peanut_gui_utils::styler::{AbstractWidget, Styler};
use peanut_gui_utils::util::animating::{AnimationContext, animate_button};

// page factory functions
const HOME_WIDGET_SPACING: f32 = 10.0;

const NOTIFICATION_RENDER_DATA: NotificationRenderData = NotificationRenderData {
    side_padding: Padding::new(HOME_WIDGET_SPACING),
    spacing: 4.0,
};

pub fn home<'a>(
    app: &'a App,
    styler: &'a Styler,
    context: &AnimationContext<'a, widget::Id>,
) -> Element<'a, Message> {
    // stylers
    let text = styler.text();
    let button = styler.button();
    let container = styler.container();
    let rule = styler.rule();
    let scrollable = styler.scrollable();
    let notification = styler.notification();

    let title_txt = tooltip(
        text.title("Home"),
        container.home_menu_widget(text.title("Home")),
        tooltip::Position::Right,
    );

    let new_playlist = animate_button(
        |styler| {
            styler
                .button()
                .default_text("New")
                .full()
                .map(|b| b.on_press(Message::NewPlaylist))
        },
        context.button(unique_id!()),
    );
    // let playlist_url = default_text_input(
    //     "Youtube playlist URL",
    //     &app.home_playlists_widget_data.search_text,
    //     theme,
    // )
    // .width(Length::Fill)
    // .on_input(Message::PlaylistTextEdit)
    // .on_paste(Message::PlaylistTextEdit)
    // .on_submit(Message::PlaylistURLSubmit);

    let upper_menu_content = container
        .menu(column![row![title_txt], rule.default(2, true)].spacing(4))
        .padding(
            Padding::new(4.0)
                .horizontal(4.0 + HOME_WIDGET_SPACING)
                .bottom(0.0),
        );

    let playlist_count = app.general_cache.all_playlist_metadata.len();
    let playlists = if playlist_count > 0 {
        let playlists_info = row![
            text.default("Name")
                .map(|t| t.width(Length::FillPortion(5))),
            text.default("Track Count")
                .map(|t| t.width(Length::FillPortion(2))),
            text.default("Length")
                .map(|t| t.width(Length::FillPortion(1))),
            space().width(Length::FillPortion(2)),
        ]
        .spacing(4.0);

        let playlist_data_closure = {
            // clone stylers for this closure
            let text = text.clone();
            let button = button.clone();
            move |i: usize| {
                // get metadata from the cache. this should always exist
                let metadata = app.general_cache.all_playlist_metadata.get(i).unwrap();
                button
                    .track(
                        row![
                            text.default(metadata.title.clone())
                                .map(|t| t.width(Length::FillPortion(5))),
                            text.default(&metadata.track_count)
                                .map(|t| t.width(Length::FillPortion(2))),
                            text.default(util::format_long_duration(&metadata.length))
                                .map(|t| t.width(Length::FillPortion(1))),
                            space().width(Length::FillPortion(2)),
                        ]
                        .width(Length::Fill)
                        .spacing(4.0),
                    )
                    .map(|b| b.on_press(Message::PlaylistSelect(metadata.clone())))
                    .build()
            }
        };

        // make virtualized scrollable
        let scroll = {
            let count = app.general_cache.all_playlist_metadata.len();
            // calculate size of each widget
            let text_height = text.default::<Message>("").height();
            let btn_height = button.track::<Message>("").height();

            let data =
                VirtualScrollableData::new(text_height + btn_height, count, playlist_data_closure);
            scrollable.default_virtualized(data)
        };

        widget::container(column![
            widget::container(playlists_info).padding(Padding::new(4.0)),
            scroll
        ])
    } else {
        widget::container(text.secondary("No playlists downloaded :(").map(|t| {
            t.width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
        }))
    };

    let playlists_header = row![
        text.title("Playlists"),
        space().width(Length::Fill),
        new_playlist
    ];

    let track_count = app.general_cache.all_tracks.len();
    let tracks: Element<_> = if track_count > 0 {
        let tracks_info: Row<Message> = row![
            text.default("Name")
                .map(|t| t.width(Length::FillPortion(6))),
            text.default("Artists")
                .map(|t| t.width(Length::FillPortion(3))),
            space().width(Length::FillPortion(1)),
        ]
        .padding(Padding::ZERO.vertical(4.0));

        let track_data_closure = {
            // clone stylers for this closure
            let button = button.clone();
            let text = text.clone();
            move |i: usize| {
                // get track
                let track = app.general_cache.all_tracks.get(i).unwrap();
                button
                    .invisible_padded(row![
                        text.default(track.title.clone())
                            .map(|t| t.width(Length::FillPortion(6))),
                        text.default(track.artist.clone().artist())
                            .map(|t| t.width(Length::FillPortion(3))),
                        space().width(Length::FillPortion(1)),
                    ])
                    .into()
            }
        };

        // make another virtualized scrollable
        let scroll = {
            let count = app.general_cache.all_tracks.len();

            // calculate size of each widget
            let text_height = text.default::<Message>("").height();
            let btn_height = button.track::<Message>("").height();

            let data =
                VirtualScrollableData::new(text_height + btn_height, count, track_data_closure);
            scrollable.default_virtualized(data)
        };

        widget::container(column![tracks_info, scroll])
            .width(Length::Fill)
            .into()
    } else {
        container
            .main(text.secondary("No tracks found :(").map(|t| {
                t.align_x(Alignment::Center)
                    .width(Length::Fill)
                    .height(Length::Fill)
            }))
            .into()
    };
    let tracks_title = text.title(format!("Tracks ({})", app.general_cache.all_tracks.len()));

    let album_count = app.general_cache.all_albums.len();
    let albums: Element<_> = if album_count > 0 {
        let albums_info: Row<_> = row![
            text.default("Name")
                .map(|t| t.width(Length::FillPortion(5))),
            text.default("Artists")
                .map(|t| t.width(Length::FillPortion(3))),
            space().width(Length::FillPortion(2)),
        ];

        let album_data_closure = {
            // clone stylers for this closure
            let button = button.clone();
            let text = text.clone();
            move |i: usize| {
                // album
                let album = app.general_cache.all_albums.get(i).unwrap();
                let album_artist_string = album.artists.join(", ");
                button
                    .invisible_padded(row![
                        text.default(album.name.clone())
                            .map(|t| t.width(Length::FillPortion(5))),
                        text.default(album_artist_string)
                            .map(|t| t.width(Length::FillPortion(3))),
                        space().width(Length::FillPortion(2)),
                    ])
                    .into()
            }
        };

        // yay more scrollables
        let scroll = {
            let count = app.general_cache.all_albums.len();

            // calculate size of each widget
            let text_height = text.default::<Message>("").height();
            let btn_height = button.track::<Message>("").height();

            let data =
                VirtualScrollableData::new(text_height + btn_height, count, album_data_closure);
            scrollable.default_virtualized(data)
        };

        widget::container(column![albums_info, scroll]).into()
    } else {
        container
            .main(text.secondary("No albums?? what the heck man").map(|t| {
                t.align_x(Alignment::Center)
                    .width(Length::Fill)
                    .height(Length::Fill)
            }))
            .into()
    };
    let albums_title = text.title(format!("Albums ({})", app.general_cache.all_albums.len()));

    let playlist_content = container
        .home_menu_widget(column![playlists_header, playlists])
        .map(|c| c.width(Length::FillPortion(1)));
    let tracks_content = container
        .home_menu_widget(column![tracks_title, tracks])
        .map(|c| c.width(Length::Fill).height(Length::FillPortion(1)));
    let albums_content = container
        .home_menu_widget(column![albums_title, albums])
        .map(|c| c.width(Length::Fill).height(Length::FillPortion(1)));

    let main_content = container.menu(column![
        upper_menu_content,
        row![
            playlist_content,
            column![tracks_content, albums_content]
                .spacing(HOME_WIDGET_SPACING)
                .width(Length::FillPortion(1))
        ]
        .padding(Padding::new(HOME_WIDGET_SPACING))
        .spacing(HOME_WIDGET_SPACING)
    ]);

    // build notifications from all active render data
    let mut notifs = Vec::new();

    notifs.append(&mut download_notification_list(
        &app.general_cache.downloading_track_data,
        &notification,
    ));
    notifs.append(&mut initialization_notification_list(
        &app.playlist_init_data,
        &notification,
    ));
    notifs.append(&mut playing_notification_list(
        &app.playlist_render_data,
        &styler,
    ));

    // Note: notifications added *last* appear at the bottom
    let notifs = if notifs.len() > 0 { Some(notifs) } else { None };
    build_page(
        main_content,
        notifs,
        NOTIFICATION_RENDER_DATA,
        app.general_cache.active_modal.as_ref(),
        app,
        &styler,
        context,
    )
}

pub fn player<'a>(
    app: &'a App,
    styler: &'a Styler,
    context: &AnimationContext<'a, widget::Id>,
) -> Element<'a, Message> {
    // DATA COLLECTION //

    let text = styler.text();
    let button = styler.button();
    let container = styler.container();
    let text_input = styler.text_input();
    let track_overlay = styler.track_overlay();
    let scrollable = styler.scrollable();
    let slider = styler.slider();

    let stylesheet = styler.stylesheet();

    let current_render_data = {
        if let Page::Player { playlist_id } = &app.management.current_page
            && let Some(d) = app.playlist_render_data.get(playlist_id)
        {
            d
        } else {
            return widget::container("Somehow there's no playlist to render here??").into();
        }
    };
    let current_playlist_id = current_render_data.owned_playlist.metadata.id();
    let track_count_digits =
        util::get_u64_digit_count(current_render_data.owned_playlist.track_count() as u64) as usize;

    // PAGE BUILDING //

    // LEFT MENU BAR

    let home_button = button
        .invisible(
            row![
                text.left_menu_bold(icons::LEFT_ARROW,).icon(),
                text.left_menu_bold("Home")
            ]
            .align_y(Alignment::Center),
        )
        .map(|b| b.on_press(Message::Action(Action::Home)));
    let playlists_col = column![text.left_menu_bold("Playlists")]
        // add up to 3 playlists
        .extend(
            util::generate_playlist_list(app)
                .map(|metadata| text.left_menu_sub(&metadata.title).into()),
        );
    let albums_col = column![text.left_menu_bold("Albums")].extend(
        app.general_cache
            .all_albums
            .iter()
            .take(super::ALBUM_DISPLAY_SIZE)
            .map(|album| text.left_menu_sub(&album.name).into()),
    );
    // assemble left menu
    let left_menu = Column::new().width(Length::Fixed(200.0)).spacing(10.0);
    let left_menu = container
        .menu(
            left_menu
                .push(home_button)
                .push(playlists_col)
                .push(albums_col)
                .push(text.left_menu_bold("About")),
        )
        .map(|c| c.height(Length::Fill).padding(Padding::new(5.0)));

    // PLAYLIST INFO (and search bar)

    let title = widget::container(
        text.title(&current_render_data.owned_playlist.metadata.title)
            .map(|t| t.height(Length::Fill)),
    );
    let search_bar = text_input
        .default("Search..", &current_render_data.track_search_text)
        .map(move |ti| {
            ti.on_input({
                let pid = current_playlist_id.clone();
                move |t| Message::TrackSearchTextEdit {
                    playlist_id: pid.clone(),
                    search_text: t,
                }
            })
            .on_paste({
                let pid = current_playlist_id.clone();
                move |t| Message::TrackSearchTextEdit {
                    playlist_id: pid.clone(),
                    search_text: t,
                }
            })
            .width(Length::Fixed(300.0))
        });

    let edit_mode = button
        .invisible_padded(text.secondary(icons::SETTINGS).icon())
        .map(|b| b.height(Length::Fill));

    let playlist_info_search = row![title, edit_mode, space().width(Length::Fill), search_bar];

    // create header for tracks

    const TRACK_CAGEGORY_SPACING: f32 = 2.0;
    const NUM_WIDTH: u16 = 1;
    const NAME_WIDTH: u16 = 8;
    const ARTIST_WIDTH: u16 = 5;
    const LENGTH_WIDTH: u16 = 2;
    const STATUS_WIDTH: u16 = 2;

    let tracks_header = {
        // calculate implicit button padding for header
        let button_padding = stylesheet.track_button().padding.x();

        row![
            text.default("#")
                .map(|t| t.width(Length::FillPortion(NUM_WIDTH))),
            text.default("Name")
                .map(|t| t.width(Length::FillPortion(NAME_WIDTH))),
            text.default("Artist")
                .map(|t| t.width(Length::FillPortion(ARTIST_WIDTH))),
            text.default("Length")
                .map(|t| t.width(Length::FillPortion(LENGTH_WIDTH))),
            text.default("Status")
                .map(|t| t.width(Length::FillPortion(STATUS_WIDTH))),
        ]
        .spacing(TRACK_CAGEGORY_SPACING)
        .padding(Padding::ZERO.vertical(5.0).horizontal(button_padding / 2.0))
    };

    let upper_info = container
        .menu(column![playlist_info_search, tracks_header])
        .map(|c| c.height(Length::Fixed(60.0)));

    // TRACK DATA

    // data retrieval

    let filtered_tracklist: Vec<(usize, &Track)> = current_render_data
        .current_tracklist
        .iter()
        .enumerate()
        .filter(|(_, track)| {
            util::track_contains_search_term(track, &current_render_data.track_search_text)
        })
        .collect();
    let filtered_tracklist_len = filtered_tracklist.len();

    // clone stylers for the closure

    let track_closure = {
        // clone stylers for this closure
        let text = text.clone();
        let button = button.clone();
        let track_overlay = track_overlay.clone();
        move |filtered_index: usize| {
            // copy playlist id for use in the double closure
            let playlist_id = current_playlist_id.clone();
            // gather data
            let (real_index, track) = filtered_tracklist.get(filtered_index).unwrap();
            let real_index = *real_index;

            // create the button
            let artist_name = match &track.artist {
                Artist::Community(name) => name.clone(),
                Artist::Official(names) => names.join(", "),
            };
            let track_length = util::format_duration(&track.length);
            let track_downloaded = app.general_cache.downloaded_tracks.contains(&track.id());
            let track_downloading = app
                .general_cache
                .downloading_track_data
                .contains_key(track.id());
            let track_download_state = if track_downloading {
                TrackDownloadState::Downloading
            } else if track_downloaded {
                TrackDownloadState::Downloaded
            } else {
                TrackDownloadState::NotDownloaded
            };
            // create the button

            // get text type (normal for valid track, secondary for unavailable)
            let text_style = if track.unavailable {
                stylesheet.same_size_secondary_text()
            } else {
                stylesheet.default_text()
            };

            let tb = button
                .track(
                    // double nested row to allow for implicit actions
                    row![
                        // Track index text
                        text.manual(
                            format!("{:0>track_count_digits$}.", real_index.clone() + 1),
                            text_style
                        )
                        .map(|t| t.width(Length::FillPortion(NUM_WIDTH))),
                        // Track title text
                        text.manual(track.title.clone(), text_style)
                            .map(|t| t.width(Length::Fill).width(Length::FillPortion(NAME_WIDTH))),
                        // Track artist text
                        text.manual(artist_name, text_style)
                            .map(|t| t.width(Length::FillPortion(ARTIST_WIDTH))),
                        // Track length text
                        text.manual(track_length, text_style)
                            .map(|t| t.width(Length::FillPortion(LENGTH_WIDTH))),
                        // Track status text
                        text.manual(
                            match track_download_state {
                                TrackDownloadState::NotDownloaded => "",
                                TrackDownloadState::Downloading => "⬇️",
                                TrackDownloadState::Downloaded => "✅",
                            },
                            text_style
                        )
                        .map(|t| t.width(Length::FillPortion(STATUS_WIDTH))),
                    ]
                    .spacing(TRACK_CAGEGORY_SPACING),
                )
                .map(move |b| {
                    b.on_press(Message::Action(Action::PlayTrack {
                        playlist_id: playlist_id.clone(),
                        track_index: real_index as u64,
                    }))
                });

            // add on over controls
            let controls = [
                button.invisible(text.title(icons::SETTINGS).icon()).into(),
                button.invisible(text.title(icons::BLOCK)).into(),
            ];
            let overlay = track_overlay.default(controls);
            hover(tb, overlay).into()
        }
    };

    let track_text_ss = stylesheet.default_text();
    let track_button_ss = stylesheet.track_button();
    let track_entry_height = track_text_ss.text_size + track_button_ss.padding.y();

    // build scrollable
    let tracklist = {
        let data =
            VirtualScrollableData::new(track_entry_height, filtered_tracklist_len, track_closure);
        scrollable.default_virtualized(data)
    };

    // LOWER CONTROLS
    const LOWER_CONTROLS_HEIGHT: f32 = 75.0;

    let volume_icon = if app.settings.volume > 0.66 {
        icons::VOLUME_HIGH
    } else if app.settings.volume > 0.33 {
        icons::VOLUME_MEDIUM
    } else if app.settings.volume > 0.0 {
        icons::VOLUME_LOW
    } else {
        icons::VOLUME_MUTE
    };

    let volume_text = text.default(volume_icon).icon();
    let volume_bar = slider
        .default(0.0..=100.0, app.settings.volume * 100.0, |volume| {
            Message::Action(Action::SetVolume {
                volume: volume / 100.0,
            })
        })
        .map(|s| s.width(Length::Fixed(150.0)));

    let volume_interface = row![volume_text, volume_bar].spacing(5.0);

    // buttons

    let download_button = if let DownloadState::Downloding = current_render_data.download_state {
        animate_button(
            move |styler| {
                styler
                    .button()
                    .default(styler.text().default(icons::STOP_DOWNLOAD).icon())
                    .full()
                    .map(move |b| {
                        let pid = current_playlist_id.clone();
                        b.on_press(Message::Action(Action::StopPlaylistDownload {
                            playlist_id: pid.clone(),
                        }))
                    })
            },
            context.button(unique_id!()),
        )
    } else if let DownloadState::StopPending = current_render_data.download_state {
        animate_button(
            |styler| {
                styler
                    .button()
                    .default(styler.text().default(icons::PENDING))
                    .full()
            },
            context.button(unique_id!()),
        )
    } else {
        animate_button(
            |styler| {
                styler
                    .button()
                    .default(styler.text().default(icons::START_DOWNLOAD).icon())
                    .full()
                    .map(|b| {
                        b.on_press(Message::Action(Action::DownloadPlaylist {
                            playlist_id: current_playlist_id.clone(),
                        }))
                    })
            },
            context.button(unique_id!()),
        )
    };

    let loop_button = animate_button(
        |s| {
            s.button()
                .default(s.text().default(icons::LOOP).icon())
                .full()
                .map(|b| {
                    b.on_press(Message::Action(Action::LoopTrack {
                        playlist_id: current_playlist_id.clone(),
                    }))
                })
        },
        context.button(unique_id!()),
    );
    let shuffle_button = animate_button(
        |s| {
            s.button()
                .default(s.text().default(icons::SHUFFLE).icon())
                .full()
                .map(|b| {
                    b.on_press(Message::Action(Action::ShufflePlaylist {
                        playlist_id: current_playlist_id.clone(),
                    }))
                })
        },
        context.button(unique_id!()),
    );
    let organize_button = animate_button(
        |s| {
            s.button()
                .default(s.text().default(icons::ORGANIZE).icon())
                .full()
                .map(|b| {
                    b.on_press(Message::Action(Action::OrganizePlaylist {
                        playlist_id: current_playlist_id.clone(),
                    }))
                })
        },
        context.button(unique_id!()),
    );
    let previous_button = animate_button(
        |s| {
            s.button()
                .default(s.text().default(icons::PREVIOUS).icon())
                .full()
                .map(|b| {
                    b.on_press(Message::Action(Action::PreviousTrack {
                        playlist_id: current_playlist_id.clone(),
                    }))
                })
        },
        context.button(unique_id!()),
    );
    let next_button = animate_button(
        |s| {
            s.button()
                .default(s.text().default(icons::SKIP))
                .full()
                .map(|b| {
                    b.on_press(Message::Action(Action::NextTrack {
                        playlist_id: current_playlist_id.clone(),
                    }))
                })
        },
        context.button(unique_id!()),
    );
    let play_button = if let PlayingState::Playing = current_render_data.playing_state {
        animate_button(
            |s| {
                s.button()
                    .default(s.text().default(icons::PAUSE).icon())
                    .full()
                    .map(|b| {
                        b.on_press(Message::Action(Action::PauseTrack {
                            playlist_id: current_playlist_id.clone(),
                        }))
                    })
            },
            context.button(unique_id!()),
        )
    } else if matches!(current_render_data.playing_state, PlayingState::Paused)
        || matches!(current_render_data.playing_state, PlayingState::Seeking)
    {
        animate_button(
            |s| {
                s.button()
                    .default(s.text().default(icons::PLAY).icon())
                    .full()
                    .map(|b| {
                        b.on_press(Message::Action(Action::ResumeTrack {
                            playlist_id: current_playlist_id.clone(),
                        }))
                    })
            },
            context.button(unique_id!()),
        )
    } else {
        animate_button(
            |s| {
                s.button()
                    .default(s.text().default(icons::PLAY).icon())
                    .full()
            },
            context.button(unique_id!()),
        )
    };

    // progress bar
    let current_time = current_render_data.playing_track_progress.current();
    let total_time = current_render_data.playing_track_progress.total();

    let current_txt = text.default(format_duration(current_time));
    let total_txt = text.default(format_duration(total_time));

    let current_playlist_id_clone = current_playlist_id.clone();
    let progress_bar_slider = slider
        .default(
            0.0..=100.0,
            current_render_data.playing_track_progress.progress() * 100.0,
            move |progress| {
                Message::Action(Action::SeekAudio {
                    playlist_id: current_playlist_id_clone.clone(),
                    progress: progress / 100.0,
                })
            },
        )
        .map(|s| {
            s.on_release(Message::Action(Action::StopSeekingAudio {
                playlist_id: current_playlist_id.clone(),
            }))
        });

    let progress_bar = row![current_txt, progress_bar_slider, total_txt];

    // building lower middle portion
    let core_buttons = row![
        download_button,
        organize_button,
        previous_button,
        play_button,
        next_button,
        shuffle_button,
        loop_button,
    ];
    let core_and_progress = column![progress_bar, core_buttons].align_x(Alignment::Center);

    let lower_middle = widget::container(core_and_progress).width(Length::FillPortion(1));

    // Left and right share remaining space equally
    // left: album cover, track title, and artist
    let mut left_controls = Row::new().width(Length::FillPortion(1));
    if let Some(track) = &current_render_data.current_track {
        // album cover first
        match &track.album_kind {
            AlbumKind::Album(album) => {
                let album_cover_path = file::util::album_filename_from_id(&album.id());
                if let Ok(path) = album_cover_path {
                    // make image with static size
                    let img = Image::new(path)
                        .width(Length::Fixed(LOWER_CONTROLS_HEIGHT))
                        .height(Length::Fixed(LOWER_CONTROLS_HEIGHT));
                    left_controls = left_controls.push(img);
                }
            }
            _ => {}
        }
        // then other text
        let track_artist = match &track.artist {
            Artist::Community(uploader) => uploader.to_string(),
            Artist::Official(a) => a.join(", "),
        };
        let track_info = widget::container(column![
            text.default(&track.title),
            text.secondary(track_artist)
        ])
        .height(Length::Fill)
        .align_y(Alignment::Center);
        left_controls = left_controls.push(track_info)
    } else {
        left_controls = left_controls
            .push(column![
                text.default("Playlist not loaded"),
                text.secondary(
                    "If this is your first time, download something then come back to this page :D",
                ),
            ])
            .height(Length::Fill)
            .align_y(Alignment::Center);
    }

    let right_controls =
        row![space().width(Length::Fill), volume_interface].width(Length::FillPortion(1));
    let controls = row![left_controls, lower_middle, right_controls]
        .align_y(Alignment::Center)
        .padding(Padding::new(5.0));

    let lower_controls = container.menu(column![controls]).map(|c| {
        c.height(Length::Fixed(LOWER_CONTROLS_HEIGHT))
            .align_y(Alignment::Center)
    });

    // put it all together

    let playlist_and_track_data = column![upper_info, tracklist];
    let upper_portion = row![left_menu, playlist_and_track_data];
    let page = widget::container(column![upper_portion, lower_controls]);

    build_page(
        page,
        None,
        NOTIFICATION_RENDER_DATA,
        app.general_cache.active_modal.as_ref(),
        app,
        &styler,
        context,
    )
}
