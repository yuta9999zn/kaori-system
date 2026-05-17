"""
P2-S25 D3 — P2-ENC-001 field-level encryption utility.

AES-256-GCM authenticated encryption for column-level PII protection
(cccd / salary / contact details / contract numbers). Per-tenant key
loaded from Vault path (prod) or env var (dev) via the kaori_vault
helper.

Wire format
-----------
encrypt(plaintext, key) -> base64( version(1B) || IV(12B) || ciphertext+tag )
                                                                      ^^^
                                            GCM tag is appended by `Cipher`
                                            primitives — 16 bytes after the
                                            ciphertext body.

version byte = 1 today (single AES-256-GCM scheme). Future schemes
bump the version and decrypt() routes by leading byte.

K-rules
-------
K-5: this module is the data-layer side of PII redaction. Pair with
     redact_pii() at the LLM-call boundary. Encryption is at-rest;
     redaction is in-transit-to-external.
K-9: when encrypting NUMERIC(14,4) money fields, caller converts to
     str() first — encryption preserves the textual representation.
K-18: production key MUST live in Vault. Dev profile may read from
     KAORI_FIELD_KEY env var; the module logs a warning at boot if
     no Vault path is configured.
"""
from __future__ import annotations

import base64
import os
from dataclasses import dataclass
from typing import Optional

import structlog
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

log = structlog.get_logger()


_VERSION_V1 = 1                     # AES-256-GCM
_KEY_BYTES   = 32                   # 256 bits
_IV_BYTES    = 12                   # GCM-recommended nonce size


class CryptoError(Exception):
    """Raised on decrypt failure (bad tag, malformed ciphertext, etc.)."""


@dataclass(frozen=True)
class WrappedKey:
    """Container for a tenant key + its version. Returned by Vault
    resolver; consumed by encrypt/decrypt."""
    key_bytes: bytes
    version:   int

    def __post_init__(self):
        if len(self.key_bytes) != _KEY_BYTES:
            raise ValueError(
                f"AES-256-GCM key must be {_KEY_BYTES} bytes; got {len(self.key_bytes)}"
            )


def _aesgcm(key: bytes) -> AESGCM:
    if len(key) != _KEY_BYTES:
        raise ValueError(
            f"AES-256 key must be {_KEY_BYTES} bytes; got {len(key)}"
        )
    return AESGCM(key)


def encrypt_field(plaintext: str, key: WrappedKey) -> str:
    """Encrypt plaintext → base64 string suitable for TEXT column.

    Caller must hold the tenant's WrappedKey (resolved via Vault).
    Empty plaintext returns "" — null-friendly for NULLABLE columns.
    """
    if plaintext is None or plaintext == "":
        return ""
    if key.version != _VERSION_V1:
        raise ValueError(f"Unsupported key version {key.version}; expected {_VERSION_V1}")
    aes = _aesgcm(key.key_bytes)
    iv = os.urandom(_IV_BYTES)
    ct = aes.encrypt(iv, plaintext.encode("utf-8"), associated_data=None)
    blob = bytes([_VERSION_V1]) + iv + ct
    return base64.b64encode(blob).decode("ascii")


def decrypt_field(ciphertext_b64: str, key: WrappedKey) -> str:
    """Decrypt base64 → plaintext. Raises CryptoError on tampering."""
    if ciphertext_b64 is None or ciphertext_b64 == "":
        return ""
    try:
        blob = base64.b64decode(ciphertext_b64)
    except Exception as e:  # noqa: BLE001
        raise CryptoError(f"base64 decode failed: {e}") from e
    if len(blob) < 1 + _IV_BYTES + 16:    # version + IV + min tag size
        raise CryptoError("ciphertext too short")
    version = blob[0]
    if version != _VERSION_V1:
        raise CryptoError(
            f"Unsupported ciphertext version {version}; expected {_VERSION_V1}"
        )
    iv = blob[1:1 + _IV_BYTES]
    ct = blob[1 + _IV_BYTES:]
    aes = _aesgcm(key.key_bytes)
    try:
        pt = aes.decrypt(iv, ct, associated_data=None)
    except Exception as e:  # noqa: BLE001
        raise CryptoError(f"GCM decrypt failed (tampering or wrong key): {e}") from e
    return pt.decode("utf-8")


# ─── Key resolver — Vault prod / env dev ─────────────────────────────


def resolve_tenant_key(
    *,
    tenant_id: str,
    key_ref: str,
    vault_client: Optional[object] = None,
    dev_inline_key_env: str = "KAORI_FIELD_KEY",
) -> WrappedKey:
    """Resolve a tenant's field-encryption key.

    Production: `vault_client` reads from `key_ref` (Vault KV path).
    Development: `key_ref` may be the literal base64 key; or fall back
    to env var `KAORI_FIELD_KEY` (single-tenant test mode).

    Logs a warning if dev fallback is used — production deployments
    must wire vault_client.
    """
    if vault_client is not None:
        try:
            raw = vault_client.read(key_ref)   # implementation-defined
            if not raw:
                raise ValueError(f"Vault returned empty key at {key_ref}")
            key_b64 = raw if isinstance(raw, str) else raw.decode("utf-8")
            return WrappedKey(
                key_bytes=base64.b64decode(key_b64),
                version=_VERSION_V1,
            )
        except Exception as e:  # noqa: BLE001
            log.error("crypto.vault_resolve_failed",
                      tenant_id=tenant_id, key_ref=key_ref, error=str(e))
            raise

    # Dev fallbacks
    if key_ref and key_ref.startswith("inline:"):
        key_b64 = key_ref[len("inline:"):]
        log.warning("crypto.using_inline_key",
                    tenant_id=tenant_id,
                    note="inline key is DEV-ONLY; provision Vault for prod")
        return WrappedKey(
            key_bytes=base64.b64decode(key_b64),
            version=_VERSION_V1,
        )
    env_val = os.getenv(dev_inline_key_env)
    if env_val:
        log.warning("crypto.using_env_key",
                    tenant_id=tenant_id,
                    env_var=dev_inline_key_env,
                    note="env-var key is DEV-ONLY; provision Vault for prod")
        return WrappedKey(
            key_bytes=base64.b64decode(env_val),
            version=_VERSION_V1,
        )
    raise CryptoError(
        f"No key source available for tenant {tenant_id}: "
        f"no Vault client, no inline: prefix, no {dev_inline_key_env} env var."
    )


def generate_key_b64() -> str:
    """Generate a fresh AES-256 key as base64 string. Use during
    tenant onboarding to write into tenant_field_keys.key_ref (dev)
    or as the value pushed to Vault (prod)."""
    return base64.b64encode(os.urandom(_KEY_BYTES)).decode("ascii")
