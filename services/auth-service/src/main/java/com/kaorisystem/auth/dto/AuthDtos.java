package com.kaorisystem.auth.dto;

import jakarta.validation.constraints.Email;
import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.Size;
import lombok.Data;

public class AuthDtos {

    @Data
    public static class LoginRequest {
        @NotBlank @Email
        private String email;
        @NotBlank
        private String password;
    }

    @Data
    public static class LoginResponse {
        private String accessToken;
        private String refreshToken;
        private String role;
        private String enterpriseId;
        private String userId;
    }

    @Data
    public static class RefreshRequest {
        @NotBlank
        private String refreshToken;
    }

    @Data
    public static class ForgotPasswordRequest {
        @NotBlank @Email
        private String email;
    }

    @Data
    public static class ResetPasswordRequest {
        @NotBlank
        private String token;
        @NotBlank @Size(min = 8, max = 100)
        private String newPassword;
    }

    @Data
    public static class ActivateKeyRequest {
        @NotBlank
        private String workspaceKey;
        @NotBlank @Email
        private String adminEmail;
        @NotBlank @Size(min = 8, max = 100)
        private String adminPassword;
        private String adminName;
    }

    @Data
    public static class ErrorResponse {
        private int status;
        private String error;
        private String message;
        private Long lockoutRemainingSeconds;

        public ErrorResponse(int status, String error, String message) {
            this.status = status;
            this.error = error;
            this.message = message;
        }
    }

    @Data
    public static class InviteUserRequest {
        @NotBlank @Email
        private String email;
        @NotBlank
        private String role;
        private String fullName;
        private String tempPassword;
    }

    @Data
    public static class ChangeRoleRequest {
        @NotBlank
        private String role;
    }

    /**
     * B3 PR #8 — second-leg payload of the platform admin 2-step login.
     * Carries the {@code mfa_challenge_token} returned by /auth/platform/login
     * + the 6-digit TOTP code from the admin's authenticator.
     */
    @Data
    public static class MfaVerifyRequest {
        @NotBlank
        private String mfaChallengeToken;
        @NotBlank @Size(min = 6, max = 6)
        private String code;
    }
}
