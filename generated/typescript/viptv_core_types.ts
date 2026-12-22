type bool = boolean;
type bytes = Uint8Array;
type float64 = number;
type int32 = number;
type int64 = bigint;
type Optional<T> = T | null;
type Seq<T> = T[];
type str = string;
type uint16 = number;
type uint32 = number;
type uint64 = bigint;

export class Account {
    constructor (public id: str, public username: str, public name: str, public role: str) {
    }
}

export class ApiRequest {
    constructor (public method: str, public path: str, public body: Optional<Map<str,JsonValue>>) {
    }
}

/// Complete shelf-card projection. Shells render these fields without selecting
/// artwork, interpreting progress, or deciding continuation intent.
export class CardPresentation {
    constructor (public image: Optional<str>, public imageRole: str, public title: str, public subtitle: str, public progress: Optional<float64>, public primaryAction: str, public primaryActionLabel: str) {
    }
}

export class Catalog {
    constructor (public id: str, public name: str, public type: str, public addonName: Optional<str>, public addonId: Optional<float64>, public addonKey: Optional<str>, public supportsSearch: bool, public supportsSkip: bool, public extras: Seq<CatalogExtra>, public genres: Seq<str>, public raw: Map<str,JsonValue>) {
    }
}

export class CatalogExtra {
    constructor (public name: str, public required: bool, public options: Seq<str>, public defaultValue: Optional<str>, public optionsLimit: Optional<float64>) {
    }
}

export type CountdownAction =
    | { kind: "Begin" }
    | { kind: "Advance" }
    | { kind: "Cancel" };

export const countdownActionBegin = (): CountdownAction => ({ kind: "Begin" });

export const countdownActionAdvance = (): CountdownAction => ({ kind: "Advance" });

export const countdownActionCancel = (): CountdownAction => ({ kind: "Cancel" });

export function matchCountdownAction<R>(value: CountdownAction, cases: {
    Begin: (v: Extract<CountdownAction, { kind: "Begin" }>) => R;
    Advance: (v: Extract<CountdownAction, { kind: "Advance" }>) => R;
    Cancel: (v: Extract<CountdownAction, { kind: "Cancel" }>) => R;
}): R {
    return cases[value.kind as CountdownAction["kind"]](value as never);
}

export class CountdownDecision {
    constructor (public remainingMillis: int64, public seconds: int64, public active: bool, public done: bool) {
    }
}

export class CountdownInput {
    constructor (public action: CountdownAction, public remainingMillis: int64, public active: bool, public elapsedMillis: int64, public progressing: bool, public scopeMatches: bool) {
    }
}

export class DiscoverPage {
    constructor (public items: Seq<MediaItem>, public unsupportedCount: Optional<uint32>, public hasMore: bool, public nextSkip: Optional<float64>) {
    }
}

export class DiscoverPolicyProjection {
    constructor (public group: str, public groupLabel: str, public firstCatalogIndex: Optional<uint32>, public defaults: Map<str,str>) {
    }
}

export type Effect =
    | { kind: "Render"; value: RenderOperation }
    | { kind: "Http"; value: HttpRequest }
    | { kind: "Storage"; value: StorageOperation };

export const effectRender = (value: RenderOperation): Effect => ({ kind: "Render", value });

export const effectHttp = (value: HttpRequest): Effect => ({ kind: "Http", value });

export const effectStorage = (value: StorageOperation): Effect => ({ kind: "Storage", value });

export function matchEffect<R>(value: Effect, cases: {
    Render: (v: Extract<Effect, { kind: "Render" }>) => R;
    Http: (v: Extract<Effect, { kind: "Http" }>) => R;
    Storage: (v: Extract<Effect, { kind: "Storage" }>) => R;
}): R {
    return cases[value.kind as Effect["kind"]](value as never);
}

export class EpisodeWatching {
    constructor (public watching: bool, public progress: float64) {
    }
}

export type Event =
    | { kind: "Begin"; origin: str; allowInsecurePreview: bool }
    | { kind: "Retry" }
    | { kind: "SelectProfile"; profileId: str }
    | { kind: "AdoptSession"; tokensJson: str }
    | { kind: "SignOut" };

export const eventBegin = (origin: str, allowInsecurePreview: bool): Event => ({ kind: "Begin", origin, allowInsecurePreview });

export const eventRetry = (): Event => ({ kind: "Retry" });

export const eventSelectProfile = (profileId: str): Event => ({ kind: "SelectProfile", profileId });

export const eventAdoptSession = (tokensJson: str): Event => ({ kind: "AdoptSession", tokensJson });

export const eventSignOut = (): Event => ({ kind: "SignOut" });

export function matchEvent<R>(value: Event, cases: {
    Begin: (v: Extract<Event, { kind: "Begin" }>) => R;
    Retry: (v: Extract<Event, { kind: "Retry" }>) => R;
    SelectProfile: (v: Extract<Event, { kind: "SelectProfile" }>) => R;
    AdoptSession: (v: Extract<Event, { kind: "AdoptSession" }>) => R;
    SignOut: (v: Extract<Event, { kind: "SignOut" }>) => R;
}): R {
    return cases[value.kind as Event["kind"]](value as never);
}

export type ForegroundAuthorityDecision =
    | { kind: "Valid" }
    | { kind: "Revoked" }
    | { kind: "ProfileUnavailable" };

export const foregroundAuthorityDecisionValid = (): ForegroundAuthorityDecision => ({ kind: "Valid" });

export const foregroundAuthorityDecisionRevoked = (): ForegroundAuthorityDecision => ({ kind: "Revoked" });

export const foregroundAuthorityDecisionProfileUnavailable = (): ForegroundAuthorityDecision => ({ kind: "ProfileUnavailable" });

export function matchForegroundAuthorityDecision<R>(value: ForegroundAuthorityDecision, cases: {
    Valid: (v: Extract<ForegroundAuthorityDecision, { kind: "Valid" }>) => R;
    Revoked: (v: Extract<ForegroundAuthorityDecision, { kind: "Revoked" }>) => R;
    ProfileUnavailable: (v: Extract<ForegroundAuthorityDecision, { kind: "ProfileUnavailable" }>) => R;
}): R {
    return cases[value.kind as ForegroundAuthorityDecision["kind"]](value as never);
}

export class ForegroundAuthorityInput {
    constructor (public expected: Identity, public current: Identity, public profileId: Optional<str>) {
    }
}

/// Home actions are semantic intents; shells execute navigation and player effects.
export class HomeActions {
    constructor (public canManage: bool, public managePrevious: bool, public canResume: bool, public hasResolvedNext: bool, public opensQueueManage: bool, public opensSourcesFromHero: bool, public cardPrimaryAction: str, public heroPrimaryAction: str, public heroPrimaryActionLabel: str, public showHeroProgress: bool) {
    }
}

/// Every Home shelf a profile can show, in order; empty shelves stay hidden.
export class HomeLayout {
    constructor (public shelves: Seq<HomeShelfPlan>) {
    }
}

export type HomeRevisionDecision =
    | { kind: "Unchanged" }
    | { kind: "Refresh" }
    | { kind: "Refreshed" }
    | { kind: "RetryLater" }
    | { kind: "Unsupported" }
    | { kind: "ScopeLost" };

export const homeRevisionDecisionUnchanged = (): HomeRevisionDecision => ({ kind: "Unchanged" });

export const homeRevisionDecisionRefresh = (): HomeRevisionDecision => ({ kind: "Refresh" });

export const homeRevisionDecisionRefreshed = (): HomeRevisionDecision => ({ kind: "Refreshed" });

export const homeRevisionDecisionRetryLater = (): HomeRevisionDecision => ({ kind: "RetryLater" });

export const homeRevisionDecisionUnsupported = (): HomeRevisionDecision => ({ kind: "Unsupported" });

export const homeRevisionDecisionScopeLost = (): HomeRevisionDecision => ({ kind: "ScopeLost" });

export function matchHomeRevisionDecision<R>(value: HomeRevisionDecision, cases: {
    Unchanged: (v: Extract<HomeRevisionDecision, { kind: "Unchanged" }>) => R;
    Refresh: (v: Extract<HomeRevisionDecision, { kind: "Refresh" }>) => R;
    Refreshed: (v: Extract<HomeRevisionDecision, { kind: "Refreshed" }>) => R;
    RetryLater: (v: Extract<HomeRevisionDecision, { kind: "RetryLater" }>) => R;
    Unsupported: (v: Extract<HomeRevisionDecision, { kind: "Unsupported" }>) => R;
    ScopeLost: (v: Extract<HomeRevisionDecision, { kind: "ScopeLost" }>) => R;
}): R {
    return cases[value.kind as HomeRevisionDecision["kind"]](value as never);
}

export class HomeRevisionInput {
    constructor (public scopeValid: bool, public observedRevision: Optional<str>, public renderedRevision: Optional<str>, public refreshSucceeded: Optional<bool>) {
    }
}

/// One Home shelf in display order. `catalogIndex` addresses the input catalogs.
export class HomeShelfPlan {
    constructor (public role: HomeShelfRole, public title: str, public limit: Optional<uint32>, public catalogIndex: Optional<uint32>) {
    }
}

/// The kind of content a Home shelf holds; shells choose the fetch per role.
export type HomeShelfRole =
    | { kind: "continueWatching" }
    | { kind: "recentLive" }
    | { kind: "catalog" }
    | { kind: "myList" }
    | { kind: "liveNow" };

export const homeShelfRoleContinueWatching = (): HomeShelfRole => ({ kind: "continueWatching" });

export const homeShelfRoleRecentLive = (): HomeShelfRole => ({ kind: "recentLive" });

export const homeShelfRoleCatalog = (): HomeShelfRole => ({ kind: "catalog" });

export const homeShelfRoleMyList = (): HomeShelfRole => ({ kind: "myList" });

export const homeShelfRoleLiveNow = (): HomeShelfRole => ({ kind: "liveNow" });

export function matchHomeShelfRole<R>(value: HomeShelfRole, cases: {
    continueWatching: (v: Extract<HomeShelfRole, { kind: "continueWatching" }>) => R;
    recentLive: (v: Extract<HomeShelfRole, { kind: "recentLive" }>) => R;
    catalog: (v: Extract<HomeShelfRole, { kind: "catalog" }>) => R;
    myList: (v: Extract<HomeShelfRole, { kind: "myList" }>) => R;
    liveNow: (v: Extract<HomeShelfRole, { kind: "liveNow" }>) => R;
}): R {
    return cases[value.kind as HomeShelfRole["kind"]](value as never);
}

/// An error produced when an HTTP request fails.
/// 
/// Variants fall into two groups:
/// 
/// **Transport errors** — generated by the shell when it cannot complete the HTTP
/// exchange. These cross the FFI boundary and are serialized in the protocol:
/// [`Url`](HttpError::Url), [`Io`](HttpError::Io), [`Timeout`](HttpError::Timeout).
/// 
/// **Processing errors** — generated on the Rust side after a response arrives.
/// These are never serialized or visible to shells:
/// 
/// - [`Http`](HttpError::Http) — produced by `Response::new()` when the server returns
/// a 4xx or 5xx status, and **only** then. At the *protocol* level these arrive as
/// [`HttpResult::Ok`](crate::protocol::HttpResult::Ok); `Response::new()` converts
/// them here, so app code using `crux_http::Result<Response<T>>` will see them as
/// `Err(HttpError::Http { code, .. })` — **never** as `Ok(response)` with an error
/// status.
/// - [`Json`](HttpError::Json) — produced when response body deserialisation fails.
/// - [`BodyAlreadyTaken`](HttpError::BodyAlreadyTaken) — a caller took the response body
/// twice.
/// - [`InvalidStatusCode`](HttpError::InvalidStatusCode) — the shell sent a status that
/// isn't valid HTTP.
/// 
/// # Reading what the server said
/// 
/// Because a rejection arrives as an error rather than a response, everything the server
/// sent with it lives on this type: [`HttpError::body`] and [`HttpError::body_json`] for
/// the body, [`HttpError::header`] and [`HttpError::content_type`] for the headers. No
/// matching on the variant's fields required:
/// 
/// ```
/// # use serde::Deserialize;
/// #[derive(Deserialize)]
/// struct ApiError {
/// error: String,
/// }
/// 
/// // the `crux_http::Result` a feature receives when the server rejects a request
/// let result: crux_http::Result<crux_http::Response<Vec<u8>>> =
/// crux_http::testing::rejection(409, r#"{"error":"that overlaps a booked day"}"#);
/// 
/// let error = result.expect_err("a 409 is never Ok");
/// assert_eq!(error.code(), Some(409));
/// assert_eq!(
/// error.body_json::<ApiError>().unwrap().error,
/// "that overlaps a booked day"
/// );
/// ```
export type HttpError =
    | { kind: "Url"; value: str }
    | { kind: "Io"; value: str }
    | { kind: "Timeout" };

export const httpErrorUrl = (value: str): HttpError => ({ kind: "Url", value });

export const httpErrorIo = (value: str): HttpError => ({ kind: "Io", value });

export const httpErrorTimeout = (): HttpError => ({ kind: "Timeout" });

export function matchHttpError<R>(value: HttpError, cases: {
    Url: (v: Extract<HttpError, { kind: "Url" }>) => R;
    Io: (v: Extract<HttpError, { kind: "Io" }>) => R;
    Timeout: (v: Extract<HttpError, { kind: "Timeout" }>) => R;
}): R {
    return cases[value.kind as HttpError["kind"]](value as never);
}

export class HttpHeader {
    constructor (public name: str, public value: str) {
    }
}

/// A raw HTTP request, as sent to the shell over the protocol boundary.
/// 
/// # No header validation
/// 
/// All fields are plain strings. Header names and values are carried as-is with no
/// validation against the HTTP specification. This is intentional: `HttpRequest` is a
/// cross-language data carrier deserialised by Swift, Kotlin, and TypeScript shells;
/// Rust's `http`-crate validation rules cannot be enforced on the other side of that
/// boundary.
/// 
/// **Shell authors must not assume that header names or values are well-formed.**
/// Pass them to your underlying HTTP client as-is — it will apply its own rules.
/// 
/// For the ergonomic Rust-side builder that *does* validate header values (and panics
/// on invalid input), see [`crate::command::RequestBuilder`].
export class HttpRequest {
    constructor (public method: str, public url: str, public headers: Seq<HttpHeader>, public body: bytes) {
    }
}

export class HttpResponse {
    constructor (public status: uint16, public headers: Seq<HttpHeader>, public body: bytes) {
    }
}

/// The result of an HTTP request, as returned by the shell over the protocol boundary.
/// 
/// # Status codes are not errors
/// 
/// Any completed HTTP exchange — including responses with 4xx or 5xx status codes — is
/// returned as [`HttpResult::Ok`]. Only *transport-level* failures (the shell could not
/// reach the server at all) produce [`HttpResult::Err`].
/// 
/// To act on an error status, inspect [`HttpResponse::status`]:
/// 
/// ```
/// # use crux_http::protocol::{HttpResult, HttpResponse};
/// # use crux_http::HttpError;
/// # fn handle(result: HttpResult) {
/// match result {
/// HttpResult::Ok(response) if response.status == 200 => { /* success */ }
/// HttpResult::Ok(response) if response.status == 404 => { /* not found */ }
/// HttpResult::Ok(response) if response.status >= 500 => { /* server error */ }
/// HttpResult::Ok(_) => { /* other status */ }
/// HttpResult::Err(e) => { /* transport failure: bad URL, IO error, or timeout */ }
/// }
/// # }
/// ```
export type HttpResult =
    | { kind: "Ok"; value: HttpResponse }
    | { kind: "Err"; value: HttpError };

export const httpResultOk = (value: HttpResponse): HttpResult => ({ kind: "Ok", value });

export const httpResultErr = (value: HttpError): HttpResult => ({ kind: "Err", value });

export function matchHttpResult<R>(value: HttpResult, cases: {
    Ok: (v: Extract<HttpResult, { kind: "Ok" }>) => R;
    Err: (v: Extract<HttpResult, { kind: "Err" }>) => R;
}): R {
    return cases[value.kind as HttpResult["kind"]](value as never);
}

export class Identity {
    constructor (public account: Account, public profiles: Seq<Profile>, public profileId: Optional<str>, public restricted: bool, public profileSetupRequired: bool) {
    }
}

export type JsonValue =
    | { kind: "Null" }
    | { kind: "Boolean"; value: bool }
    | { kind: "Number"; value: float64 }
    | { kind: "String"; value: str }
    | { kind: "Array"; value: Seq<JsonValue> }
    | { kind: "Object"; value: Map<str,JsonValue> };

export const jsonValueNull = (): JsonValue => ({ kind: "Null" });

export const jsonValueBoolean = (value: bool): JsonValue => ({ kind: "Boolean", value });

export const jsonValueNumber = (value: float64): JsonValue => ({ kind: "Number", value });

export const jsonValueString = (value: str): JsonValue => ({ kind: "String", value });

export const jsonValueArray = (value: Seq<JsonValue>): JsonValue => ({ kind: "Array", value });

export const jsonValueObject = (value: Map<str,JsonValue>): JsonValue => ({ kind: "Object", value });

export function matchJsonValue<R>(value: JsonValue, cases: {
    Null: (v: Extract<JsonValue, { kind: "Null" }>) => R;
    Boolean: (v: Extract<JsonValue, { kind: "Boolean" }>) => R;
    Number: (v: Extract<JsonValue, { kind: "Number" }>) => R;
    String: (v: Extract<JsonValue, { kind: "String" }>) => R;
    Array: (v: Extract<JsonValue, { kind: "Array" }>) => R;
    Object: (v: Extract<JsonValue, { kind: "Object" }>) => R;
}): R {
    return cases[value.kind as JsonValue["kind"]](value as never);
}

export class LiveCatalogCategories {
    constructor (public catalogId: Optional<str>, public generation: Optional<str>, public items: Seq<LiveCatalogCategory>, public nextCursor: Optional<str>, public previousCursor: Optional<str>) {
    }
}

export class LiveCatalogCategory {
    constructor (public id: str, public name: str) {
    }
}

/// Raw provider order; no synchronous totals or client-side playlist index.
export class LiveCatalogPage {
    constructor (public catalogId: Optional<str>, public generation: Optional<str>, public items: Seq<MediaItem>, public nextCursor: Optional<str>, public previousCursor: Optional<str>) {
    }
}

export type LivePageValidationDecision =
    | { kind: "valid" }
    | { kind: "catalog_changed" }
    | { kind: "invalid" };

export const livePageValidationDecisionValid = (): LivePageValidationDecision => ({ kind: "valid" });

export const livePageValidationDecisionCatalogChanged = (): LivePageValidationDecision => ({ kind: "catalog_changed" });

export const livePageValidationDecisionInvalid = (): LivePageValidationDecision => ({ kind: "invalid" });

export function matchLivePageValidationDecision<R>(value: LivePageValidationDecision, cases: {
    valid: (v: Extract<LivePageValidationDecision, { kind: "valid" }>) => R;
    catalog_changed: (v: Extract<LivePageValidationDecision, { kind: "catalog_changed" }>) => R;
    invalid: (v: Extract<LivePageValidationDecision, { kind: "invalid" }>) => R;
}): R {
    return cases[value.kind as LivePageValidationDecision["kind"]](value as never);
}

/// Validation facts for a normalized page and the exact request/snapshot being extended.
/// A shell retains its own viewport budget and fences request/profile revisions before adoption.
export class LivePageValidationFacts {
    constructor (public catalogId: Optional<str>, public generation: Optional<str>, public ids: Seq<str>, public names: Seq<str>, public categories: bool, public nextCursor: Optional<str>, public previousCursor: Optional<str>, public requestedCatalogId: Optional<str>, public limit: uint32, public checkSnapshot: bool, public snapshotCatalogId: Optional<str>, public snapshotGeneration: Optional<str>, public knownIds: Seq<str>, public cursor: Optional<str>, public previous: bool, public extendingWindow: bool) {
    }
}

export class MediaItem {
    constructor (public id: str, public type: MediaKind, public name: str, public title: str, public poster: Optional<str>, public background: Optional<str>, public thumbnail: Optional<str>, public titleLogo: Optional<str>, public imdbRating: Optional<str>, public credits: Optional<str>, public posterShape: Optional<str>, public updatedAtMillis: Optional<float64>, public releasedAtMillis: Optional<float64>, public episodes: Seq<MediaItem>, public description: Optional<str>, public year: Optional<float64>, public runtime: Optional<str>, public genres: Seq<str>, public position: Optional<float64>, public duration: Optional<float64>, public watched: Optional<bool>, public resumeActive: Optional<bool>, public watchDateKnown: Optional<bool>, public completionOnly: Optional<bool>, public season: Optional<float64>, public episode: Optional<float64>, public episodeTitle: Optional<str>, public seriesId: Optional<str>, public queueStatus: Optional<str>, public previousEpisode: Optional<MediaItem>, public sourceAddonId: Optional<str>, public sourceName: Optional<str>, public sourceFingerprint: Optional<str>, public sourceBingeGroup: Optional<str>, public sourceReleaseGroup: Optional<str>, public sourceQuality: Optional<str>, public sourceAudio: Optional<str>, public raw: Map<str,JsonValue>) {
    }
}

export type MediaKind =
    | { kind: "movie" }
    | { kind: "series" }
    | { kind: "live" }
    | { kind: "episode" };

export const mediaKindMovie = (): MediaKind => ({ kind: "movie" });

export const mediaKindSeries = (): MediaKind => ({ kind: "series" });

export const mediaKindLive = (): MediaKind => ({ kind: "live" });

export const mediaKindEpisode = (): MediaKind => ({ kind: "episode" });

export function matchMediaKind<R>(value: MediaKind, cases: {
    movie: (v: Extract<MediaKind, { kind: "movie" }>) => R;
    series: (v: Extract<MediaKind, { kind: "series" }>) => R;
    live: (v: Extract<MediaKind, { kind: "live" }>) => R;
    episode: (v: Extract<MediaKind, { kind: "episode" }>) => R;
}): R {
    return cases[value.kind as MediaKind["kind"]](value as never);
}

export class MediaPresentation {
    constructor (public heroImage: Optional<str>, public posterImage: Optional<str>, public episodeImage: Optional<str>, public titleLogo: Optional<str>, public title: str, public episodeLabel: str, public progress: float64, public primaryAction: str, public primaryActionLabel: str, public resumeEligible: bool, public canAutoNext: bool) {
    }
}

export class MediaSource {
    constructor (public provider: Optional<str>, public description: Optional<str>, public sourceFingerprint: Optional<str>, public id: str, public name: str, public title: Optional<str>, public filename: Optional<str>, public sourceAddonId: Optional<str>, public sourceName: Optional<str>, public quality: Optional<str>, public audio: Optional<str>, public raw: Map<str,JsonValue>) {
    }
}

export class MediaTrack {
    constructor (public inputIndex: float64, public codec: Optional<str>, public language: Optional<str>, public languageStatus: str, public title: str, public selected: bool, public supported: bool, public selectable: bool) {
    }
}

/// The backend title whose metadata describes an item; identity for metadata
/// lookups, caches and batch-row matching, never a playback target.
export class MetadataTarget {
    constructor (public type: str, public id: str) {
    }
}

/// Support advertisement only; negotiation and qualification remain observed facts.
export class NativeTorrentCapability {
    constructor (public version: uint32, public networkPolicy: str) {
    }
}

export class NativeTorrentClock {
    constructor (public scope: str, public generation: uint64, public nowMillis: uint64, public trustedWallUpperUnixMillis: Optional<uint64>, public backendRevalidated: bool, public suspendAware: bool) {
    }
}

export class NativeTorrentContext {
    constructor (public origin: str, public scope: str, public generation: uint64, public qualified: bool, public negotiated: bool, public vod: bool, public request: PlaybackV2Request) {
    }
}

export type NativeTorrentControlOperation =
    | { kind: "start" }
    | { kind: "poll" }
    | { kind: "heartbeat" };

export const nativeTorrentControlOperationStart = (): NativeTorrentControlOperation => ({ kind: "start" });

export const nativeTorrentControlOperationPoll = (): NativeTorrentControlOperation => ({ kind: "poll" });

export const nativeTorrentControlOperationHeartbeat = (): NativeTorrentControlOperation => ({ kind: "heartbeat" });

export function matchNativeTorrentControlOperation<R>(value: NativeTorrentControlOperation, cases: {
    start: (v: Extract<NativeTorrentControlOperation, { kind: "start" }>) => R;
    poll: (v: Extract<NativeTorrentControlOperation, { kind: "poll" }>) => R;
    heartbeat: (v: Extract<NativeTorrentControlOperation, { kind: "heartbeat" }>) => R;
}): R {
    return cases[value.kind as NativeTorrentControlOperation["kind"]](value as never);
}

export type NativeTorrentNegotiationDecision =
    | { kind: "rejectStale" }
    | { kind: "authRecovery" }
    | { kind: "legacy" }
    | { kind: "advertise" };

export const nativeTorrentNegotiationDecisionRejectStale = (): NativeTorrentNegotiationDecision => ({ kind: "rejectStale" });

export const nativeTorrentNegotiationDecisionAuthRecovery = (): NativeTorrentNegotiationDecision => ({ kind: "authRecovery" });

export const nativeTorrentNegotiationDecisionLegacy = (): NativeTorrentNegotiationDecision => ({ kind: "legacy" });

export const nativeTorrentNegotiationDecisionAdvertise = (): NativeTorrentNegotiationDecision => ({ kind: "advertise" });

export function matchNativeTorrentNegotiationDecision<R>(value: NativeTorrentNegotiationDecision, cases: {
    rejectStale: (v: Extract<NativeTorrentNegotiationDecision, { kind: "rejectStale" }>) => R;
    authRecovery: (v: Extract<NativeTorrentNegotiationDecision, { kind: "authRecovery" }>) => R;
    legacy: (v: Extract<NativeTorrentNegotiationDecision, { kind: "legacy" }>) => R;
    advertise: (v: Extract<NativeTorrentNegotiationDecision, { kind: "advertise" }>) => R;
}): R {
    return cases[value.kind as NativeTorrentNegotiationDecision["kind"]](value as never);
}

export class NativeTorrentNegotiationFacts {
    constructor (public platform: PlaybackPlatform, public qualified: bool, public scopeMatches: bool, public status: Optional<uint16>, public authorizationRefused: bool, public body: str) {
    }
}

export class NativeTorrentObservation {
    constructor (public scope: str, public generation: uint64, public sequence: uint64, public operation: NativeTorrentControlOperation, public receivedAtMillis: uint64, public roundTripMillis: uint64, public uncertaintyMillis: Optional<uint64>, public maxUncertaintyMillis: uint64, public trustedWallUpperUnixMillis: Optional<uint64>, public suspendAware: bool) {
    }
}

export type NativeTorrentRecoveryAction =
    | { kind: "retry" }
    | { kind: "chooseSource" }
    | { kind: "back" };

export const nativeTorrentRecoveryActionRetry = (): NativeTorrentRecoveryAction => ({ kind: "retry" });

export const nativeTorrentRecoveryActionChooseSource = (): NativeTorrentRecoveryAction => ({ kind: "chooseSource" });

export const nativeTorrentRecoveryActionBack = (): NativeTorrentRecoveryAction => ({ kind: "back" });

export function matchNativeTorrentRecoveryAction<R>(value: NativeTorrentRecoveryAction, cases: {
    retry: (v: Extract<NativeTorrentRecoveryAction, { kind: "retry" }>) => R;
    chooseSource: (v: Extract<NativeTorrentRecoveryAction, { kind: "chooseSource" }>) => R;
    back: (v: Extract<NativeTorrentRecoveryAction, { kind: "back" }>) => R;
}): R {
    return cases[value.kind as NativeTorrentRecoveryAction["kind"]](value as never);
}

export type NativeTorrentRecoveryDecision =
    | { kind: "waitForRetirement" }
    | { kind: "authRecovery" }
    | { kind: "chooseSource" }
    | { kind: "back" }
    | { kind: "ordinaryRetry" }
    | { kind: "forceGatewayRetry" }
    | { kind: "nativeRetry" };

export const nativeTorrentRecoveryDecisionWaitForRetirement = (): NativeTorrentRecoveryDecision => ({ kind: "waitForRetirement" });

export const nativeTorrentRecoveryDecisionAuthRecovery = (): NativeTorrentRecoveryDecision => ({ kind: "authRecovery" });

export const nativeTorrentRecoveryDecisionChooseSource = (): NativeTorrentRecoveryDecision => ({ kind: "chooseSource" });

export const nativeTorrentRecoveryDecisionBack = (): NativeTorrentRecoveryDecision => ({ kind: "back" });

export const nativeTorrentRecoveryDecisionOrdinaryRetry = (): NativeTorrentRecoveryDecision => ({ kind: "ordinaryRetry" });

export const nativeTorrentRecoveryDecisionForceGatewayRetry = (): NativeTorrentRecoveryDecision => ({ kind: "forceGatewayRetry" });

export const nativeTorrentRecoveryDecisionNativeRetry = (): NativeTorrentRecoveryDecision => ({ kind: "nativeRetry" });

export function matchNativeTorrentRecoveryDecision<R>(value: NativeTorrentRecoveryDecision, cases: {
    waitForRetirement: (v: Extract<NativeTorrentRecoveryDecision, { kind: "waitForRetirement" }>) => R;
    authRecovery: (v: Extract<NativeTorrentRecoveryDecision, { kind: "authRecovery" }>) => R;
    chooseSource: (v: Extract<NativeTorrentRecoveryDecision, { kind: "chooseSource" }>) => R;
    back: (v: Extract<NativeTorrentRecoveryDecision, { kind: "back" }>) => R;
    ordinaryRetry: (v: Extract<NativeTorrentRecoveryDecision, { kind: "ordinaryRetry" }>) => R;
    forceGatewayRetry: (v: Extract<NativeTorrentRecoveryDecision, { kind: "forceGatewayRetry" }>) => R;
    nativeRetry: (v: Extract<NativeTorrentRecoveryDecision, { kind: "nativeRetry" }>) => R;
}): R {
    return cases[value.kind as NativeTorrentRecoveryDecision["kind"]](value as never);
}

export class NativeTorrentRecoveryFacts {
    constructor (public admitted: bool, public authorityRetired: bool, public authorizationRefused: bool, public selectionRefused: bool, public action: NativeTorrentRecoveryAction) {
    }
}

/// Safe transport state only; not a player launch/session/history projection.
export class NativeTorrentState {
    constructor (public status: str, public deadlineMillis: Optional<uint64>, public expiresAtUnixMillis: Optional<uint64>, public position: Optional<float64>, public audioLanguage: Optional<str>, public subtitleLanguage: Optional<str>, public subtitlesEnabled: Optional<bool>, public error: Optional<str>) {
    }
}

export type Phase =
    | { kind: "Starting" }
    | { kind: "Restoring" }
    | { kind: "Checking" }
    | { kind: "Selecting" }
    | { kind: "Ready" }
    | { kind: "Profiles" }
    | { kind: "Pairing" }
    | { kind: "Error" };

export const phaseStarting = (): Phase => ({ kind: "Starting" });

export const phaseRestoring = (): Phase => ({ kind: "Restoring" });

export const phaseChecking = (): Phase => ({ kind: "Checking" });

export const phaseSelecting = (): Phase => ({ kind: "Selecting" });

export const phaseReady = (): Phase => ({ kind: "Ready" });

export const phaseProfiles = (): Phase => ({ kind: "Profiles" });

export const phasePairing = (): Phase => ({ kind: "Pairing" });

export const phaseError = (): Phase => ({ kind: "Error" });

export function matchPhase<R>(value: Phase, cases: {
    Starting: (v: Extract<Phase, { kind: "Starting" }>) => R;
    Restoring: (v: Extract<Phase, { kind: "Restoring" }>) => R;
    Checking: (v: Extract<Phase, { kind: "Checking" }>) => R;
    Selecting: (v: Extract<Phase, { kind: "Selecting" }>) => R;
    Ready: (v: Extract<Phase, { kind: "Ready" }>) => R;
    Profiles: (v: Extract<Phase, { kind: "Profiles" }>) => R;
    Pairing: (v: Extract<Phase, { kind: "Pairing" }>) => R;
    Error: (v: Extract<Phase, { kind: "Error" }>) => R;
}): R {
    return cases[value.kind as Phase["kind"]](value as never);
}

/// Phone copy only; geometry, artwork and focus remain renderer responsibilities.
export class PhonePresentation {
    constructor (public shelfHeading: str, public cardContext: str, public contentTypeLabel: str) {
    }
}

export class PlaybackAuthorityBudget {
    constructor (public remainingMillis: int64, public delayMillis: int64) {
    }
}

export class PlaybackAuthorityFacts {
    constructor (public expiresAtMillis: int64, public nowMillis: int64, public elapsedMillis: int64, public observationCapMillis: int64, public waitMillis: int64) {
    }
}

export class PlaybackAuthorization {
    constructor (public cookie: Optional<str>, public userAgent: Optional<str>, public headers: Optional<Map<str,str>>) {
    }
}

export class PlaybackClient {
    constructor (public platform: PlaybackPlatform, public canPlayDirect: bool, public maxWidth: uint32, public maxHeight: uint32, public videoCodecs: Seq<str>, public audioCodecs: Seq<str>, public nativeTorrent: Optional<NativeTorrentCapability>) {
    }
}

export type PlaybackConversion =
    | { kind: "auto" }
    | { kind: "audio" }
    | { kind: "video" }
    | { kind: "audio_video" };

export const playbackConversionAuto = (): PlaybackConversion => ({ kind: "auto" });

export const playbackConversionAudio = (): PlaybackConversion => ({ kind: "audio" });

export const playbackConversionVideo = (): PlaybackConversion => ({ kind: "video" });

export const playbackConversionAudioVideo = (): PlaybackConversion => ({ kind: "audio_video" });

export function matchPlaybackConversion<R>(value: PlaybackConversion, cases: {
    auto: (v: Extract<PlaybackConversion, { kind: "auto" }>) => R;
    audio: (v: Extract<PlaybackConversion, { kind: "audio" }>) => R;
    video: (v: Extract<PlaybackConversion, { kind: "video" }>) => R;
    audio_video: (v: Extract<PlaybackConversion, { kind: "audio_video" }>) => R;
}): R {
    return cases[value.kind as PlaybackConversion["kind"]](value as never);
}

export class PlaybackDeliveryFacts {
    constructor (public directDelivery: bool, public canPlayDirect: bool, public forceGateway: bool, public automaticConversion: bool) {
    }
}

export type PlaybackDeliveryKind =
    | { kind: "direct" }
    | { kind: "gateway" };

export const playbackDeliveryKindDirect = (): PlaybackDeliveryKind => ({ kind: "direct" });

export const playbackDeliveryKindGateway = (): PlaybackDeliveryKind => ({ kind: "gateway" });

export function matchPlaybackDeliveryKind<R>(value: PlaybackDeliveryKind, cases: {
    direct: (v: Extract<PlaybackDeliveryKind, { kind: "direct" }>) => R;
    gateway: (v: Extract<PlaybackDeliveryKind, { kind: "gateway" }>) => R;
}): R {
    return cases[value.kind as PlaybackDeliveryKind["kind"]](value as never);
}

export class PlaybackFailureDecision {
    constructor (public retryRenewal: bool, public reconcileAndRelease: bool) {
    }
}

export class PlaybackFailureFacts {
    constructor (public gatewayError: bool, public status: int32, public invalidResponse: bool, public ioError: bool, public hasLeaseId: bool) {
    }
}

export class PlaybackLease {
    constructor (public id: str, public status: PlaybackLeaseStatus, public expiresAt: float64, public renewAfterSeconds: uint32, public session: Optional<PlaybackSession>, public errorCode: Optional<str>, public error: Optional<str>) {
    }
}

export type PlaybackLeaseDecision =
    | { kind: "invalid" }
    | { kind: "terminal" }
    | { kind: "expired" }
    | { kind: "pending" }
    | { kind: "ready" };

export const playbackLeaseDecisionInvalid = (): PlaybackLeaseDecision => ({ kind: "invalid" });

export const playbackLeaseDecisionTerminal = (): PlaybackLeaseDecision => ({ kind: "terminal" });

export const playbackLeaseDecisionExpired = (): PlaybackLeaseDecision => ({ kind: "expired" });

export const playbackLeaseDecisionPending = (): PlaybackLeaseDecision => ({ kind: "pending" });

export const playbackLeaseDecisionReady = (): PlaybackLeaseDecision => ({ kind: "ready" });

export function matchPlaybackLeaseDecision<R>(value: PlaybackLeaseDecision, cases: {
    invalid: (v: Extract<PlaybackLeaseDecision, { kind: "invalid" }>) => R;
    terminal: (v: Extract<PlaybackLeaseDecision, { kind: "terminal" }>) => R;
    expired: (v: Extract<PlaybackLeaseDecision, { kind: "expired" }>) => R;
    pending: (v: Extract<PlaybackLeaseDecision, { kind: "pending" }>) => R;
    ready: (v: Extract<PlaybackLeaseDecision, { kind: "ready" }>) => R;
}): R {
    return cases[value.kind as PlaybackLeaseDecision["kind"]](value as never);
}

export class PlaybackLeaseFacts {
    constructor (public expectedId: str, public actualId: str, public status: str, public hasSession: bool, public expiresAtMillis: float64, public nowMillis: int64, public heartbeat: bool, public sameDeliveryUrl: bool, public sameDeliveryKind: bool) {
    }
}

export type PlaybackLeaseStatus =
    | { kind: "starting" }
    | { kind: "ready" }
    | { kind: "failed" }
    | { kind: "expired" }
    | { kind: "released" };

export const playbackLeaseStatusStarting = (): PlaybackLeaseStatus => ({ kind: "starting" });

export const playbackLeaseStatusReady = (): PlaybackLeaseStatus => ({ kind: "ready" });

export const playbackLeaseStatusFailed = (): PlaybackLeaseStatus => ({ kind: "failed" });

export const playbackLeaseStatusExpired = (): PlaybackLeaseStatus => ({ kind: "expired" });

export const playbackLeaseStatusReleased = (): PlaybackLeaseStatus => ({ kind: "released" });

export function matchPlaybackLeaseStatus<R>(value: PlaybackLeaseStatus, cases: {
    starting: (v: Extract<PlaybackLeaseStatus, { kind: "starting" }>) => R;
    ready: (v: Extract<PlaybackLeaseStatus, { kind: "ready" }>) => R;
    failed: (v: Extract<PlaybackLeaseStatus, { kind: "failed" }>) => R;
    expired: (v: Extract<PlaybackLeaseStatus, { kind: "expired" }>) => R;
    released: (v: Extract<PlaybackLeaseStatus, { kind: "released" }>) => R;
}): R {
    return cases[value.kind as PlaybackLeaseStatus["kind"]](value as never);
}

export class PlaybackPauseDecision {
    constructor (public usesAnchor: bool, public replaceOnResume: bool, public anchorAfterOpenMillis: Optional<int64>) {
    }
}

export class PlaybackPauseFacts {
    constructor (public deliveryMode: str, public live: bool, public anchorMillis: Optional<int64>, public launchPositionMillis: int64, public playWhenReady: bool) {
    }
}

export type PlaybackPlatform =
    | { kind: "android" }
    | { kind: "android_tv" }
    | { kind: "desktop" }
    | { kind: "web" }
    | { kind: "tizen" }
    | { kind: "webos" }
    | { kind: "roku" }
    | { kind: "vizio" };

export const playbackPlatformAndroid = (): PlaybackPlatform => ({ kind: "android" });

export const playbackPlatformAndroidTv = (): PlaybackPlatform => ({ kind: "android_tv" });

export const playbackPlatformDesktop = (): PlaybackPlatform => ({ kind: "desktop" });

export const playbackPlatformWeb = (): PlaybackPlatform => ({ kind: "web" });

export const playbackPlatformTizen = (): PlaybackPlatform => ({ kind: "tizen" });

export const playbackPlatformWebos = (): PlaybackPlatform => ({ kind: "webos" });

export const playbackPlatformRoku = (): PlaybackPlatform => ({ kind: "roku" });

export const playbackPlatformVizio = (): PlaybackPlatform => ({ kind: "vizio" });

export function matchPlaybackPlatform<R>(value: PlaybackPlatform, cases: {
    android: (v: Extract<PlaybackPlatform, { kind: "android" }>) => R;
    android_tv: (v: Extract<PlaybackPlatform, { kind: "android_tv" }>) => R;
    desktop: (v: Extract<PlaybackPlatform, { kind: "desktop" }>) => R;
    web: (v: Extract<PlaybackPlatform, { kind: "web" }>) => R;
    tizen: (v: Extract<PlaybackPlatform, { kind: "tizen" }>) => R;
    webos: (v: Extract<PlaybackPlatform, { kind: "webos" }>) => R;
    roku: (v: Extract<PlaybackPlatform, { kind: "roku" }>) => R;
    vizio: (v: Extract<PlaybackPlatform, { kind: "vizio" }>) => R;
}): R {
    return cases[value.kind as PlaybackPlatform["kind"]](value as never);
}

/// Validated protocol support only; no account admission, grants or qualification.
export class PlaybackProtocol {
    constructor (public version: uint32, public nativeTorrentVersions: Seq<uint32>) {
    }
}

export class PlaybackRecoveryFacts {
    constructor (public serverManaged: bool, public networkFailure: bool, public alreadyAttempted: bool) {
    }
}

export class PlaybackSeekFacts {
    constructor (public currentMillis: int64, public deltaMillis: int64, public durationMillis: Optional<int64>, public rangeStartMillis: Optional<int64>, public rangeEndMillis: Optional<int64>) {
    }
}

export class PlaybackSession {
    constructor (public deliveryKind: Optional<PlaybackDeliveryKind>, public preferredAudioLanguage: Optional<str>, public preferredSubtitleLanguage: Optional<str>, public headers: Map<str,str>, public id: str, public url: str, public format: str, public mode: str, public videoMode: str, public audioMode: str, public position: float64, public timelineOffsetSeconds: Optional<float64>, public live: bool, public duration: float64, public audioTracks: Seq<MediaTrack>, public subtitleTracks: Seq<MediaTrack>, public subtitlesSupported: bool, public authorization: Optional<PlaybackAuthorization>) {
    }
}

export class PlaybackTimelineFacts {
    constructor (public deliveryMode: str, public launchPositionMillis: int64, public segmentPositionMillis: int64, public titleOffsetMillis: int64, public titlePositionMillis: int64, public nativeDurationMillis: Optional<int64>, public titleDurationMillis: Optional<int64>, public pauseAnchorMillis: Optional<int64>, public playerError: bool, public trustedPositionMillis: int64) {
    }
}

export class PlaybackTimelineProjection {
    constructor (public launchOffsetMillis: int64, public positionMillis: int64, public segmentPositionMillis: int64, public durationMillis: Optional<int64>, public updateTrustedPosition: bool) {
    }
}

export class PlaybackV2Request {
    constructor (public conversion: PlaybackConversion, public requestId: str, public streamId: str, public client: PlaybackClient, public position: float64, public forceGateway: bool, public audioTrack: Optional<uint32>, public subtitleTrack: Optional<uint32>, public audioLanguage: Optional<str>, public preferredAudioLanguage: Optional<str>, public preferredSubtitleLanguage: Optional<str>, public subtitlesOff: bool) {
    }
}

export type PreviewAction =
    | { kind: "Start" }
    | { kind: "Adopt" }
    | { kind: "Update" }
    | { kind: "Result" };

export const previewActionStart = (): PreviewAction => ({ kind: "Start" });

export const previewActionAdopt = (): PreviewAction => ({ kind: "Adopt" });

export const previewActionUpdate = (): PreviewAction => ({ kind: "Update" });

export const previewActionResult = (): PreviewAction => ({ kind: "Result" });

export function matchPreviewAction<R>(value: PreviewAction, cases: {
    Start: (v: Extract<PreviewAction, { kind: "Start" }>) => R;
    Adopt: (v: Extract<PreviewAction, { kind: "Adopt" }>) => R;
    Update: (v: Extract<PreviewAction, { kind: "Update" }>) => R;
    Result: (v: Extract<PreviewAction, { kind: "Result" }>) => R;
}): R {
    return cases[value.kind as PreviewAction["kind"]](value as never);
}

export type PreviewDecision =
    | { kind: "Retain" }
    | { kind: "BeginSettled" }
    | { kind: "BeginImmediate" }
    | { kind: "Accept" }
    | { kind: "Reject" }
    | { kind: "Cancelled" }
    | { kind: "Failed" }
    | { kind: "Ready" };

export const previewDecisionRetain = (): PreviewDecision => ({ kind: "Retain" });

export const previewDecisionBeginSettled = (): PreviewDecision => ({ kind: "BeginSettled" });

export const previewDecisionBeginImmediate = (): PreviewDecision => ({ kind: "BeginImmediate" });

export const previewDecisionAccept = (): PreviewDecision => ({ kind: "Accept" });

export const previewDecisionReject = (): PreviewDecision => ({ kind: "Reject" });

export const previewDecisionCancelled = (): PreviewDecision => ({ kind: "Cancelled" });

export const previewDecisionFailed = (): PreviewDecision => ({ kind: "Failed" });

export const previewDecisionReady = (): PreviewDecision => ({ kind: "Ready" });

export function matchPreviewDecision<R>(value: PreviewDecision, cases: {
    Retain: (v: Extract<PreviewDecision, { kind: "Retain" }>) => R;
    BeginSettled: (v: Extract<PreviewDecision, { kind: "BeginSettled" }>) => R;
    BeginImmediate: (v: Extract<PreviewDecision, { kind: "BeginImmediate" }>) => R;
    Accept: (v: Extract<PreviewDecision, { kind: "Accept" }>) => R;
    Reject: (v: Extract<PreviewDecision, { kind: "Reject" }>) => R;
    Cancelled: (v: Extract<PreviewDecision, { kind: "Cancelled" }>) => R;
    Failed: (v: Extract<PreviewDecision, { kind: "Failed" }>) => R;
    Ready: (v: Extract<PreviewDecision, { kind: "Ready" }>) => R;
}): R {
    return cases[value.kind as PreviewDecision["kind"]](value as never);
}

export class PreviewInput {
    constructor (public action: PreviewAction, public requestedKey: str, public activeKey: Optional<str>, public running: bool, public hasSources: bool, public done: bool, public failed: bool, public ownerMatches: bool, public elapsedMillis: Optional<int64>, public reuseBudgetMillis: Optional<int64>) {
    }
}

export type PreviewRoute =
    | { kind: "Details" }
    | { kind: "Sources" }
    | { kind: "Player" }
    | { kind: "Other" };

export const previewRouteDetails = (): PreviewRoute => ({ kind: "Details" });

export const previewRouteSources = (): PreviewRoute => ({ kind: "Sources" });

export const previewRoutePlayer = (): PreviewRoute => ({ kind: "Player" });

export const previewRouteOther = (): PreviewRoute => ({ kind: "Other" });

export function matchPreviewRoute<R>(value: PreviewRoute, cases: {
    Details: (v: Extract<PreviewRoute, { kind: "Details" }>) => R;
    Sources: (v: Extract<PreviewRoute, { kind: "Sources" }>) => R;
    Player: (v: Extract<PreviewRoute, { kind: "Player" }>) => R;
    Other: (v: Extract<PreviewRoute, { kind: "Other" }>) => R;
}): R {
    return cases[value.kind as PreviewRoute["kind"]](value as never);
}

export class PreviewScopeDecision {
    constructor (public key: Optional<str>, public keep: bool) {
    }
}

export class PreviewScopeInput {
    constructor (public profileId: Optional<str>, public mediaType: str, public mediaId: str, public hasEpisode: bool, public activeKey: Optional<str>, public route: PreviewRoute, public releasing: bool) {
    }
}

export class Profile {
    constructor (public raw: Map<str,JsonValue>, public id: str, public name: str, public avatar: Optional<str>, public primary: Optional<bool>, public avatarStyle: Optional<str>, public avatarChoice: Optional<float64>, public kid: Optional<bool>, public setupComplete: Optional<bool>) {
    }
}

/// The single operation `Render` implements.
export class RenderOperation {
    constructor () {
    }
}

/// Request for a side-effect passed from the Core to the Shell.
/// 
/// The `EffectId` links the `Request` with the corresponding call to [`Core::resolve`] to pass the data back
/// to the [`App::update`] function (wrapped in the event provided to the capability originating the effect).
export class Request {
    constructor (public id: uint32, public effect: Effect) {
    }
}

/// A batch of effect requests from the Core to the Shell, as serialised by
/// [`Bridge::update`] and [`Bridge::resolve`].
/// 
/// The wire format is identical to `Vec<Request<Eff>>` (the newtype is
/// `serde(transparent)`), so existing shell code that already deserialises
/// a `Vec<Request>` remains binary-compatible.
/// 
/// Registering this type with the type-generation system causes the code
/// generators to emit a `Requests` type (with a `value` field containing the
/// list) together with a top-level `bincodeDeserialize` / `BincodeDeserialize`
/// helper, replacing the hand-written extension files that were previously
/// appended by `add_extensions()`.
export class Requests {
    constructor (public value: Seq<Request>) {
    }
}

/// The catalogs and live search behind one query; the Live TV section follows
/// the catalog sections. An empty query searches nothing.
export class SearchPlan {
    constructor (public query: str, public sections: Seq<SearchSectionPlan>, public sectionLimit: uint32, public live: bool, public liveRequestLimit: uint32, public liveTitle: str) {
    }
}

/// One catalog searched for a query, in display order.
export class SearchSectionPlan {
    constructor (public catalogIndex: uint32, public title: str) {
    }
}

export class Session {
    constructor (public sessionId: str, public accountId: str, public profileId: Optional<str>, public accessToken: str, public refreshToken: str, public expiresIn: float64) {
    }
}

export class SourceFailure {
    constructor (public source: str, public code: Optional<str>, public message: str) {
    }
}

/// Safe source labels shared by native and web renderers, separate from source identity.
export class SourcePresentation {
    constructor (public title: str, public body: str, public providerKey: str, public providerLabel: str) {
    }
}

export class SourceProducerOutcome {
    constructor (public sourceId: str, public label: str, public errorCode: Optional<str>, public errorMessage: Optional<str>) {
    }
}

export class SourceRank {
    constructor (public rank: float64, public likely: bool, public best: bool) {
    }
}

/// One rank per input source and a stable display order; never a playback choice.
export class SourceRanks {
    constructor (public ranks: Seq<SourceRank>, public orderedIndices: Seq<uint32>) {
    }
}

export class SourcesPollState {
    constructor (public after: float64, public sources: Seq<MediaSource>, public polls: uint32, public errors: Optional<Seq<SourceFailure>>, public producers: Seq<SourceProducerOutcome>) {
    }
}

export class SourcesPollStep {
    constructor (public state: SourcesPollState, public sources: Seq<MediaSource>, public done: bool, public producers: Seq<SourceProducerOutcome>) {
    }
}

export type StorageOperation =
    | { kind: "Load" }
    | { kind: "Save"; value: str }
    | { kind: "Clear" };

export const storageOperationLoad = (): StorageOperation => ({ kind: "Load" });

export const storageOperationSave = (value: str): StorageOperation => ({ kind: "Save", value });

export const storageOperationClear = (): StorageOperation => ({ kind: "Clear" });

export function matchStorageOperation<R>(value: StorageOperation, cases: {
    Load: (v: Extract<StorageOperation, { kind: "Load" }>) => R;
    Save: (v: Extract<StorageOperation, { kind: "Save" }>) => R;
    Clear: (v: Extract<StorageOperation, { kind: "Clear" }>) => R;
}): R {
    return cases[value.kind as StorageOperation["kind"]](value as never);
}

export type StorageResult =
    | { kind: "Ok"; value: Optional<str> }
    | { kind: "Err"; value: str };

export const storageResultOk = (value: Optional<str>): StorageResult => ({ kind: "Ok", value });

export const storageResultErr = (value: str): StorageResult => ({ kind: "Err", value });

export function matchStorageResult<R>(value: StorageResult, cases: {
    Ok: (v: Extract<StorageResult, { kind: "Ok" }>) => R;
    Err: (v: Extract<StorageResult, { kind: "Err" }>) => R;
}): R {
    return cases[value.kind as StorageResult["kind"]](value as never);
}

export class UpNextGateDecision {
    constructor (public attemptedKey: Optional<str>, public resumeAwaitingKey: Optional<str>, public start: bool) {
    }
}

export class UpNextGateInput {
    constructor (public mediaKey: str, public attemptedKey: Optional<str>, public resumeAwaitingKey: Optional<str>, public ended: bool, public eligible: bool, public continuationBusy: bool, public blocked: bool) {
    }
}

export class UpNextPlaybackDecision {
    constructor (public attemptedKey: Optional<str>, public resumeAwaitingKey: Optional<str>) {
    }
}

export class UpNextPlaybackInput {
    constructor (public mediaKey: str, public previousKey: Optional<str>, public attemptedKey: Optional<str>, public resumeAwaitingKey: Optional<str>, public explicitResume: bool, public positionMillis: int64, public durationMillis: Optional<int64>) {
    }
}

export class ViewModel {
    constructor (public phase: Phase, public identity: Optional<Identity>, public selectedProfileId: Optional<str>, public error: Optional<str>, public errorStatus: Optional<uint16>) {
    }
}

export class VizioAppConfig {
    constructor (public appId: str, public nameSpace: uint16, public message: Optional<str>) {
    }
}

export class VizioControllerOutput {
    constructor (public kind: VizioControllerOutputKind, public requestId: Optional<uint32>, public request: Optional<VizioRequest>, public result: Optional<Map<str,JsonValue>>, public error: Optional<VizioFailure>, public credentialChanged: bool) {
    }
}

export type VizioControllerOutputKind =
    | { kind: "request" }
    | { kind: "complete" }
    | { kind: "error" };

export const vizioControllerOutputKindRequest = (): VizioControllerOutputKind => ({ kind: "request" });

export const vizioControllerOutputKindComplete = (): VizioControllerOutputKind => ({ kind: "complete" });

export const vizioControllerOutputKindError = (): VizioControllerOutputKind => ({ kind: "error" });

export function matchVizioControllerOutputKind<R>(value: VizioControllerOutputKind, cases: {
    request: (v: Extract<VizioControllerOutputKind, { kind: "request" }>) => R;
    complete: (v: Extract<VizioControllerOutputKind, { kind: "complete" }>) => R;
    error: (v: Extract<VizioControllerOutputKind, { kind: "error" }>) => R;
}): R {
    return cases[value.kind as VizioControllerOutputKind["kind"]](value as never);
}

export class VizioDiscoveryCandidate {
    constructor (public host: str, public port: uint16) {
    }
}

export class VizioFailure {
    constructor (public kind: VizioFailureKind, public message: str, public retryable: bool, public protocolStatus: Optional<str>) {
    }
}

export type VizioFailureKind =
    | { kind: "invalidConfig" }
    | { kind: "invalidInput" }
    | { kind: "authentication" }
    | { kind: "invalidParameter" }
    | { kind: "endpointNotFound" }
    | { kind: "busy" }
    | { kind: "tooManyPairedDevices" }
    | { kind: "transport" }
    | { kind: "invalidResponse" }
    | { kind: "httpStatus" };

export const vizioFailureKindInvalidConfig = (): VizioFailureKind => ({ kind: "invalidConfig" });

export const vizioFailureKindInvalidInput = (): VizioFailureKind => ({ kind: "invalidInput" });

export const vizioFailureKindAuthentication = (): VizioFailureKind => ({ kind: "authentication" });

export const vizioFailureKindInvalidParameter = (): VizioFailureKind => ({ kind: "invalidParameter" });

export const vizioFailureKindEndpointNotFound = (): VizioFailureKind => ({ kind: "endpointNotFound" });

export const vizioFailureKindBusy = (): VizioFailureKind => ({ kind: "busy" });

export const vizioFailureKindTooManyPairedDevices = (): VizioFailureKind => ({ kind: "tooManyPairedDevices" });

export const vizioFailureKindTransport = (): VizioFailureKind => ({ kind: "transport" });

export const vizioFailureKindInvalidResponse = (): VizioFailureKind => ({ kind: "invalidResponse" });

export const vizioFailureKindHttpStatus = (): VizioFailureKind => ({ kind: "httpStatus" });

export function matchVizioFailureKind<R>(value: VizioFailureKind, cases: {
    invalidConfig: (v: Extract<VizioFailureKind, { kind: "invalidConfig" }>) => R;
    invalidInput: (v: Extract<VizioFailureKind, { kind: "invalidInput" }>) => R;
    authentication: (v: Extract<VizioFailureKind, { kind: "authentication" }>) => R;
    invalidParameter: (v: Extract<VizioFailureKind, { kind: "invalidParameter" }>) => R;
    endpointNotFound: (v: Extract<VizioFailureKind, { kind: "endpointNotFound" }>) => R;
    busy: (v: Extract<VizioFailureKind, { kind: "busy" }>) => R;
    tooManyPairedDevices: (v: Extract<VizioFailureKind, { kind: "tooManyPairedDevices" }>) => R;
    transport: (v: Extract<VizioFailureKind, { kind: "transport" }>) => R;
    invalidResponse: (v: Extract<VizioFailureKind, { kind: "invalidResponse" }>) => R;
    httpStatus: (v: Extract<VizioFailureKind, { kind: "httpStatus" }>) => R;
}): R {
    return cases[value.kind as VizioFailureKind["kind"]](value as never);
}

export type VizioHttpMethod =
    | { kind: "GET" }
    | { kind: "PUT" };

export const vizioHttpMethodGet = (): VizioHttpMethod => ({ kind: "GET" });

export const vizioHttpMethodPut = (): VizioHttpMethod => ({ kind: "PUT" });

export function matchVizioHttpMethod<R>(value: VizioHttpMethod, cases: {
    GET: (v: Extract<VizioHttpMethod, { kind: "GET" }>) => R;
    PUT: (v: Extract<VizioHttpMethod, { kind: "PUT" }>) => R;
}): R {
    return cases[value.kind as VizioHttpMethod["kind"]](value as never);
}

export class VizioInputInfo {
    constructor (public cname: str, public name: str, public metaName: str, public current: bool, public hashValue: Optional<int64>) {
    }
}

export class VizioPairingChallenge {
    constructor (public challengeType: uint16, public token: uint64) {
    }
}

export class VizioPlatformSupport {
    constructor (public protocolAvailable: bool, public transport: VizioTransportSupport, public reason: str) {
    }
}

export class VizioProtocolResponse {
    constructor (public status: str, public detail: str, public raw: Map<str,JsonValue>) {
    }
}

export type VizioRemoteAction =
    | { kind: "KEYPRESS" }
    | { kind: "KEYDOWN" }
    | { kind: "KEYUP" };

export const vizioRemoteActionKeypress = (): VizioRemoteAction => ({ kind: "KEYPRESS" });

export const vizioRemoteActionKeydown = (): VizioRemoteAction => ({ kind: "KEYDOWN" });

export const vizioRemoteActionKeyup = (): VizioRemoteAction => ({ kind: "KEYUP" });

export function matchVizioRemoteAction<R>(value: VizioRemoteAction, cases: {
    KEYPRESS: (v: Extract<VizioRemoteAction, { kind: "KEYPRESS" }>) => R;
    KEYDOWN: (v: Extract<VizioRemoteAction, { kind: "KEYDOWN" }>) => R;
    KEYUP: (v: Extract<VizioRemoteAction, { kind: "KEYUP" }>) => R;
}): R {
    return cases[value.kind as VizioRemoteAction["kind"]](value as never);
}

export class VizioRemoteEvent {
    constructor (public codeSet: uint16, public code: uint16, public action: VizioRemoteAction) {
    }
}

export type VizioRemoteKey =
    | { kind: "SEEK_FWD" }
    | { kind: "SEEK_BACK" }
    | { kind: "PAUSE" }
    | { kind: "PLAY" }
    | { kind: "DOWN" }
    | { kind: "LEFT" }
    | { kind: "OK" }
    | { kind: "RIGHT" }
    | { kind: "UP" }
    | { kind: "BACK" }
    | { kind: "SMARTCAST" }
    | { kind: "CC_TOGGLE" }
    | { kind: "INFO" }
    | { kind: "MENU" }
    | { kind: "HOME" }
    | { kind: "VOL_DOWN" }
    | { kind: "VOL_UP" }
    | { kind: "MUTE_OFF" }
    | { kind: "MUTE_ON" }
    | { kind: "MUTE_TOGGLE" }
    | { kind: "PIC_MODE" }
    | { kind: "PIC_SIZE" }
    | { kind: "INPUT_NEXT" }
    | { kind: "CH_DOWN" }
    | { kind: "CH_UP" }
    | { kind: "CH_PREV" }
    | { kind: "EXIT" }
    | { kind: "POW_OFF" }
    | { kind: "POW_ON" }
    | { kind: "POW_TOGGLE" };

export const vizioRemoteKeySeekFwd = (): VizioRemoteKey => ({ kind: "SEEK_FWD" });

export const vizioRemoteKeySeekBack = (): VizioRemoteKey => ({ kind: "SEEK_BACK" });

export const vizioRemoteKeyPause = (): VizioRemoteKey => ({ kind: "PAUSE" });

export const vizioRemoteKeyPlay = (): VizioRemoteKey => ({ kind: "PLAY" });

export const vizioRemoteKeyDown = (): VizioRemoteKey => ({ kind: "DOWN" });

export const vizioRemoteKeyLeft = (): VizioRemoteKey => ({ kind: "LEFT" });

export const vizioRemoteKeyOk = (): VizioRemoteKey => ({ kind: "OK" });

export const vizioRemoteKeyRight = (): VizioRemoteKey => ({ kind: "RIGHT" });

export const vizioRemoteKeyUp = (): VizioRemoteKey => ({ kind: "UP" });

export const vizioRemoteKeyBack = (): VizioRemoteKey => ({ kind: "BACK" });

export const vizioRemoteKeySmartcast = (): VizioRemoteKey => ({ kind: "SMARTCAST" });

export const vizioRemoteKeyCcToggle = (): VizioRemoteKey => ({ kind: "CC_TOGGLE" });

export const vizioRemoteKeyInfo = (): VizioRemoteKey => ({ kind: "INFO" });

export const vizioRemoteKeyMenu = (): VizioRemoteKey => ({ kind: "MENU" });

export const vizioRemoteKeyHome = (): VizioRemoteKey => ({ kind: "HOME" });

export const vizioRemoteKeyVolDown = (): VizioRemoteKey => ({ kind: "VOL_DOWN" });

export const vizioRemoteKeyVolUp = (): VizioRemoteKey => ({ kind: "VOL_UP" });

export const vizioRemoteKeyMuteOff = (): VizioRemoteKey => ({ kind: "MUTE_OFF" });

export const vizioRemoteKeyMuteOn = (): VizioRemoteKey => ({ kind: "MUTE_ON" });

export const vizioRemoteKeyMuteToggle = (): VizioRemoteKey => ({ kind: "MUTE_TOGGLE" });

export const vizioRemoteKeyPicMode = (): VizioRemoteKey => ({ kind: "PIC_MODE" });

export const vizioRemoteKeyPicSize = (): VizioRemoteKey => ({ kind: "PIC_SIZE" });

export const vizioRemoteKeyInputNext = (): VizioRemoteKey => ({ kind: "INPUT_NEXT" });

export const vizioRemoteKeyChDown = (): VizioRemoteKey => ({ kind: "CH_DOWN" });

export const vizioRemoteKeyChUp = (): VizioRemoteKey => ({ kind: "CH_UP" });

export const vizioRemoteKeyChPrev = (): VizioRemoteKey => ({ kind: "CH_PREV" });

export const vizioRemoteKeyExit = (): VizioRemoteKey => ({ kind: "EXIT" });

export const vizioRemoteKeyPowOff = (): VizioRemoteKey => ({ kind: "POW_OFF" });

export const vizioRemoteKeyPowOn = (): VizioRemoteKey => ({ kind: "POW_ON" });

export const vizioRemoteKeyPowToggle = (): VizioRemoteKey => ({ kind: "POW_TOGGLE" });

export function matchVizioRemoteKey<R>(value: VizioRemoteKey, cases: {
    SEEK_FWD: (v: Extract<VizioRemoteKey, { kind: "SEEK_FWD" }>) => R;
    SEEK_BACK: (v: Extract<VizioRemoteKey, { kind: "SEEK_BACK" }>) => R;
    PAUSE: (v: Extract<VizioRemoteKey, { kind: "PAUSE" }>) => R;
    PLAY: (v: Extract<VizioRemoteKey, { kind: "PLAY" }>) => R;
    DOWN: (v: Extract<VizioRemoteKey, { kind: "DOWN" }>) => R;
    LEFT: (v: Extract<VizioRemoteKey, { kind: "LEFT" }>) => R;
    OK: (v: Extract<VizioRemoteKey, { kind: "OK" }>) => R;
    RIGHT: (v: Extract<VizioRemoteKey, { kind: "RIGHT" }>) => R;
    UP: (v: Extract<VizioRemoteKey, { kind: "UP" }>) => R;
    BACK: (v: Extract<VizioRemoteKey, { kind: "BACK" }>) => R;
    SMARTCAST: (v: Extract<VizioRemoteKey, { kind: "SMARTCAST" }>) => R;
    CC_TOGGLE: (v: Extract<VizioRemoteKey, { kind: "CC_TOGGLE" }>) => R;
    INFO: (v: Extract<VizioRemoteKey, { kind: "INFO" }>) => R;
    MENU: (v: Extract<VizioRemoteKey, { kind: "MENU" }>) => R;
    HOME: (v: Extract<VizioRemoteKey, { kind: "HOME" }>) => R;
    VOL_DOWN: (v: Extract<VizioRemoteKey, { kind: "VOL_DOWN" }>) => R;
    VOL_UP: (v: Extract<VizioRemoteKey, { kind: "VOL_UP" }>) => R;
    MUTE_OFF: (v: Extract<VizioRemoteKey, { kind: "MUTE_OFF" }>) => R;
    MUTE_ON: (v: Extract<VizioRemoteKey, { kind: "MUTE_ON" }>) => R;
    MUTE_TOGGLE: (v: Extract<VizioRemoteKey, { kind: "MUTE_TOGGLE" }>) => R;
    PIC_MODE: (v: Extract<VizioRemoteKey, { kind: "PIC_MODE" }>) => R;
    PIC_SIZE: (v: Extract<VizioRemoteKey, { kind: "PIC_SIZE" }>) => R;
    INPUT_NEXT: (v: Extract<VizioRemoteKey, { kind: "INPUT_NEXT" }>) => R;
    CH_DOWN: (v: Extract<VizioRemoteKey, { kind: "CH_DOWN" }>) => R;
    CH_UP: (v: Extract<VizioRemoteKey, { kind: "CH_UP" }>) => R;
    CH_PREV: (v: Extract<VizioRemoteKey, { kind: "CH_PREV" }>) => R;
    EXIT: (v: Extract<VizioRemoteKey, { kind: "EXIT" }>) => R;
    POW_OFF: (v: Extract<VizioRemoteKey, { kind: "POW_OFF" }>) => R;
    POW_ON: (v: Extract<VizioRemoteKey, { kind: "POW_ON" }>) => R;
    POW_TOGGLE: (v: Extract<VizioRemoteKey, { kind: "POW_TOGGLE" }>) => R;
}): R {
    return cases[value.kind as VizioRemoteKey["kind"]](value as never);
}

export class VizioRequest {
    constructor (public method: VizioHttpMethod, public url: str, public headers: Map<str,str>, public body: Optional<Map<str,JsonValue>>, public timeoutMillis: uint64, public maxResponseBytes: uint64) {
    }
}

export type VizioRequestResult =
    | { kind: "Ok"; value: VizioRequest }
    | { kind: "Err"; value: VizioFailure };

export const vizioRequestResultOk = (value: VizioRequest): VizioRequestResult => ({ kind: "Ok", value });

export const vizioRequestResultErr = (value: VizioFailure): VizioRequestResult => ({ kind: "Err", value });

export function matchVizioRequestResult<R>(value: VizioRequestResult, cases: {
    Ok: (v: Extract<VizioRequestResult, { kind: "Ok" }>) => R;
    Err: (v: Extract<VizioRequestResult, { kind: "Err" }>) => R;
}): R {
    return cases[value.kind as VizioRequestResult["kind"]](value as never);
}

export type VizioResponseResult =
    | { kind: "Ok"; value: VizioProtocolResponse }
    | { kind: "Err"; value: VizioFailure };

export const vizioResponseResultOk = (value: VizioProtocolResponse): VizioResponseResult => ({ kind: "Ok", value });

export const vizioResponseResultErr = (value: VizioFailure): VizioResponseResult => ({ kind: "Err", value });

export function matchVizioResponseResult<R>(value: VizioResponseResult, cases: {
    Ok: (v: Extract<VizioResponseResult, { kind: "Ok" }>) => R;
    Err: (v: Extract<VizioResponseResult, { kind: "Err" }>) => R;
}): R {
    return cases[value.kind as VizioResponseResult["kind"]](value as never);
}

export type VizioTransportSupport =
    | { kind: "native" }
    | { kind: "unavailable" };

export const vizioTransportSupportNative = (): VizioTransportSupport => ({ kind: "native" });

export const vizioTransportSupportUnavailable = (): VizioTransportSupport => ({ kind: "unavailable" });

export function matchVizioTransportSupport<R>(value: VizioTransportSupport, cases: {
    native: (v: Extract<VizioTransportSupport, { kind: "native" }>) => R;
    unavailable: (v: Extract<VizioTransportSupport, { kind: "unavailable" }>) => R;
}): R {
    return cases[value.kind as VizioTransportSupport["kind"]](value as never);
}
