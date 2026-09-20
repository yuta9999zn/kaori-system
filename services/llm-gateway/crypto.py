"""
AES-256-GCM giải mã field — bản DECRYPT-ONLY cho llm-gateway.

Gateway chỉ cần ĐỌC khoá vendor của tenant (`tenant_llm_api_keys.api_key_enc`,
mig 075) để gọi Claude/ChatGPT bằng khoá của chính khách (BYOK, L1 của spec
2026-09-03). Nó không bao giờ ghi ciphertext — đường ghi nằm ở ai-orchestrator
`routers/llm_ops.py` + `/ai-preferences`. Vì vậy module này cố tình KHÔNG có
`encrypt_field`: gateway không có lý do gì để tạo ciphertext mới, và bớt được
một đường tấn công.

⚠️ WIRE FORMAT DÙNG CHUNG với `services/ai-orchestrator/shared/crypto.py`:

    base64( version(1B) || IV(12B) || GCM_ciphertext+tag )

Đổi định dạng ở một bên mà quên bên kia ⇒ mọi khoá tenant thành rác. Cùng
quy ước sao chép module như `kaori_vault.py` đã làm cho data-pipeline.

K-18: khoá field của tenant phải nằm trong Vault ở production profile;
dev mới được `inline:` / env var.
"""
from __future__ import annotations

import base64
import os
from dataclasses import dataclass
from typing import Optional

import structlog

from cryptography.hazmat.primitives.ciphers.aead import AESGCM

log = structlog.get_logger()


_VERSION_V1 = 1     # AES-256-GCM — phải khớp ai-orchestrator/shared/crypto.py
_KEY_BYTES = 32     # 256 bit
_IV_BYTES = 12      # nonce khuyến nghị của GCM


class CryptoError(Exception):
    """Giải mã thất bại (sai tag, ciphertext hỏng, version lạ)."""


@dataclass(frozen=True)
class WrappedKey:
    """Khoá field của tenant + version nó đến từ (tenant_field_keys.version).

    `version` là version KHOÁ TENANT (tăng mỗi lần rotate), không phải
    version của định dạng wire — cái đó là hằng `_VERSION_V1`.
    """
    key_bytes: bytes
    version: int

    def __post_init__(self):
        if len(self.key_bytes) != _KEY_BYTES:
            raise ValueError(
                f"AES-256-GCM key must be {_KEY_BYTES} bytes; got {len(self.key_bytes)}"
            )
        if self.version < 1:
            raise ValueError(
                f"WrappedKey.version must be >= 1 (tenant key version); got {self.version}"
            )


def decrypt_field(ciphertext_b64: str, key: WrappedKey) -> str:
    """base64 → plaintext. Raise CryptoError nếu ciphertext bị sửa."""
    if ciphertext_b64 is None or ciphertext_b64 == "":
        return ""
    try:
        blob = base64.b64decode(ciphertext_b64)
    except Exception as e:  # noqa: BLE001
        raise CryptoError(f"base64 decode failed: {e}") from e
    if len(blob) < 1 + _IV_BYTES + 16:   # version + IV + tag tối thiểu
        raise CryptoError("ciphertext too short")
    version = blob[0]
    if version != _VERSION_V1:
        raise CryptoError(
            f"Unsupported ciphertext version {version}; expected {_VERSION_V1}"
        )
    iv = blob[1:1 + _IV_BYTES]
    ct = blob[1 + _IV_BYTES:]
    try:
        pt = AESGCM(key.key_bytes).decrypt(iv, ct, associated_data=None)
    except Exception as e:  # noqa: BLE001
        raise CryptoError(f"GCM decrypt failed (tampering or wrong key): {e}") from e
    return pt.decode("utf-8")


def _is_production() -> bool:
    return os.getenv("KAORI_PROFILE", "dev") in ("production", "prod")


def resolve_tenant_key(
    *,
    tenant_id: str,
    key_ref: str,
    version: int = 1,
    vault_client: Optional[object] = None,
    dev_inline_key_env: str = "KAORI_FIELD_KEY",
) -> WrappedKey:
    """Lấy khoá field của tenant. Ba dạng `key_ref` (K-18):

      - ``vault:<path>``  — đọc Vault, mong đợi ``{"key": "<b64>"}``
      - ``inline:<b64>``  — khoá dev viết thẳng (TỪ CHỐI ở production)
      - ``""``            — env ``KAORI_FIELD_KEY`` (TỪ CHỐI ở production)

    Cùng ngữ nghĩa với `ai-orchestrator/shared/crypto.resolve_tenant_key`
    để hai service đọc được ciphertext của nhau.
    """
    if key_ref and key_ref.startswith("vault:"):
        path = key_ref[len("vault:"):]
        client = vault_client
        if client is None:
            try:
                from .kaori_vault import get_default_client
                client = get_default_client()
            except Exception as e:  # noqa: BLE001
                raise CryptoError(
                    f"K-18: vault: ref requires kaori_vault module; import failed: {e}"
                ) from e
        try:
            raw = client.read_sync(path) if hasattr(client, "read_sync") \
                else client.read(path)
        except Exception as e:  # noqa: BLE001
            log.error("crypto.vault_resolve_failed",
                      tenant_id=tenant_id, key_ref=key_ref, error=str(e))
            raise
        if isinstance(raw, dict):
            if "key" not in raw:
                raise CryptoError(
                    f"Vault path '{path}' missing required 'key' field; "
                    f"got keys {sorted(raw.keys())}"
                )
            key_b64 = raw["key"]
        else:
            key_b64 = raw.decode("utf-8") if isinstance(raw, bytes) else str(raw)
        return WrappedKey(key_bytes=base64.b64decode(key_b64), version=version)

    if _is_production():
        raise CryptoError(
            f"K-18: production profile requires key_ref starting with 'vault:' "
            f"for tenant {tenant_id}; got "
            f"{'<empty>' if not key_ref else key_ref[:20] + '...'}"
        )

    if key_ref and key_ref.startswith("inline:"):
        log.warning("crypto.using_inline_key", tenant_id=tenant_id,
                    note="inline key is DEV-ONLY; provision Vault for prod")
        return WrappedKey(
            key_bytes=base64.b64decode(key_ref[len("inline:"):]),
            version=version,
        )

    env_val = os.getenv(dev_inline_key_env)
    if env_val:
        log.warning("crypto.using_env_key", tenant_id=tenant_id,
                    env_var=dev_inline_key_env,
                    note="env-var key is DEV-ONLY; provision Vault for prod")
        return WrappedKey(key_bytes=base64.b64decode(env_val), version=version)

    raise CryptoError(
        f"No key source available for tenant {tenant_id}: no Vault path, "
        f"no inline: prefix, no {dev_inline_key_env} env var."
    )
