from functools import lru_cache
from pydantic_settings import BaseSettings


class Settings(BaseSettings):
    smtp_host: str = "smtp.gmail.com"
    smtp_port: int = 587
    smtp_user: str = ""
    smtp_password: str = ""
    smtp_from_name: str = "Kaori AI"
    smtp_tls: bool = True
    frontend_url: str = "http://localhost:3000"
    max_retries: int = 3
    retry_wait_seconds: float = 2.0

    class Config:
        env_file = ".env"
        env_prefix = ""
        # Env vars: SMTP_HOST, SMTP_PORT, SMTP_USER, SMTP_PASSWORD, FRONTEND_URL


@lru_cache
def get_settings() -> Settings:
    return Settings()
