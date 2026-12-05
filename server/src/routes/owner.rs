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
