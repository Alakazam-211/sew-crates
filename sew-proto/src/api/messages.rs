//! Messages, reactions, references and threads.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::api::extras::{Poll, PollInput};
use crate::api::media::{CustomEmojiRef, LinkPreview};
use crate::error::{Validate, ValidationError};
use crate::http::{Nonce, Patch};
use crate::id::{Id, IdList};
use crate::limits::{
    FORWARD_BODY_MAX_BYTES, MESSAGE_BODY_MAX_BYTES, PAGE_LIMIT_DEFAULT, PAGE_LIMIT_MAX,
};
use crate::time::Timestamp;

/// Since 0.11.5: the feature flag of `GET /api/v1/messages/{id}` (one [`Message`], under the
/// history read rule; listed in [`crate::mgmt::FEATURES`]).
pub const FEATURE_MESSAGE_GET: &str = "message_get";

/// Since 0.11.8: the feature flag of previews the sender supplies (`link_preview` on
/// [`CreateMessageWithPreviewRequest`] and [`EditMessageWithPreviewRequest`],
/// [`Message::sender_preview`]; listed in [`crate::mgmt::FEATURES`]).
pub const FEATURE_SENDER_LINK_PREVIEWS: &str = "sender_link_previews";

/// Longest Unicode emoji value in bytes.
pub const EMOJI_VALUE_MAX_BYTES: usize = 64;
/// Longest custom emoji name in bytes.
pub const EMOJI_NAME_MAX_BYTES: usize = 64;

/// An emoji on a reaction: Unicode or a custom emoji.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Emoji {
    /// A Unicode emoji.
    Unicode {
        /// The emoji text, for example `👍`.
        value: String,
    },
    /// A custom emoji.
    Custom {
        /// The emoji id.
        id: Id,
        /// The emoji name, for example `party`.
        name: String,
        /// An animated GIF.
        #[serde(default)]
        animated: bool,
        /// Signed image URL; absent when not available.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        url: Option<String>,
        /// `false` once the emoji is deleted. Old payloads read as `true`.
        #[serde(default = "yes")]
        available: bool,
    },
    /// A kind this build does not know.
    #[serde(other)]
    #[schemars(skip)]
    Unknown,
}

fn yes() -> bool {
    true
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// An emoji in a request: Unicode or a custom emoji.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EmojiInput {
    /// A Unicode emoji.
    Unicode {
        /// The emoji text.
        value: String,
    },
    /// A custom emoji.
    Custom {
        /// The emoji id.
        id: Id,
        /// The emoji name.
        name: String,
    },
}

impl Validate for EmojiInput {
    fn validate(&self) -> Result<(), ValidationError> {
        match self {
            EmojiInput::Unicode { value } => {
                if value.is_empty() || value.len() > EMOJI_VALUE_MAX_BYTES {
                    return Err(ValidationError::invalid(
                        "value",
                        format!("value must be 1–{EMOJI_VALUE_MAX_BYTES} bytes"),
                    ));
                }
            }
            EmojiInput::Custom { name, .. } => {
                if name.is_empty() || name.len() > EMOJI_NAME_MAX_BYTES {
                    return Err(ValidationError::invalid(
                        "name",
                        format!("name must be 1–{EMOJI_NAME_MAX_BYTES} bytes"),
                    ));
                }
            }
        }
        Ok(())
    }
}

/// One emoji's reaction count on a message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReactionSummary {
    /// The emoji.
    pub emoji: Emoji,
    /// How many members reacted with it.
    pub count: u32,
    /// Whether the viewer reacted with it.
    pub me: bool,
}

/// Who a message mentions, after expansion rules.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MentionTargets {
    /// Mentioned members.
    pub members: Vec<Id>,
    /// Mentioned roles.
    pub roles: Vec<Id>,
    /// Mentioned user groups.
    pub groups: Vec<Id>,
    /// `@channel` (or an alias).
    pub channel: bool,
    /// `@here`.
    pub here: bool,
}

unit_enum! {
    /// How a message refers to another.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
    pub enum ReferenceKind {
        /// An inline reply.
        Reply = "reply",
        /// A quote.
        Quote = "quote",
        /// A forward.
        Forward = "forward",
    }
}

unit_enum! {
    /// Why a tombstone is one, when it is not the usual delete (`Message.deleted_reason`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
    pub enum DeletedReason {
        /// Deleted with its author's account (an account erase). Clients may show "Deleted
        /// with the account".
        Erased = "erased",
    }
}

/// A message's reference to another message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MessageReference {
    /// Reply, quote or forward.
    pub kind: ReferenceKind,
    /// The referenced message.
    pub message_id: Id,
    /// Its channel.
    pub channel_id: Id,
}

/// A file attached to a message.
///
/// `id` = the upload id = the attachment id. URLs are signed, path-absolute and valid for
/// 55–60 minutes (`url_expires_at`); every render inside one 5-minute window gives the same
/// strings. `width`/`height` are the displayed size (after EXIF orientation) of an image or the
/// poster frame of a video.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct Attachment {
    /// The attachment id.
    pub id: Id,
    /// The file name.
    pub filename: String,
    /// The stored (sniffed) MIME type, not the served one.
    pub content_type: String,
    /// Size in bytes.
    pub size: u64,
    /// Signed download URL.
    pub url: String,
    /// Signed thumbnail URL (images, and video posters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_url: Option<String>,
    /// Image or video width in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Image or video height in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The kind (older payloads without it read as `other`).
    #[serde(default)]
    pub kind: crate::api::files::FileKind,
    /// Served `inline` (only sniffed image, video and audio types).
    #[serde(default)]
    pub inline: bool,
    /// An animated GIF or WebP.
    #[serde(default)]
    pub animated: bool,
    /// A thumbnail or poster is still being made; `attachments_updated` follows.
    #[serde(default)]
    pub media_pending: bool,
    /// Signed large-preview URL (images wider than 1,920 px, BMP, TIFF).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_url: Option<String>,
    /// Signed poster-frame URL (videos, when the server has `ffmpeg`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poster_url: Option<String>,
    /// When the signed URLs stop working (absent in older payloads).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url_expires_at: Option<Timestamp>,
}

impl Attachment {
    /// An `Attachment` with its required fields: every count 0, every flag `false`, the
    /// other fields at their serde defaults and every optional field unset.
    pub fn new(
        id: Id,
        filename: impl Into<String>,
        content_type: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Attachment {
            id,
            filename: filename.into(),
            content_type: content_type.into(),
            size: 0,
            url: url.into(),
            thumbnail_url: None,
            width: None,
            height: None,
            kind: Default::default(),
            inline: false,
            animated: false,
            media_pending: false,
            preview_url: None,
            poster_url: None,
            url_expires_at: None,
        }
    }
}

/// A thread's summary, carried on its root message and in `thread_updated`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ThreadSummary {
    // Where the thread is.
    /// Its channel.
    pub channel_id: Id,
    /// The root message.
    pub root_id: Id,
    // The viewer's relation to it.
    /// Whether the viewer follows the thread.
    pub following: bool,
    // Its activity.
    /// When the newest reply was posted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_reply_at: Option<Timestamp>,
    /// The newest reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_reply_id: Option<Id>,
    /// Number of replies.
    pub reply_count: u32,
    // How current this summary is.
    /// The channel seq this summary is current as of; set in `thread_updated` events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq: Option<u64>,
}

/// The snapshot a forward copies: the origin's text at forward time, sealed under
/// the target channel's key. Source edits and deletes never change it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ForwardedMessage {
    /// The origin message.
    pub message_id: Id,
    /// Its channel.
    pub channel_id: Id,
    /// Its author.
    pub author_id: Id,
    /// Its body at forward time.
    pub body: String,
    /// When the origin was posted.
    pub created_at: Timestamp,
}

unit_enum! {
    /// Where an assistant's on-behalf post stands with its person.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
    pub enum OnBehalfApprovalState {
        /// Not answered yet (every new on-behalf post).
        Pending = "pending",
        /// The person approved it.
        Approved = "approved",
        /// The person declined it.
        Declined = "declined",
    }
}

/// The approval state of an assistant's on-behalf post. Additive: the post shows at
/// once whatever the state, and old clients ignore the field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OnBehalfApproval {
    /// `pending`, `approved` or `declined`.
    pub state: OnBehalfApprovalState,
    /// Who set it (the person in `on_behalf_of`); absent while pending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<Id>,
    /// When it was last set; absent while pending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Timestamp>,
}

/// Body of `POST /api/v1/messages/{id}/on-behalf-approval`: the person named in
/// `on_behalf_of`, from their own session, approves or declines the post. `pending` cannot be
/// set again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetOnBehalfApprovalRequest {
    /// `approved` or `declined`.
    pub state: OnBehalfApprovalState,
}

impl Validate for SetOnBehalfApprovalRequest {
    fn validate(&self) -> Result<(), ValidationError> {
        match self.state {
            OnBehalfApprovalState::Approved | OnBehalfApprovalState::Declined => Ok(()),
            _ => Err(ValidationError::invalid(
                "state",
                "state is approved or declined",
            )),
        }
    }
}

/// A message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
// `transcript_failure` is deprecated; the derives still read and write it.
#[allow(deprecated)]
pub struct Message {
    /// The message id.
    pub id: Id,
    /// Its channel.
    pub channel_id: Id,
    /// The author.
    pub author_id: Id,
    /// For assistant posts, the person the assistant acts for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_behalf_of: Option<Id>,
    /// For assistant posts (exactly when `on_behalf_of` is set): whether that person approved
    /// the post. Never holds the post back; edits keep it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_behalf_approval: Option<OnBehalfApproval>,
    /// The body; empty when deleted.
    pub body: String,
    /// The sender's nonce, echoed back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonce: Option<Nonce>,
    /// The thread root, for replies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_root_id: Option<Id>,
    /// Whether a thread reply was also sent to the channel.
    pub also_in_channel: bool,
    /// A reply, quote or forward reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<MessageReference>,
    /// For a forward: the snapshot of the origin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forwarded: Option<ForwardedMessage>,
    /// Who the message mentions.
    pub mentions: MentionTargets,
    /// Reaction counts.
    pub reactions: Vec<ReactionSummary>,
    /// Attachments.
    pub attachments: Vec<Attachment>,
    /// Whether it is pinned.
    pub pinned: bool,
    /// Thread summary, on thread roots.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<ThreadSummary>,
    /// The channel seq this message is current as of.
    pub seq: u64,
    /// When it was posted.
    pub created_at: Timestamp,
    /// When it was last edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<Timestamp>,
    /// When it was deleted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<Timestamp>,
    /// Why the tombstone is one: `erased` when it went with its author's account; absent for
    /// every other delete and on live messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_reason: Option<DeletedReason>,
    /// Link previews in body order; `[]` on tombstones and until the preview job lands.
    #[serde(default)]
    pub previews: Vec<LinkPreview>,
    /// The author (or a moderator) turned previews off for this message.
    #[serde(default)]
    pub previews_suppressed: bool,
    /// Present when `previews` holds the one preview the sender supplied (its title and site
    /// name are the sender's, not fetched by the server). Absent otherwise and from servers
    /// that predate it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_preview: Option<SenderPreview>,
    /// The usable custom emoji of the body, ascending id; `[]` on tombstones.
    #[serde(default)]
    pub emojis: Vec<CustomEmojiRef>,
    /// The poll posted with the message; absent on tombstones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Poll>,
    /// The message mentions the viewer directly (per viewer; v1 counts direct member
    /// mentions only). Present only when true.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mentions_me: bool,
    /// The DM call this message records; absent on tombstones and forwards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub call: Option<crate::calls::CallSummary>,
    /// The recording this message records; absent on tombstones and forwards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording: Option<crate::recording::RecordingSummary>,
    /// The transcript turn this message is: numbers only, the text is the body;
    /// absent on tombstones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript: Option<crate::recording::TranscriptTurn>,
    /// What this system message records (a group DM renamed); absent on ordinary messages and
    /// on tombstones. A system message's `body` is empty, and it cannot be edited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<MessageKind>,
    /// Deprecated: moves into `recording.transcript.failure`
    /// ([`SummaryTranscript::failure`](crate::recording::SummaryTranscript::failure)); kept for
    /// at least one more release, then removed in a later breaking release. Until then the server
    /// writes both, with the same value: on a record message (`recording` set) whose transcript
    /// is `failed` or `partial`, why, as a stable code and plain words for the person
    /// (`{"code": "transcriber_error", "message": "..."}`). Absent otherwise, when no cause is
    /// known, and from servers that predate it.
    #[deprecated(
        note = "moves into `recording.transcript.failure`; kept for at least one more release, then removed in a later breaking release"
    )]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcript_failure: Option<crate::recording::TranscriptFailure>,
}

/// What a system message records (`Message.system`), tagged by `kind`. A client shows a kind
/// it does not know ([`MessageKind::Unknown`]) as nothing, or as a plain notice.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[non_exhaustive]
pub enum MessageKind {
    /// The author renamed the group DM, or cleared its name.
    GroupDmRenamed {
        /// The new name; absent when the name was cleared (clients show the members again).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// A kind this build does not know.
    #[serde(other)]
    #[schemars(skip)]
    Unknown,
}

/// `details.reason` values of message refusals.
pub mod reasons {
    /// `422 invalid_state`: a system message (`Message.system`) cannot be edited.
    pub const SYSTEM_MESSAGE_IMMUTABLE: &str = "system_message_immutable";
    /// `400 validation_failed`: a `link_preview` URL is not an absolute `http` or `https` URL
    /// with a host and without user info, or is longer than 2,048 bytes.
    pub const PREVIEW_URL_INVALID: &str = "preview_url_invalid";
    /// `400 validation_failed`: `link_preview.url` is not one of the body's previewable links
    /// (a bare `http(s)` link outside code, not `<url>`, not a labelled markdown link).
    pub const PREVIEW_URL_NOT_IN_BODY: &str = "preview_url_not_in_body";
    /// `400 validation_failed`: a `link_preview` text is empty after trimming, or holds a
    /// control character or a bidirectional override or isolate.
    pub const PREVIEW_TEXT_INVALID: &str = "preview_text_invalid";
    /// `400 validation_failed`: a `link_preview` text is longer than its limit (`max`).
    pub const PREVIEW_TEXT_TOO_LONG: &str = "preview_text_too_long";
    /// `400 validation_failed`: `link_preview` together with `suppress_previews: true`.
    pub const PREVIEW_WITH_SUPPRESS: &str = "preview_with_suppress";
    /// `422 invalid_state`: the preview image upload is not a JPEG, PNG or WebP image that
    /// decodes.
    pub const PREVIEW_IMAGE_UNSUPPORTED: &str = "preview_image_unsupported";
    /// `422 invalid_state`: the preview image upload is larger than its limit (`max`).
    pub const PREVIEW_IMAGE_TOO_LARGE: &str = "preview_image_too_large";
    /// `422 invalid_state`: an edit gives a `link_preview` to a message whose previews are
    /// turned off.
    pub const PREVIEWS_SUPPRESSED: &str = "previews_suppressed";
}

/// What marks a message's preview as the sender's (`Message.sender_preview`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[non_exhaustive]
pub struct SenderPreview {
    /// The canonical URL the sender gave. Informational only: clients open
    /// `previews[0].url` and show its host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_url: Option<String>,
}

impl SenderPreview {
    /// A `SenderPreview` without a canonical URL.
    pub fn new() -> Self {
        SenderPreview::default()
    }
}

/// A link preview the sender's device built (`link_preview` on create and edit). The server
/// checks its shape and limits and never fetches anything for it. Text fields are plain text.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct LinkPreviewInput {
    /// The link, exactly as it appears in the body (one of its previewable links); `http` or
    /// `https`, at most 2,048 bytes, no user info.
    pub url: String,
    /// The page's canonical URL (same URL rules; need not be in the body).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_url: Option<String>,
    /// The page title: 1–200 characters after trimming.
    pub title: String,
    /// The site name: 1–100 characters after trimming.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site_name: Option<String>,
    /// A finished upload of the caller in this channel (JPEG, PNG or WebP, at most 512 KiB),
    /// not also in `upload_ids`. The server re-encodes it as the preview image and consumes
    /// the upload; it never becomes an attachment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_upload_id: Option<Id>,
}

impl LinkPreviewInput {
    /// A preview of `url` titled `title`, every optional field unset.
    pub fn new(url: impl Into<String>, title: impl Into<String>) -> Self {
        LinkPreviewInput {
            url: url.into(),
            canonical_url: None,
            title: title.into(),
            site_name: None,
            image_upload_id: None,
        }
    }
}

impl Validate for LinkPreviewInput {
    fn validate(&self) -> Result<(), ValidationError> {
        // The rules carry reasons and need the body, so the server checks them.
        Ok(())
    }
}

impl Message {
    /// A message with its required fields: an empty body, no mentions, reactions or
    /// attachments, not pinned, every optional field unset.
    #[allow(deprecated)]
    pub fn new(id: Id, channel_id: Id, author_id: Id, seq: u64, created_at: Timestamp) -> Message {
        Message {
            id,
            channel_id,
            author_id,
            on_behalf_of: None,
            on_behalf_approval: None,
            body: String::new(),
            nonce: None,
            thread_root_id: None,
            also_in_channel: false,
            reference: None,
            forwarded: None,
            mentions: MentionTargets::default(),
            reactions: Vec::new(),
            attachments: Vec::new(),
            pinned: false,
            thread: None,
            seq,
            created_at,
            edited_at: None,
            deleted_at: None,
            deleted_reason: None,
            previews: Vec::new(),
            previews_suppressed: false,
            sender_preview: None,
            emojis: Vec::new(),
            poll: None,
            mentions_me: false,
            call: None,
            recording: None,
            transcript: None,
            system: None,
            transcript_failure: None,
        }
    }
}

/// Query of `GET /api/v1/channels/{id}/messages` and `GET /api/v1/messages/{root_id}/replies`:
/// a [`PageQuery`](crate::http::PageQuery) plus an optional long-poll.
/// With `after` and `wait_ms`, an empty page waits up to `wait_ms` (0–25,000) for a new
/// message and reads again.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineQuery {
    /// Items older than this id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Id>,
    /// Items newer than this id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Id>,
    /// Items around this id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub around: Option<Id>,
    /// Page size, 1–100 (default 50).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Long-poll: wait up to this long for a message when the `after` page is empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_ms: Option<u32>,
}

impl TimelineQuery {
    /// The page part.
    pub fn page(&self) -> crate::http::PageQuery {
        crate::http::PageQuery {
            before: self.before,
            after: self.after,
            around: self.around,
            limit: self.limit,
        }
    }
}

impl From<crate::http::PageQuery> for TimelineQuery {
    fn from(q: crate::http::PageQuery) -> Self {
        TimelineQuery {
            before: q.before,
            after: q.after,
            around: q.around,
            limit: q.limit,
            wait_ms: None,
        }
    }
}

impl Validate for TimelineQuery {
    fn validate(&self) -> Result<(), ValidationError> {
        self.page().validate()?;
        if let Some(w) = self.wait_ms {
            if w > crate::limits::MESSAGES_WAIT_MAX_MS {
                return Err(ValidationError::invalid(
                    "wait_ms",
                    format!("wait_ms must be 0–{}", crate::limits::MESSAGES_WAIT_MAX_MS),
                ));
            }
            if self.after.is_none() {
                return Err(ValidationError::invalid("wait_ms", "wait_ms needs after"));
            }
        }
        Ok(())
    }
}

/// One row of a message's edit history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MessageVersion {
    /// The revision id (optional on the wire so frozen v1 payloads still parse).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<Id>,
    /// The message.
    pub message_id: Id,
    /// The version this body was: 0 at create, +1 per edit.
    #[serde(default)]
    pub version: u32,
    /// The body of this version.
    pub body: String,
    /// When this version was written.
    pub created_at: Timestamp,
    /// When the next version replaced it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaced_at: Option<Timestamp>,
}

/// A reply or quote reference in a create request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReferenceInput {
    /// The referenced message.
    pub message_id: Id,
    /// `reply` or `quote`.
    pub kind: ReferenceKind,
}

impl Validate for ReferenceInput {
    fn validate(&self) -> Result<(), ValidationError> {
        match self.kind {
            ReferenceKind::Reply | ReferenceKind::Quote => Ok(()),
            _ => Err(ValidationError::invalid(
                "kind",
                "kind must be reply or quote; forwards use the forward route",
            )),
        }
    }
}

fn check_body(field: &str, body: &str, max: usize) -> Result<(), ValidationError> {
    if body.len() > max {
        return Err(ValidationError::too_large(
            field,
            format!("{field} is {} bytes; at most {max}", body.len()),
        ));
    }
    Ok(())
}

/// Body of `POST /api/v1/channels/{id}/messages`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateMessageRequest {
    /// The body: 1 byte to 16 KiB of UTF-8. Larger is `413 too_large`.
    pub body: String,
    /// A client nonce, 1–64 characters, echoed back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonce: Option<Nonce>,
    /// Post as a reply in this thread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_root_id: Option<Id>,
    /// For thread replies, also show it in the channel.
    #[serde(default)]
    pub also_send_to_channel: bool,
    /// Reply to or quote a message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<ReferenceInput>,
    /// Finished uploads of the caller in this channel to attach, 0–10, in display order.
    /// With at least one, the body may be empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub upload_ids: Vec<Id>,
    /// Build no link previews for this message.
    #[serde(default, skip_serializing_if = "is_false")]
    pub suppress_previews: bool,
    /// Post a poll with the message (needs CREATE_POLLS). The body may then be empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<PollInput>,
    /// Delete the author's draft for this channel and thread in the same write.
    #[serde(default, skip_serializing_if = "is_false")]
    pub clear_draft: bool,
}

impl Validate for CreateMessageRequest {
    fn validate(&self) -> Result<(), ValidationError> {
        // An empty body is the server's `blank_body` unless the post attaches files; the count
        // and duplicate rules of `upload_ids` carry reasons and run in the server too.
        check_body("body", &self.body, MESSAGE_BODY_MAX_BYTES)?;
        if let Some(n) = &self.nonce {
            n.check("nonce")?;
        }
        if let Some(r) = &self.reference {
            r.validate().map_err(|e| e.nested("reference"))?;
        }
        Ok(())
    }
}

/// Body of `POST /api/v1/messages/{id}/edit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EditMessageRequest {
    /// The new body (same rules as create).
    pub body: String,
}

impl Validate for EditMessageRequest {
    fn validate(&self) -> Result<(), ValidationError> {
        // A blank body is the server's `blank_body`, except on a message with live files.
        check_body("body", &self.body, MESSAGE_BODY_MAX_BYTES)
    }
}

/// Body of `POST /api/v1/channels/{id}/messages` with a sender's preview (server flag
/// `sender_link_previews`): every field of [`CreateMessageRequest`], with the same rules, plus
/// `link_preview`. A server without the flag refuses `link_preview` as an unknown field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct CreateMessageWithPreviewRequest {
    /// The body: 1 byte to 16 KiB of UTF-8. Larger is `413 too_large`.
    pub body: String,
    /// A client nonce, 1–64 characters, echoed back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonce: Option<Nonce>,
    /// Post as a reply in this thread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_root_id: Option<Id>,
    /// For thread replies, also show it in the channel.
    #[serde(default)]
    pub also_send_to_channel: bool,
    /// Reply to or quote a message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<ReferenceInput>,
    /// Finished uploads of the caller in this channel to attach, 0–10, in display order.
    /// With at least one, the body may be empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub upload_ids: Vec<Id>,
    /// Build no link previews for this message (not with `link_preview`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub suppress_previews: bool,
    /// Post a poll with the message (needs CREATE_POLLS). The body may then be empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<PollInput>,
    /// Delete the author's draft for this channel and thread in the same write.
    #[serde(default, skip_serializing_if = "is_false")]
    pub clear_draft: bool,
    /// The message's one link preview, built by the sender's device (needs EMBED_LINKS and
    /// the policy `link_previews.enabled`). The server then builds no previews for the
    /// message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview: Option<LinkPreviewInput>,
}

impl CreateMessageWithPreviewRequest {
    /// A post of `body` with every other field unset.
    pub fn new(body: impl Into<String>) -> Self {
        CreateMessageRequest {
            body: body.into(),
            nonce: None,
            thread_root_id: None,
            also_send_to_channel: false,
            reference: None,
            upload_ids: Vec::new(),
            suppress_previews: false,
            poll: None,
            clear_draft: false,
        }
        .into()
    }

    /// The request without `link_preview`, and the preview.
    pub fn split(self) -> (CreateMessageRequest, Option<LinkPreviewInput>) {
        (
            CreateMessageRequest {
                body: self.body,
                nonce: self.nonce,
                thread_root_id: self.thread_root_id,
                also_send_to_channel: self.also_send_to_channel,
                reference: self.reference,
                upload_ids: self.upload_ids,
                suppress_previews: self.suppress_previews,
                poll: self.poll,
                clear_draft: self.clear_draft,
            },
            self.link_preview,
        )
    }
}

impl From<CreateMessageRequest> for CreateMessageWithPreviewRequest {
    fn from(r: CreateMessageRequest) -> Self {
        CreateMessageWithPreviewRequest {
            body: r.body,
            nonce: r.nonce,
            thread_root_id: r.thread_root_id,
            also_send_to_channel: r.also_send_to_channel,
            reference: r.reference,
            upload_ids: r.upload_ids,
            suppress_previews: r.suppress_previews,
            poll: r.poll,
            clear_draft: r.clear_draft,
            link_preview: None,
        }
    }
}

impl Validate for CreateMessageWithPreviewRequest {
    fn validate(&self) -> Result<(), ValidationError> {
        self.clone().split().0.validate()?;
        if let Some(p) = &self.link_preview {
            p.validate().map_err(|e| e.nested("link_preview"))?;
        }
        Ok(())
    }
}

/// Body of `POST /api/v1/messages/{id}/edit` with a sender's preview (server flag
/// `sender_link_previews`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct EditMessageWithPreviewRequest {
    /// The new body (same rules as create).
    pub body: String,
    /// Absent: a sender's preview stays while its URL is still a previewable link of the new
    /// body, else it goes. `null`: no preview (the server builds none for the message from
    /// then on). A value: the message's one preview from now on (the same rules as on
    /// create; without `image_upload_id` it has no image).
    #[serde(default, skip_serializing_if = "Patch::is_keep")]
    pub link_preview: Patch<LinkPreviewInput>,
}

impl EditMessageWithPreviewRequest {
    /// An edit to `body` that keeps the preview as the body allows.
    pub fn new(body: impl Into<String>) -> Self {
        EditMessageWithPreviewRequest {
            body: body.into(),
            link_preview: Patch::Keep,
        }
    }
}

impl Validate for EditMessageWithPreviewRequest {
    fn validate(&self) -> Result<(), ValidationError> {
        check_body("body", &self.body, MESSAGE_BODY_MAX_BYTES)?;
        if let Patch::Set(p) = &self.link_preview {
            p.validate().map_err(|e| e.nested("link_preview"))?;
        }
        Ok(())
    }
}

/// Body of the forward route: copy a message into another channel or thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ForwardMessageRequest {
    /// The destination channel.
    pub channel_id: Id,
    /// The destination thread.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread_root_id: Option<Id>,
    /// An optional comment, at most 16 KiB.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// A client nonce, 1–64 characters, echoed back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonce: Option<Nonce>,
    /// Copy the source's files too (default `true`). `false` forwards the text only.
    #[serde(default = "default_true")]
    pub attachments: bool,
    /// Build no link previews for the forward's comment.
    #[serde(default, skip_serializing_if = "is_false")]
    pub suppress_previews: bool,
}

fn default_true() -> bool {
    true
}

impl Validate for ForwardMessageRequest {
    fn validate(&self) -> Result<(), ValidationError> {
        if let Some(b) = &self.body {
            check_body("body", b, FORWARD_BODY_MAX_BYTES)?;
        }
        if let Some(n) = &self.nonce {
            n.check("nonce")?;
        }
        Ok(())
    }
}

/// Body of the add-reaction route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReactionRequest {
    /// The emoji.
    pub emoji: EmojiInput,
}

impl Validate for ReactionRequest {
    fn validate(&self) -> Result<(), ValidationError> {
        self.emoji.validate().map_err(|e| e.nested("emoji"))
    }
}

/// Body of `POST /api/v1/messages/{id}/reactions/remove`. No `member_id`, or the
/// caller's own id, removes the caller's reaction; another id needs MANAGE_MESSAGES.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RemoveReactionRequest {
    /// The emoji.
    pub emoji: EmojiInput,
    /// Whose reaction; absent = the caller's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_id: Option<Id>,
}

impl Validate for RemoveReactionRequest {
    fn validate(&self) -> Result<(), ValidationError> {
        self.emoji.validate().map_err(|e| e.nested("emoji"))
    }
}

/// Query of `GET /api/v1/messages?ids=`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MessagesByIdsQuery {
    /// 1–100 distinct message ids, comma-separated.
    pub ids: IdList,
}

impl Validate for MessagesByIdsQuery {
    fn validate(&self) -> Result<(), ValidationError> {
        Ok(())
    }
}

/// Longest emoji key in a [`ReactorsQuery`] (`u:` + a 64-byte emoji, or `c:` + an id).
pub const EMOJI_KEY_MAX_BYTES: usize = 2 + EMOJI_VALUE_MAX_BYTES;

/// Query of `GET /api/v1/messages/{id}/reactors`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReactorsQuery {
    /// The emoji in key form: `u:<emoji>` or `c:<custom emoji id>`.
    pub emoji: String,
    /// Members after this id (ascending).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Id>,
    /// Page size, 1–100 (default 50).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl ReactorsQuery {
    /// The page size.
    pub fn limit(&self) -> u32 {
        self.limit.unwrap_or(PAGE_LIMIT_DEFAULT)
    }
}

impl Validate for ReactorsQuery {
    fn validate(&self) -> Result<(), ValidationError> {
        let shape_ok = match (self.emoji.strip_prefix("u:"), self.emoji.strip_prefix("c:")) {
            (Some(v), _) => !v.is_empty(),
            (_, Some(v)) => crate::id::parse_id_str(v).is_some(),
            _ => false,
        };
        if !shape_ok || self.emoji.len() > EMOJI_KEY_MAX_BYTES {
            return Err(ValidationError::invalid(
                "emoji",
                "emoji must be u:<emoji> or c:<custom emoji id>",
            ));
        }
        if let Some(l) = self.limit
            && !(1..=PAGE_LIMIT_MAX).contains(&l)
        {
            return Err(ValidationError::invalid(
                "limit",
                format!("limit must be 1–{PAGE_LIMIT_MAX}"),
            ));
        }
        Ok(())
    }
}

/// One member who reacted with an emoji.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Reactor {
    /// The member.
    pub member_id: Id,
    /// When they reacted.
    pub created_at: Timestamp,
}

/// A page of reactors.
pub type ReactorPage = crate::http::Page<Reactor>;
