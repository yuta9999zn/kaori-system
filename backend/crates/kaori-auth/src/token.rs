//! Token truy cập: JWT ký EdDSA (Ed25519).
//!
//! Khoá ký là bí mật `auth/jwt_signing_key` (PKCS#8 DER, base64 chuẩn), đến từ
//! kho bí mật (K-18). Token ngắn hạn (mặc định 15 phút); quyền đi trong token,
//! còn trạng thái phiên và sự đồng ý chính sách được kiểm lại ở mỗi request
//! (xem `extract`), nên đăng xuất có hiệu lực ngay.
//!
//! Hai loại token, phân biệt bằng `aud`, không dùng lẫn được:
//! - `kaori-api`: token truy cập;
//! - `kaori-mfa`: phiếu chờ mã MFA sau khi mật khẩu đúng, sống 5 phút.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation};
use kaori_core::Problem;
use kaori_infra::SecretStore;
use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::crypto::sha256_hex;
use crate::permission::{PlatformRole, Role};

pub const ISSUER: &str = "kaori";
pub const AUD_ACCESS: &str = "kaori-api";
pub const AUD_MFA: &str = "kaori-mfa";
/// Lệch đồng hồ chấp nhận giữa các máy chủ khi kiểm hạn token.
const LEEWAY_S: u64 = 30;

/// Chủ thể đăng nhập.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SubjectKind {
    /// Người dùng doanh nghiệp (`users`).
    User,
    /// Nhân viên Kaori (`platform_admins`).
    PlatformAdmin,
}

impl SubjectKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SubjectKind::User => "user",
            SubjectKind::PlatformAdmin => "platform_admin",
        }
    }

    /// Bảng chứa chủ thể. Tên cố định, không bao giờ lấy từ dữ liệu gửi lên.
    pub(crate) fn table(self) -> &'static str {
        match self {
            SubjectKind::User => "users",
            SubjectKind::PlatformAdmin => "platform_admins",
        }
    }
}

/// Quyền của người dùng tại một pháp nhân.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrantClaim {
    #[serde(rename = "e")]
    pub enterprise_id: Uuid,
    #[serde(rename = "r")]
    pub role: Role,
    #[serde(rename = "b", default, skip_serializing_if = "Option::is_none")]
    pub branch_id: Option<Uuid>,
    #[serde(rename = "d", default, skip_serializing_if = "Option::is_none")]
    pub department_id: Option<Uuid>,
}

/// Nội dung token truy cập.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claims {
    pub iss: String,
    pub aud: String,
    pub sub: Uuid,
    /// Mã phiên (họ refresh token). Kiểm ở mỗi request.
    pub sid: Uuid,
    pub kind: SubjectKind,
    pub iat: i64,
    pub exp: i64,
    pub jti: String,
    /// Phiên đã qua MFA.
    #[serde(default)]
    pub mfa: bool,
    /// Phiên bản quyền của tài khoản lúc cấp token; lệch với cơ sở dữ liệu thì
    /// token phải làm mới (quyền vừa đổi).
    #[serde(default)]
    pub ep: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ws: Option<Uuid>,
    /// Pháp nhân đang làm việc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ent: Option<Uuid>,
    /// Mọi pháp nhân được làm việc; tập này là phạm vi pháp nhân của phiên.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grants: Vec<GrantClaim>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prole: Option<PlatformRole>,
}

/// Phiếu chờ MFA: mật khẩu đã đúng, còn thiếu mã một lần.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChallengeClaims {
    pub iss: String,
    pub aud: String,
    pub sub: Uuid,
    pub kind: SubjectKind,
    pub iat: i64,
    pub exp: i64,
    pub jti: String,
    /// Pháp nhân người dùng chọn lúc đăng nhập, mang sang bước MFA.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ent: Option<Uuid>,
}

/// Khoá ký và kiểm token.
pub struct JwtKeys {
    kid: String,
    encoding: EncodingKey,
    decoding: DecodingKey,
}

impl std::fmt::Debug for JwtKeys {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JwtKeys")
            .field("kid", &self.kid)
            .finish_non_exhaustive()
    }
}

impl JwtKeys {
    pub const SECRET_NAME: &'static str = "auth/jwt_signing_key";

    /// Khoá Ed25519 mới, dạng PKCS#8 DER mã hoá base64: giá trị cho bí mật
    /// `auth/jwt_signing_key`.
    pub fn generate_pkcs8_base64() -> Result<String, Problem> {
        let doc = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
            .map_err(|_| Problem::internal_msg("sinh khoá Ed25519 thất bại"))?;
        Ok(STANDARD.encode(doc.as_ref()))
    }

    pub fn from_pkcs8_base64(b64: &str) -> Result<Self, Problem> {
        let der = STANDARD
            .decode(b64.trim())
            .map_err(|_| Problem::internal_msg("khoá ký JWT không phải base64"))?;
        let pair = Ed25519KeyPair::from_pkcs8_maybe_unchecked(&der)
            .map_err(|_| Problem::internal_msg("khoá ký JWT không phải khoá Ed25519 PKCS#8"))?;
        let public = pair.public_key().as_ref();
        Ok(JwtKeys {
            // Mã khoá: 16 ký tự đầu của băm khoá công khai. Đổi khoá thì mã đổi.
            kid: sha256_hex(public)[..16].to_string(),
            encoding: EncodingKey::from_ed_der(&der),
            decoding: DecodingKey::from_ed_der(public),
        })
    }

    pub async fn from_secrets(store: &dyn SecretStore) -> Result<Self, Problem> {
        let secret = store.get(Self::SECRET_NAME).await?;
        Self::from_pkcs8_base64(secret.expose())
    }

    pub fn kid(&self) -> &str {
        &self.kid
    }

    pub fn sign<T: Serialize>(&self, claims: &T) -> Result<String, Problem> {
        let mut header = Header::new(Algorithm::EdDSA);
        header.kid = Some(self.kid.clone());
        jsonwebtoken::encode(&header, claims, &self.encoding)
            .map_err(|e| Problem::internal_msg(format!("ký JWT thất bại: {e}")))
    }

    /// Kiểm chữ ký, nơi phát hành, đối tượng (`aud`) và hạn dùng.
    pub fn verify<T: DeserializeOwned>(&self, token: &str, audience: &str) -> Result<T, Problem> {
        let header = jsonwebtoken::decode_header(token).map_err(|e| invalid().with_source(e))?;
        if header.alg != Algorithm::EdDSA || header.kid.as_deref() != Some(self.kid.as_str()) {
            return Err(invalid());
        }
        let mut v = Validation::new(Algorithm::EdDSA);
        v.set_issuer(&[ISSUER]);
        v.set_audience(&[audience]);
        v.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        v.leeway = LEEWAY_S;
        jsonwebtoken::decode::<T>(token, &self.decoding, &v)
            .map(|d| d.claims)
            .map_err(|e| match e.kind() {
                ErrorKind::ExpiredSignature => Problem::unauthenticated(
                    "AUTH.TOKEN_EXPIRED",
                    "Phiên đăng nhập đã hết hạn. Hãy làm mới token hoặc đăng nhập lại.",
                ),
                _ => invalid().with_source(e),
            })
    }
}

fn invalid() -> Problem {
    Problem::unauthenticated("AUTH.TOKEN_INVALID", "Token không hợp lệ. Hãy đăng nhập lại.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use kaori_core::ErrorClass;

    fn keys() -> JwtKeys {
        JwtKeys::from_pkcs8_base64(&JwtKeys::generate_pkcs8_base64().unwrap_or_default())
            .unwrap_or_else(|e| panic!("{e:?}"))
    }

    fn claims(aud: &str, exp_in: i64) -> Claims {
        let now = chrono::Utc::now().timestamp();
        Claims {
            iss: ISSUER.into(),
            aud: aud.into(),
            sub: Uuid::now_v7(),
            sid: Uuid::now_v7(),
            kind: SubjectKind::User,
            iat: now,
            exp: now + exp_in,
            jti: "j".into(),
            mfa: false,
            ep: 0,
            ws: Some(Uuid::now_v7()),
            ent: Some(Uuid::now_v7()),
            grants: vec![],
            prole: None,
        }
    }

    #[test]
    fn a_signed_token_verifies_and_round_trips() {
        let k = keys();
        let c = claims(AUD_ACCESS, 600);
        let t = k.sign(&c).unwrap_or_default();
        assert_eq!(k.verify::<Claims>(&t, AUD_ACCESS).ok(), Some(c));
    }

    #[test]
    fn expired_tampered_foreign_and_wrong_audience_tokens_are_refused() {
        let k = keys();
        let expired = k.sign(&claims(AUD_ACCESS, -120)).unwrap_or_default();
        let e = k.verify::<Claims>(&expired, AUD_ACCESS).err().map(|p| p.code.clone());
        assert_eq!(e.as_deref(), Some("AUTH.TOKEN_EXPIRED"));

        let good = k.sign(&claims(AUD_ACCESS, 600)).unwrap_or_default();
        // Sửa một ký tự của phần nội dung: chữ ký không còn khớp.
        let mut parts: Vec<String> = good.split('.').map(str::to_string).collect();
        let flipped = if parts[1].ends_with('A') { 'B' } else { 'A' };
        parts[1].pop();
        parts[1].push(flipped);
        let tampered = parts.join(".");

        let foreign = keys().sign(&claims(AUD_ACCESS, 600)).unwrap_or_default();
        let challenge_as_access = k.sign(&claims(AUD_MFA, 600)).unwrap_or_default();
        for t in [
            tampered.as_str(),
            foreign.as_str(),
            challenge_as_access.as_str(),
            "không-phải-jwt",
        ] {
            let p = k.verify::<Claims>(t, AUD_ACCESS).err();
            assert_eq!(p.as_ref().map(|p| p.class), Some(ErrorClass::Unauthenticated), "{t}");
            assert_eq!(p.map(|p| p.code.clone()).as_deref(), Some("AUTH.TOKEN_INVALID"));
        }
    }

    #[test]
    fn an_unsigned_token_is_refused() {
        let k = keys();
        let body = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(serde_json::to_vec(&claims(AUD_ACCESS, 600)).unwrap_or_default());
        let header =
            base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(format!(r#"{{"alg":"none","kid":"{}"}}"#, k.kid()));
        assert!(k.verify::<Claims>(&format!("{header}.{body}."), AUD_ACCESS).is_err());
    }

    #[test]
    fn a_signed_token_whose_time_claims_have_the_wrong_type_is_refused() {
        // GHSA-h395-gr6q-cpjc: jsonwebtoken < 10.3 bỏ qua kiểm hạn khi `exp` sai
        // kiểu. Token ở đây còn được ký bằng chính khoá của hệ thống mà vẫn phải bị
        // từ chối. (`nbf` không dùng và không bật kiểm, nên không thuộc phạm vi.)
        let k = keys();
        let mut c = serde_json::to_value(claims(AUD_ACCESS, -3600)).unwrap_or_default();
        c["exp"] = serde_json::json!("99999999999");
        let token = k.sign(&c).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(k.verify::<Claims>(&token, AUD_ACCESS).is_err(), "exp dạng chuỗi");
        // Đọc vào kiểu tự do (không có struct che chắn): chỉ còn bản vá của thư viện.
        assert!(
            k.verify::<serde_json::Value>(&token, AUD_ACCESS).is_err(),
            "exp dạng chuỗi, đọc vào kiểu tự do"
        );
    }

    /// Ký thẳng bằng khoá của hệ thống với header và claim tuỳ ý (giả kẻ đã có
    /// token hợp lệ rồi sửa các trường khác ngoài chữ ký).
    fn sign_raw(k: &JwtKeys, kid: &str, claims: &serde_json::Value) -> String {
        let mut header = Header::new(Algorithm::EdDSA);
        header.kid = Some(kid.to_string());
        jsonwebtoken::encode(&header, claims, &k.encoding).unwrap_or_else(|e| panic!("{e:?}"))
    }

    #[test]
    fn a_token_signed_by_our_key_is_still_refused_when_kid_iss_or_exp_is_wrong() {
        let k = keys();
        let good = serde_json::to_value(claims(AUD_ACCESS, 600)).unwrap_or_default();
        assert!(
            k.verify::<serde_json::Value>(&sign_raw(&k, k.kid(), &good), AUD_ACCESS)
                .is_ok(),
            "mẫu đúng"
        );
        // kid khác: khoá đã thay hay token của khoá khác, không nhận dù chữ ký khớp.
        assert!(
            k.verify::<serde_json::Value>(&sign_raw(&k, "khoa-khac", &good), AUD_ACCESS)
                .is_err(),
            "kid"
        );
        // Nơi phát hành khác.
        let mut c = good.clone();
        c["iss"] = serde_json::json!("ke-khac");
        assert!(
            k.verify::<serde_json::Value>(&sign_raw(&k, k.kid(), &c), AUD_ACCESS)
                .is_err(),
            "iss"
        );
        // Không có exp: token không bao giờ hết hạn, phải bị từ chối kể cả khi đọc vào kiểu tự do.
        let mut c = good;
        if let Some(o) = c.as_object_mut() {
            o.remove("exp");
        }
        assert!(
            k.verify::<serde_json::Value>(&sign_raw(&k, k.kid(), &c), AUD_ACCESS)
                .is_err(),
            "thiếu exp"
        );
    }
}
