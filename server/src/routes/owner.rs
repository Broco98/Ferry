//! "요청의 주인" 추출기. 이 요청이 어느 주인의 것인지는 여기 한 곳에서만 판정한다
//! (쿠키 → 세션 → 주인과 블로그 ID). 나중에 가입과 패스키를 붙일 때 이곳만 바꾼다.
//!
//! - 로그인(`POST /api/session`)을 뺀 모든 `/api`는 `routes::router`에서 [`require_owner`]를 먼저 거친다.
//!   로그인하지 않았거나 세션이 끝났으면 핸들러에 닿기 전에 401 `unauthorized`다.
//! - 핸들러는 `owner: Owner` 인자로 받아 `owner.blog`를 저장소에 넘긴다. 같은 요청에서 두 번 찾지 않도록
//!   찾은 주인을 요청 확장에 넣어 둔다.
//! - 판정하며 세션을 늘렸으면(하루에 한 번) [`require_owner`]가 응답에 세션 쿠키를 다시 실어
//!   브라우저의 쿠키도 30일로 늘린다. 추출기는 응답을 만질 수 없어서 미들웨어가 한다.

use axum::{
    extract::{FromRequestParts, OptionalFromRequestParts, Request, State},
    http::{header::SET_COOKIE, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar};

use crate::{
    error::{ApiError, ErrorCode},
    models::Owner,
    routes::{
        AppState,
        session::{SESSION_COOKIE, session_cookie},
    },
    services,
};

/// 이 요청에서 늘린 세션의 토큰. 추출기가 요청 확장에 넣고 [`require_owner`]가 읽는다.
#[derive(Clone)]
struct ExtendedSession(String);

impl FromRequestParts<AppState> for Owner {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        if let Some(owner) = parts.extensions.get::<Owner>() {
            return Ok(owner.clone());
        }
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar
            .get(SESSION_COOKIE)
            .ok_or_else(ApiError::unauthorized)?
            .value();
        let found = services::sessions::owner(&state.pool, state.clock.as_ref(), token)
            .await?
            .ok_or_else(ApiError::unauthorized)?;
        if found.extended {
            parts.extensions.insert(ExtendedSession(token.to_owned()));
        }
        parts.extensions.insert(found.owner.clone());
        Ok(found.owner)
    }
}

/// 로그인하지 않아도 부르는 라우트(그림 주소 `/media`)는 `Option<Owner>`로 받는다.
/// 로그인하지 않았거나 세션이 끝났으면 `None`이다. 판정은 위의 추출기와 같다.
impl OptionalFromRequestParts<AppState> for Owner {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Option<Self>, ApiError> {
        match <Owner as FromRequestParts<AppState>>::from_request_parts(parts, state).await {
            Ok(owner) => Ok(Some(owner)),
            Err(e) if e.code == ErrorCode::Unauthorized => Ok(None),
            Err(e) => Err(e),
        }
    }
}

/// `owner_api`의 route_layer. 모든 라우트 앞에서 "요청의 주인"을 판정하고,
/// 세션을 늘렸으면 응답에 세션 쿠키를 다시 싣는다. 핸들러가 쿠키를 직접 정한 응답(로그아웃)은 그대로 둔다.
pub async fn require_owner(
    State(state): State<AppState>,
    _owner: Owner,
    req: Request,
    next: Next,
) -> Response {
    let extended = req.extensions().get::<ExtendedSession>().cloned();
    let res = next.run(req).await;
    match extended {
        Some(ExtendedSession(token)) if !sets_session_cookie(&res) => {
            let jar = CookieJar::new().add(session_cookie(token, state.secure_cookies));
            (jar, res).into_response()
        }
        _ => res,
    }
}

fn sets_session_cookie(res: &Response) -> bool {
    res.headers()
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|v| Cookie::parse(v).ok())
        .any(|c| c.name() == SESSION_COOKIE)
}
