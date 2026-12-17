/// Creates a unique id on each call. Just helps with the
/// boilerplate of using a static id.
///
/// **Important:** only valid for static widgets. If used
/// in any kind of dynamic setting, the same id would be
/// retrieved over and over.
///
/// To use, put in place where any widget id is needed. New ids are only
/// generated from unique calls to this macro (ie. not in a loop or in a fn).
#[macro_export]
macro_rules! unique_id {
    () => {{
        static ID: std::sync::LazyLock<iced::widget::Id> =
            std::sync::LazyLock::new(iced::widget::Id::unique);

        ID.clone()
    }};
}
