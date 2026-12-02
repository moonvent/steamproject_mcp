use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;
use thirtyfour::prelude::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Templates {
    pub version: u32,
    pub name: String,
    pub page: Page,
    pub tabs: BTreeMap<String, Tab>,
    pub fields: BTreeMap<String, Field>,
    pub localization: Localization,
    pub localization_download: LocalizationDownload,
    pub localization_import: Option<LocalizationImport>,
    #[serde(default)]
    pub technical: BTreeMap<String, TechnicalPage>,
    pub achievement_icons: Option<AchievementIcons>,
    pub tag_wizard: Option<TagWizard>,
    pub client_images: Option<ClientImages>,
    pub description_media: Option<DescriptionMedia>,
    pub graphical_assets: Option<GraphicalAssets>,
    pub trailers: Option<Trailers>,
    pub pending_diff: Option<PendingDiff>,
    pub build_review: Option<BuildReview>,
    pub leaderboards: Option<Leaderboards>,
    pub curators: Option<Curators>,
    pub events: Option<Events>,
}
#[derive(Clone, Deserialize, serde::Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Curators {
    pub origin: String,
    pub manage_path: String,
    pub search_path: String,
    pub root: String,
    pub identity: String,
    pub heading: String,
    pub heading_text: String,
    pub offers_table: String,
    pub offers_sent: String,
    pub offers_available: String,
    pub search_link_text: String,
    pub max_offers: u32,
    pub max_copies: u32,
    pub send_path: String,
    pub search_form: String,
    pub term: String,
    pub language: String,
    pub tags: String,
    pub advanced: String,
    pub expander: String,
    pub results: String,
    pub result_rows: String,
    pub offer_form: String,
    pub offer_list: String,
    pub message: String,
    pub send_button: String,
    pub message_maxlength: u32,
    pub term_maxlength: u32,
    pub languages: Vec<String>,
    pub sources: BTreeMap<String, String>,
}
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Events {
    pub origin: String,
    pub path: String,
    pub event_type: u32,
    pub editable_event_types: Vec<u32>,
    pub language_selector: String,
    pub tabs: String,
    pub save: String,
    pub public_url: String,
    pub public_url_label: String,
    pub visual_toggle: String,
    pub visual_toggle_label: String,
    pub visual_toggle_handler: String,
    pub visual_editor: String,
    pub languages: BTreeMap<String, String>,
    pub hide_tags: BTreeMap<String, String>,
    pub sources: BTreeMap<String, String>,
    #[serde(default)]
    pub creation_steps: BTreeMap<String, EventCreationStep>,
}
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct EventCreationStep {
    pub path: String,
    pub heading: String,
    pub identity: String,
    pub selector: String,
    pub label_selector: String,
    pub label: String,
    pub handler: String,
}
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuildReview {
    pub path: String,
    pub root: String,
    pub identity: String,
    pub step: String,
    pub step_title: String,
    pub queue_text: String,
    pub opener: String,
    pub opener_text: String,
    pub opener_handler: String,
    pub dialog: String,
    pub heading: String,
    pub notes: String,
    pub submit: String,
    pub submit_path: String,
    pub submit_text: String,
    pub sources: BTreeMap<String, String>,
    pub assertions: BTreeMap<String, BuildReviewAssertion>,
}
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuildReviewAssertion {
    pub selector: String,
    pub label: String,
}
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct PendingDiff {
    pub path: String,
    pub root: String,
    pub identity: String,
    pub heading: String,
    pub heading_text: String,
    pub button: String,
    pub button_text: String,
    pub handler: String,
    pub output: String,
    pub request_path: String,
    pub scope: String,
    pub no_changes: String,
    pub sources: BTreeMap<String, String>,
}
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Trailers {
    pub root: String,
    pub create_form: String,
    pub list: String,
    pub card: String,
    pub video_drop: String,
    pub thumbnail_drop: String,
    pub thumbnail: String,
    pub save: String,
    pub delete: String,
    pub delete_confirmation: String,
    pub create_path: String,
    pub save_path: String,
    pub categories: BTreeMap<String, String>,
    pub languages: Vec<String>,
    pub sources: BTreeMap<String, String>,
}
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct DescriptionMedia {
    pub widget: String,
    pub nav_id: String,
    pub drop_zone: String,
    pub file_input: String,
    pub input_accept: String,
    pub language_select: String,
    pub asset_prefix: String,
    pub upload_text: String,
    pub clear_text: String,
    pub endpoint_prefix: String,
    pub endpoints: BTreeMap<String, String>,
    pub language_ids: BTreeMap<String, u32>,
    pub uploader_methods: Vec<String>,
    pub extensions: Vec<String>,
    pub max_seconds: f64,
    pub max_bytes: u64,
    pub max_files: usize,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClientImages {
    pub path: String,
    pub root: String,
    pub identity: String,
    pub heading: String,
    pub heading_text: String,
    pub previews: Vec<String>,
    pub action: String,
    pub file: String,
    pub submit: String,
    pub callback: String,
    pub response: String,
    pub convert: String,
    pub max_bytes: u64,
    pub slots: BTreeMap<String, ClientImageSlot>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClientImageSlot {
    pub form: String,
    pub request_type: String,
    pub preview: String,
    pub accept: String,
}
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct TagWizard {
    pub origin: String,
    pub path_prefix: String,
    pub identity: String,
    pub question: String,
    pub title: String,
    pub expected_title: String,
    pub choices: String,
    pub adventure: String,
    pub adventure_label: String,
    pub adventure_click: String,
    pub bootstrap_marker: String,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AchievementIcons {
    pub action: String,
    pub form: String,
    pub file: String,
    pub submit: String,
    pub callback: String,
    pub max_bytes: u64,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechnicalPage {
    pub path: String,
    pub root: String,
    pub table: String,
    pub fetch_path: String,
    pub heading: String,
    pub heading_root: String,
    pub row_prefix: String,
    pub edit_prefix: String,
    pub create_function: String,
    pub edit_function: String,
    pub save: String,
    pub delete: Option<String>,
    pub delete_name_cell: Option<String>,
    pub fields: BTreeMap<String, TechnicalField>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechnicalField {
    pub suffix: String,
    pub tag: String,
    pub input_type: Option<String>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalizationImport {
    pub file: String,
    pub button: String,
    pub button_text: String,
    pub handler_attribute: String,
    pub handler_source: String,
    pub action_path_prefix: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalizationDownload {
    pub format: String,
    pub language: String,
    pub button: String,
    pub button_text: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    #[serde(default = "default_entry_path")]
    pub entry_path: String,
    pub origin: String,
    pub path_prefix: String,
    pub form_selector: String,
    pub save_path_prefix: String,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tab {
    pub nav: String,
    pub content: String,
    pub save: Option<String>,
    #[serde(default)]
    pub read_only: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub tab: String,
    pub selector: String,
    pub tag: String,
    pub input_type: Option<String>,
    pub expected_name: Option<String>,
    pub expected_id: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Localization {
    pub short_value: String,
    pub about_value: String,
    pub current_language: String,
}

pub fn parse(text: &str) -> Result<Templates> {
    let t: Templates = toml::from_str(text).context("Invalid page templates")?;
    if let Some(p) = &t.curators {
        let embedded: toml::Value = toml::from_str(include_str!("../templates/store.toml"))?;
        let expected: Curators = embedded["curators"].clone().try_into()?;
        ensure!(*p == expected, "Untrusted Curator Connect recipe");
    }
    if let Some(p) = &t.graphical_assets {
        let embedded: toml::Value = toml::from_str(include_str!("../templates/store.toml"))?;
        let expected: GraphicalAssets = embedded["graphical_assets"].clone().try_into()?;
        ensure!(
            p.root == expected.root
                && p.base == expected.base
                && p.drop == expected.drop
                && p.preview == expected.preview
                && p.upload == expected.upload
                && p.dialog == expected.dialog
                && p.dialog_title == expected.dialog_title
                && p.confirm_text == expected.confirm_text
                && p.cancel_text == expected.cancel_text
                && serde_json::from_str::<serde_json::Value>(&p.types_json)?
                    == serde_json::from_str::<serde_json::Value>(&expected.types_json)?
                && json!(p.slots) == json!(expected.slots)
                && p.sources.keys().eq(expected.sources.keys()),
            "Untrusted graphical asset recipe"
        );
    }
    if let Some(p) = &t.events {
        ensure!(
            p.origin == "https://steamcommunity.com"
                && p.path == "/games/{app}/partnerevents/edit/"
                && p.event_type == 13
                && p.editable_event_types == [13, 10]
                && p.language_selector == "select"
                && p.tabs == "div.AYShSUpazpQ-[role=button]"
                && p.save == "button.r-oWN5-ZWBY-"
                && p.public_url == "input[readonly]"
                && p.public_url_label == "Event URL when publicly visible:"
                && p.visual_toggle == "label > input[type=checkbox]"
                && p.visual_toggle_label == "Use visual editor"
                && p.visual_toggle_handler == "e=>a(e.currentTarget.checked)"
                && p.visual_editor == "div.ProseMirror[contenteditable=true]"
                && p.languages == ["english","german","french","italian","korean","spanish","schinese","tchinese","russian","thai","japanese","portuguese","polish","danish","dutch","finnish","norwegian","swedish","hungarian","czech","romanian","turkish","brazilian","bulgarian","greek","arabic","ukrainian","latam","vietnamese","","indonesian","malay"].into_iter().enumerate().filter(|(_,code)|!code.is_empty()).map(|(id,code)|(id.to_string(),code.to_owned())).collect()
                && p.hide_tags
                    == BTreeMap::from([
                        ("store".into(), "hide_store".into()),
                        ("library_overview".into(), "hide_library_overview".into()),
                        ("library_detail".into(), "hide_library_detail".into())
                    ])
                && p.sources.contains_key("store.SaveModel")
                && p.sources.contains_key("store.InternalSaveAction")
                && p.sources.keys().collect::<std::collections::BTreeSet<_>>() == toml::from_str::<toml::Value>(include_str!("../templates/store.toml"))?["events"]["sources"].as_table().context("Embedded event sources missing")?.keys().collect::<std::collections::BTreeSet<_>>(),
            "Untrusted event editor recipe"
        );
        ensure!(
            p.creation_steps.len() == 2,
            "Untrusted event creation steps"
        );
        for (key, selector, label_selector, label, handler) in [
            (
                "category",
                "div.EventCategory",
                "div.QmdcYBJFpFQ-",
                "A Game Update",
                "()=>g(e)",
            ),
            (
                "type",
                "div.EventCategory div.xkrQPFDH0LI-",
                "div.BYKv3JMwS54-",
                "Regular Update",
                "()=>this.onCategoryChoice(n)",
            ),
        ] {
            let c = p
                .creation_steps
                .get(key)
                .context("Missing event creation step")?;
            ensure!(
                c.path == "/games/{app}/partnerevents/category/"
                    && c.heading == "Select A Category"
                    && c.identity == "a[href^='https://store.steampowered.com/app/{app}/']"
                    && c.selector == selector
                    && c.label_selector == label_selector
                    && c.label == label
                    && c.handler == handler,
                "Untrusted event creation step {key}"
            );
        }
    }
    if let Some(p) = &t.leaderboards {
        ensure!(
            p.path == "/apps/leaderboards/{app}"
                && p.card == ".leaderboard_info"
                && p.empty_text == "A leaderboard has not been created for this game"
                && p.action == "/apps/editleaderboard/{app}"
                && p.root == "#appFrame .appLeaderboardsDisplay"
                && p.identity == "#appFrame .appName"
                && p.create_form == "#create_leaderboard_form"
                && p.rows == "form[id^='leaderboard_'][id$='_edit_form']"
                && p.submit == "a[href='javascript:SubmitCreateLeaderboard( );']"
                && p.submit_href == "javascript:SubmitCreateLeaderboard( );"
                && p.source
                    .trim_start()
                    .starts_with("function SubmitCreateLeaderboard()")
                && p.fields.len() == 9,
            "Untrusted leaderboard recipe"
        );
        for name in [
            "newName",
            "display_name",
            "limitglobaltopentries",
            "limitrangearounduser",
        ] {
            ensure!(
                p.fields
                    .get(name)
                    .is_some_and(|f| f.kind == "text" && f.options.is_none()),
                "Changed leaderboard text field {name}"
            );
        }
        for (name, options) in [
            ("sortmethod", vec!["1:Ascending", "2:Descending"]),
            (
                "displaytype",
                vec!["1:Numeric", "2:Seconds", "3:Milliseconds"],
            ),
            ("onlytrustedwrites", vec!["0:-", "1:Trusted"]),
            ("onlyfriendsreads", vec!["0:-", "1:Friends"]),
            ("onlyusersinsameparty", vec!["0:-", "1:MMS"]),
        ] {
            ensure!(
                p.fields.get(name).is_some_and(|f| f.kind == "select-one"
                    && f.options
                        .as_ref()
                        .is_some_and(|v| v.iter().map(String::as_str).eq(options.iter().copied()))),
                "Changed leaderboard select field {name}"
            );
        }
    }
    if let Some(p) = &t.build_review {
        ensure!(
            p.path == "/apps/landing/{app}"
                && p.root == ".AdminPageContent"
                && p.identity == "#landingWelcome .appName"
                && p.step == ".releaseStep"
                && p.step_title == "Game Build"
                && p.queue_text == "Your app build is in the review queue."
                && p.opener
                    == "a[onclick=\"showModal('confirm_build_ready_dialog'); return false;\"]"
                && p.opener_text == "Mark as ready for review..."
                && p.opener_handler == "showModal('confirm_build_ready_dialog'); return false;"
                && p.dialog == "#confirm_build_ready_dialog"
                && p.heading == "Mark build ready for review"
                && p.notes == "#confirm_build_ready_dialog_textarea"
                && p.submit == "#confirm_build_ready_submit"
                && p.submit_path == "/apps/markbuildforreview/{app}"
                && p.submit_text == "Update"
                && p.assertions.len() == 4
                && p.sources.len() == 6,
            "Untrusted build-review recipe"
        );
        for (key, selector, label) in [
            (
                "tested_on_another_pc",
                "#confirm_build_ready_li_1",
                "I have tested my game on a different PC",
            ),
            (
                "reviewers_can_access_all_content",
                "#confirm_build_ready_li_2",
                "Steam's review team can access all the game's content",
            ),
            (
                "all_listed_features_implemented",
                "#confirm_build_ready_li_3",
                "My game contains all the features listed on the store page",
            ),
            (
                "all_promised_languages_present",
                "#confirm_build_ready_languages",
                "All promised languages are present in the build",
            ),
        ] {
            ensure!(
                p.assertions
                    .get(key)
                    .is_some_and(|a| a.selector == selector && a.label == label),
                "Changed build-review assertion {key}"
            );
        }
        for name in [
            "MarkBuildReadyForReview",
            "BAllBuildReadyCheckboxesChecked",
            "UpdateBuildReadySubmitState",
            "showModal",
            "onAjaxFail",
            "v_trim",
        ] {
            ensure!(
                p.sources
                    .get(name)
                    .is_some_and(|s| s.trim_start().starts_with(&format!("function {name}("))),
                "Missing reviewed build-review handler {name}"
            );
        }
        ensure!(
            p.sources["MarkBuildReadyForReview"]
                .matches("{sessionid}")
                .count()
                == 1
                && p.sources["MarkBuildReadyForReview"].contains("/apps/markbuildforreview/{app}"),
            "Invalid parameterized build-review handler"
        );
    }
    if let Some(p) = &t.pending_diff {
        ensure!(
            p.path == "/apps/publishing/{app}"
                && p.root == "#appFrame"
                && p.identity == "#appFrame .appName"
                && p.heading == "#appFrame .title2"
                && p.heading_text == "Publish Changes"
                && p.button == "#pre_publish_actions > a[onclick^='DiffApp(']"
                && p.button_text == "View Diffs"
                && p.handler == "DiffApp( {app}, \"technical\" );"
                && p.output == "#appDiff"
                && p.request_path == "/apps/diff/{app}"
                && p.scope == "technical"
                && p.no_changes == "[No changes detected.]"
                && p.sources.len() == 4,
            "Untrusted pending-diff recipe"
        );
        for name in [
            "DiffApp",
            "AppsAjaxRequest",
            "ShowHideDiff",
            "ShowHideOutput",
        ] {
            ensure!(
                p.sources
                    .get(name)
                    .is_some_and(|s| s.trim_start().starts_with(&format!("function {name}("))),
                "Missing reviewed diff handler {name}"
            );
        }
        ensure!(
            p.sources["DiffApp"].contains("\"/apps/diff/\""),
            "Diff handler has an unreviewed read route"
        );
    }
    if let Some(p) = &t.trailers {
        ensure!(
            p.root == "#tab_movies_content"
                && p.create_form == "#CreateMovieForm"
                && p.list == "#trailer_list"
                && p.card == ".movie_group"
                && p.video_drop == ".movie_upload_ui .drag_and_drop"
                && p.thumbnail_drop == ".movie_screenshot .drag_and_drop"
                && p.thumbnail == ".movie_screenshot"
                && p.save == "button[type='submit'][name='trailer_action']"
                && p.delete == ".movie_uploaded_ui button.movie_delete"
                && p.delete_confirmation == "Are you sure you want to delete this trailer?"
                && p.create_path == "/admin/game/moviecreate/"
                && p.save_path == "/admin/game/moviesetdata/"
                && p.categories.keys().map(String::as_str).collect::<Vec<_>>()
                    == ["0", "1", "2", "3", "6"]
                && !p.languages.is_empty(),
            "Untrusted trailer recipe"
        );
        for name in [
            "CreateMovieForApp",
            "SetMovieData",
            "RegisterMovieDragDrop",
            "OnMovieDrop",
            "AddMovieForUpload",
            "UploadToS3",
            "MovieUploadComplete",
            "CheckMovieConvertStatus",
            "SetMovieConvertState",
            "OnMovieScreenshotDrop",
            "LoadImageFilesForUpload",
            "CreateImageReaderOnLoadFunc",
            "OnIndividualImageLoaded",
            "UploadMovieScreenshot",
            "AppendImageToFormData",
            "DataURItoBlob",
            "SetMovieProcessing",
            "SetMovieError",
            "MovieNameChanged",
            "SetRelatedMovieName",
            "UpdateRelatedMovieSelects",
            "ToggleCheckbox",
            "SetFancyCheckboxState",
            "SetFancyCheckboxChecked",
            "SetFancyCheckboxUnchecked",
            "GetFancyCheckboxState",
            "VisibilityCheckboxChanged",
            "ConfirmDeleteTrailer",
        ] {
            ensure!(
                p.sources.get(name).is_some_and(|source| source
                    .trim_start()
                    .starts_with(&format!("function {name}("))),
                "Missing reviewed trailer handler {name}"
            );
        }
        ensure!(p.sources.len() == 28, "Unexpected trailer handlers");
    }
    if let Some(p) = &t.description_media {
        let endpoints: Vec<(&str, &str)> = p
            .endpoints
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        ensure!(
            p.widget == "[data-featuretarget='storeadmin-app-extraassetslist']"
                && p.nav_id == "FeatureTarget_storeadmin-app-extraassetslist"
                && p.drop_zone == ".DragAndDropContainer"
                && p.file_input == "form > input[type='file']"
                && p.input_accept == "image/png, image/jpeg, image/gif, image/webp"
                && p.language_select == "#app_content_short_description__select"
                && p.asset_prefix == "{STEAM_APP_IMAGE}/extras/"
                && p.upload_text == "Upload"
                && p.clear_text == "Clear"
                && p.endpoint_prefix == "/admin/game/"
                && endpoints
                    == [
                        ("strBeginConvert", "ajaxbeginconvertassetasync"),
                        ("strCheckConvertStatus", "ajaxcheckconvertassetsstatus"),
                        ("strCompleteConvert", "ajaxtrytocompleteconvertasset"),
                        ("strGetExtraAssets", "ajaxgetextraassets"),
                        ("strGetUploadUrlForAsset", "ajaxgetuploadurlforasset"),
                    ]
                && p.uploader_methods
                    == [
                        "GetUploadImages",
                        "ClearImages",
                        "DeleteUploadImage",
                        "AddImageForLanguage",
                        "UploadAllImages",
                    ]
                && p.language_ids.iter().map(|(k, v)| (k.as_str(), *v)).eq([
                    ("brazilian", 22), ("bulgarian", 23), ("czech", 19), ("danish", 13), ("dutch", 14), ("english", 0), ("finnish", 15), ("french", 2), ("german", 1), ("greek", 24), ("hungarian", 18), ("indonesian", 30), ("italian", 3), ("japanese", 10), ("koreana", 4), ("latam", 27), ("malay", 31), ("norwegian", 16), ("polish", 12), ("portuguese", 11), ("romanian", 20), ("russian", 8), ("schinese", 6), ("spanish", 5), ("swedish", 17), ("tchinese", 7), ("thai", 9), ("turkish", 21), ("ukrainian", 26), ("vietnamese", 28),
                ])
                && p.extensions == ["mp4", "webm"]
                && p.max_seconds == 12.0
                && p.max_bytes == 200_000_000
                && (1..=40).contains(&p.max_files),
            "Untrusted description media recipe"
        );
    }
    if let Some(p) = &t.client_images {
        ensure!(
            p.path == "/apps/clientimages/{app}"
                && p.root == "#appFrame"
                && p.identity == ".appName"
                && p.heading == "#appFrame h2"
                && p.heading_text == "Client Images, Icons and Other Assets"
                && p.previews == ["#appIco", "#appIcon", "#appIconMedium", "#appIconFull"]
                && p.action == "/images/upload"
                && p.callback == "ImageUploadCallback"
                && p.file == "input[type='file'][name='image']"
                && p.submit == "input[type='submit'][value='Upload']"
                && p.convert == "#addappicon"
                && p.response == "#upload_response"
                && p.max_bytes == 3_000_000
                && p.slots.len() == 2,
            "Untrusted client image recipe"
        );
        for (key, form, kind, preview, accept) in [
            (
                "shortcut",
                "#client_icon_upload_form",
                "clienticon",
                "#appIco",
                ".png,.ico,image/x-icon",
            ),
            (
                "app",
                "#icon_upload_form",
                "icon",
                "#appIconFull",
                ".png,.jpg,.jpeg,image/png,image/jpeg",
            ),
        ] {
            let slot = p.slots.get(key).context("Missing client image slot")?;
            ensure!(
                slot.form == form
                    && slot.request_type == kind
                    && slot.preview == preview
                    && slot.accept == accept,
                "Untrusted client image slot"
            );
        }
    }
    if let Some(p) = &t.tag_wizard {
        ensure!(
            p.origin == "https://partner.steamgames.com"
                && p.path_prefix == "/taxonomy/tagwizard/"
                && p.identity == ".appName"
                && p.bootstrap_marker == "initSurvey(",
            "Untrusted Tag Wizard recipe"
        );
    }
    if let Some(p) = &t.achievement_icons {
        ensure!(
            p.action == "/images/uploadachievement"
                && p.form == "form[enctype='multipart/form-data']"
                && p.file == "input[type='file'][name='image']"
                && p.submit == "input[type='submit'][value='Upload']"
                && p.callback == "AchievementImageUploadCallbackClosure"
                && p.max_bytes == 3_000_000,
            "Untrusted achievement icon upload recipe"
        );
    }
    if let Some(p) = &t.localization_import {
        ensure!(
            p.action_path_prefix == "/admin/game/uploadloc/"
                && p.handler_attribute == "SetFormAction('uploadloc');"
                && p.button_text == "Upload Localization"
                && p.handler_source
                    == "function SetFormAction( action ) { $( 'gameform' ).action = 'https://partner.steamgames.com/admin/game/' + action + '/{item_id}'; }",
            "Untrusted localization import route or handler"
        );
    }
    ensure!(t.version == 1, "Unsupported template version {}", t.version);
    ensure!(
        t.page.origin == "https://partner.steamgames.com"
            && t.page.path_prefix == "/admin/game/edit/"
            && t.page.entry_path == "/admin/game/editbyappid/"
            && t.page.save_path_prefix == "/admin/game/save/",
        "Untrusted page origin or form route in template"
    );
    for (section, p) in &t.technical {
        if let Some(selector) = &p.delete_name_cell {
            ensure!(
                section == "stats" && selector == "td:nth-child(3)",
                "Untrusted stat deletion name-cell recipe"
            );
        }
        if let Some(selector) = &p.delete {
            ensure!(
                selector == "input[type='submit'][value='Delete']",
                "Untrusted technical deletion recipe"
            );
        }
        let (root, table, fetch, heading, row, edit, create_fn, edit_fn) = match section.as_str() {
            "stats" => (
                "#appStatDisplay",
                "#statTable",
                "/apps/fetchstats/{app}",
                "Stats Configuration",
                "s",
                "stat",
                "PerformNewStat",
                "EditStat",
            ),
            "achievements" => (
                "#appAchievementDisplay",
                "#achievementTable",
                "/apps/fetchachievements/{app}",
                "Achievement Configuration",
                "a",
                "ach",
                "PerformNewAchievement",
                "EditAchievement",
            ),
            _ => anyhow::bail!("Unknown technical page"),
        };
        ensure!(
            p.path == format!("/apps/{section}/{{app}}")
                && p.root == root
                && p.table == table
                && p.fetch_path == fetch
                && p.heading == heading
                && p.heading_root == "#appFrame"
                && p.row_prefix == row
                && p.edit_prefix == edit
                && p.create_function == create_fn
                && p.edit_function == edit_fn
                && p.save == "input[type='submit'][value='Save']",
            "Untrusted technical page recipe"
        );
    }
    for f in t.fields.values() {
        ensure!(t.tabs.contains_key(&f.tab), "Field refers to unknown tab");
    }
    Ok(t)
}
pub fn load() -> Result<Templates> {
    if let Some(path) = std::env::var_os("STEAMPROJECT_TEMPLATES") {
        return parse(
            &std::fs::read_to_string(path).context("Cannot read STEAMPROJECT_TEMPLATES")?,
        );
    }
    // Checkout files can be edited without rebuilding; installed binaries carry a fallback.
    let local = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/store.toml");
    if local.is_file() {
        return parse(&std::fs::read_to_string(local)?);
    }
    parse(include_str!("../templates/store.toml"))
}
pub async fn page(driver: &WebDriver, app: u32) -> Result<()> {
    let t = load()?;
    let result: Result<()> = async {
        let url = driver.current_url().await?;
        ensure!(
            url.origin().ascii_serialization() == t.page.origin
                && url.path().starts_with(&t.page.path_prefix),
            "Template mismatch: not the expected Steamworks editor page"
        );
        let form = unique(driver, &t.page.form_selector).await?;
        let action = form
            .attr("action")
            .await?
            .context("Template mismatch: form has no action")?;
        let action = url.join(&action)?;
        ensure!(
            action.origin().ascii_serialization() == t.page.origin
                && action.path().starts_with(&t.page.save_path_prefix),
            "Template mismatch: unexpected Save endpoint"
        );
        let page_id = url
            .path()
            .trim_start_matches(&t.page.path_prefix)
            .trim_matches('/');
        let save_id = action
            .path()
            .trim_start_matches(&t.page.save_path_prefix)
            .trim_matches('/');
        ensure!(
            !page_id.is_empty()
                && page_id.bytes().all(|c| c.is_ascii_digit())
                && page_id == save_id,
            "Template mismatch: editor and Save endpoint IDs differ"
        );
        let actual = driver.execute("return window.g_AppId;", vec![]).await?;
        ensure!(
            actual.json().as_u64() == Some(app.into()),
            "Wrong AppID: expected {app}, got {}",
            actual.json()
        );
        for name in ["basic", "description"] {
            let tab = t.tabs.get(name).context("Missing core tab template")?;
            unique(driver, &tab.nav).await?;
            unique(driver, &tab.content).await?;
        }
        Ok(())
    }
    .await;
    crate::recording::event(
        "template.page",
        json!({"version":t.version,"template":t.name,"valid":result.is_ok()}),
    )?;
    result
}
pub async fn unique(driver: &WebDriver, selector: &str) -> Result<WebElement> {
    let elements = driver.find_all(By::Css(selector)).await?;
    ensure!(
        elements.len() == 1,
        "Template mismatch: expected one element for {selector}, found {}",
        elements.len()
    );
    Ok(elements[0].clone())
}
pub async fn field(driver: &WebDriver, key: &str) -> Result<WebElement> {
    let t = load()?;
    let f = t
        .fields
        .get(key)
        .with_context(|| format!("No field template for {key}"))?;
    let tab = t.tabs.get(&f.tab).context("Unknown field tab")?;
    let result=driver.execute(r#"
        const [container,selector,tag,type,name,id]=arguments;
        const roots=document.querySelectorAll(container);
        if(roots.length!==1)throw new Error('Template mismatch: field container');
        const found=roots[0].querySelectorAll(selector);
        if(found.length!==1)throw new Error('Template mismatch: field is missing or ambiguous');
        const e=found[0];
        if(e.tagName.toLowerCase()!==tag||(type&&e.type!==type)||(name&&e.name!==name)||(id&&e.id!==id))throw new Error('Template mismatch: field semantics changed');
        return e;
    "#,vec![json!(tab.content),json!(f.selector),json!(f.tag),json!(f.input_type),json!(f.expected_name),json!(f.expected_id)]).await;
    crate::recording::event(
        "template.field",
        json!({"field":key,"version":t.version,"valid":result.is_ok()}),
    )?;
    Ok(result?.element()?)
}
pub async fn localized(
    driver: &WebDriver,
    language: &str,
) -> Result<(WebElement, WebElement, WebElement)> {
    ensure!(
        !language.is_empty() && language.bytes().all(|c| c.is_ascii_lowercase()),
        "Invalid language"
    );
    let t = load()?;
    let short = unique(
        driver,
        &t.localization.short_value.replace("{language}", language),
    )
    .await?;
    let about = unique(
        driver,
        &t.localization.about_value.replace("{language}", language),
    )
    .await?;
    for e in [&short, &about] {
        ensure!(
            e.tag_name().await? == "input" && e.attr("type").await?.as_deref() == Some("hidden"),
            "Template mismatch: localized backing field changed"
        );
    }
    let current = unique(driver, &t.localization.current_language).await?;
    Ok((short, about, current))
}
pub async fn save_button(driver: &WebDriver, tab: &str) -> Result<WebElement> {
    let t = load()?;
    let tab = t.tabs.get(tab).context("No tab template")?;
    ensure!(!tab.read_only, "Template forbids writes on this tab");
    let selector = tab
        .save
        .as_ref()
        .context("This tab has no reviewed Save recipe")?;
    let root = unique(driver, &tab.content).await?;
    let elements = root.find_all(By::Css(selector)).await?;
    let mut visible = Vec::new();
    for e in elements {
        if e.is_displayed().await? {
            visible.push(e);
        }
    }
    ensure!(
        visible.len() == 1,
        "Template mismatch: Save button missing or ambiguous"
    );
    let e = &visible[0];
    ensure!(
        e.tag_name().await? == "input" && e.attr("type").await?.as_deref() == Some("submit"),
        "Template mismatch: Save control changed"
    );
    let label = e.value().await?.unwrap_or_default();
    ensure!(
        matches!(label.as_str(), "Save" | "Save Changes"),
        "Unexpected submission control"
    );
    Ok(e.clone())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_redirected_form_origin() {
        let changed = include_str!("../templates/store.toml")
            .replace("https://partner.steamgames.com", "https://example.invalid");
        assert!(parse(&changed).is_err());
    }
    #[test]
    fn rejects_technical_write_routes_as_read_recipes() {
        let changed = include_str!("../templates/store.toml")
            .replace("/apps/fetchstats/{app}", "/apps/deletestat/{app}");
        assert!(parse(&changed).is_err());
    }
    #[test]
    fn accepts_store_only_custom_templates() {
        let text = include_str!("../templates/store.toml")
            .split("# Reviewed against the legacy editor")
            .next()
            .unwrap();
        assert!(parse(text).unwrap().technical.is_empty());
    }
    #[test]
    fn rejects_unknown_template_version() {
        let changed =
            include_str!("../templates/store.toml").replacen("version = 1", "version = 99", 1);
        assert!(parse(&changed).is_err());
    }
}

pub fn reference_key<'a>(t: &'a Templates, tab: &str, reference: &str) -> Option<&'a str> {
    let (kind, key) = reference.split_once(':')?;
    t.fields
        .iter()
        .find(|(_, f)| {
            f.tab == tab
                && match kind {
                    "id" => f.expected_id.as_deref() == Some(key),
                    "name" => f.expected_name.as_deref() == Some(key),
                    _ => false,
                }
        })
        .map(|(k, _)| k.as_str())
}
pub async fn by_reference(driver: &WebDriver, tab: &str, reference: &str) -> Result<WebElement> {
    let t = load()?;
    let key = reference_key(&t, tab, reference).context(
        "No reviewed field template for this reference; inspect and add a recipe before editing",
    )?;
    field(driver, key).await
}

fn default_entry_path() -> String {
    "/admin/game/editbyappid/".into()
}

#[cfg(test)]
mod localization_import_recipe_tests {
    #[test]
    fn rejects_import_publication_routes_and_changed_handler_source() {
        let source = include_str!("../templates/store.toml");
        assert!(super::parse(source).is_ok());
        assert!(
            super::parse(&source.replace("/admin/game/uploadloc/", "/admin/game/publish/"))
                .is_err()
        );
        assert!(super::parse(&source.replace("+ action +", "+ 'publish' +")).is_err());
    }
}

#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Leaderboards {
    pub card: String,
    pub empty_text: String,
    pub path: String,
    pub action: String,
    pub root: String,
    pub identity: String,
    pub create_form: String,
    pub rows: String,
    pub submit: String,
    pub submit_href: String,
    pub source: String,
    pub fields: BTreeMap<String, LeaderboardField>,
}
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct LeaderboardField {
    pub kind: String,
    pub options: Option<Vec<String>>,
}

#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphicalAssets {
    pub root: String,
    pub base: String,
    pub drop: String,
    pub preview: String,
    pub upload: String,
    pub types_json: String,
    pub dialog: String,
    pub dialog_title: String,
    pub confirm_text: String,
    pub cancel_text: String,
    pub slots: BTreeMap<String, GraphicalSlot>,
    pub sources: BTreeMap<String, String>,
}

#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphicalSlot {
    pub selector: String,
    pub image_type: String,
    pub width: u32,
    pub height: u32,
    pub rules: Vec<String>,
}
