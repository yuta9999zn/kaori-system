package com.kaorisystem.auth.controller;

import com.fasterxml.jackson.annotation.JsonProperty;
import com.kaorisystem.auth.service.WorkspaceService;
import com.kaorisystem.auth.service.WorkspaceService.WorkspaceNotFoundException;
import com.kaorisystem.auth.service.WorkspaceService.WorkspacePage;
import com.kaorisystem.auth.service.WorkspaceService.WorkspaceView;
import jakarta.validation.Valid;
import jakarta.validation.constraints.Pattern;
import jakarta.validation.constraints.Size;
import lombok.Data;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PatchMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.RestController;

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;

/**
 * F-008 — Workspace Management CRUD (Platform portal P1).
 *
 * Security: SUPER_ADMIN / ADMIN only. Enforced at api-gateway JWT filter
 * before the request reaches this service (consistent with PlatformController).
 *
 * API contract (per phase_1_execution.md):
 *   GET    /api/v1/platform/workspaces?cursor=&limit=
 *   POST   /api/v1/platform/workspaces
 *   PATCH  /api/v1/platform/workspaces/{id}
 *   DELETE /api/v1/platform/workspaces/{id}   (soft delete → status='inactive')
 *
 * Envelope: { data, meta } on success; RFC 7807 Problem Details on error (K-14).
 */
@RestController
@RequestMapping("/api/v1/platform/workspaces")
@RequiredArgsConstructor
@Slf4j
public class WorkspaceController {

    private static final int DEFAULT_LIMIT = 50;
    private static final int MAX_LIMIT     = 500;

    private final WorkspaceService workspaceService;

    // =========================================================================
    // GET /api/v1/platform/workspaces?cursor=&limit=
    // =========================================================================
    @GetMapping
    public ResponseEntity<?> list(
            @RequestParam(value = "cursor", required = false) String cursor,
            @RequestParam(value = "limit",  required = false) Integer limit) {

        int effectiveLimit = (limit == null) ? DEFAULT_LIMIT : limit;
        if (effectiveLimit < 1 || effectiveLimit > MAX_LIMIT) {
            return problem(400, "/docs/errors/invalid-request", "Invalid limit",
                    "limit must be between 1 and " + MAX_LIMIT);
        }

        WorkspacePage page = workspaceService.list(cursor, effectiveLimit);

        Map<String, Object> meta = new LinkedHashMap<>();
        meta.put("cursor", page.nextCursor());
        meta.put("total",  page.total());

        return ResponseEntity.ok(Map.of(
                "data", page.items().stream().map(WorkspaceController::toJson).toList(),
                "meta", meta
        ));
    }

    // =========================================================================
    // POST /api/v1/platform/workspaces
    // =========================================================================
    @PostMapping
    public ResponseEntity<?> create(@Valid @RequestBody CreateWorkspaceRequest req) {
        WorkspaceView created = workspaceService.create(
                req.getName().trim(),
                req.getPlanCode().trim().toUpperCase(),
                req.getIndustry() == null ? null : req.getIndustry().trim()
        );

        log.info("platform.workspace.created workspace_id={} plan={}",
                created.workspaceId(), created.planCode());

        return ResponseEntity.status(HttpStatus.CREATED).body(Map.of("data", toJson(created)));
    }

    // =========================================================================
    // PATCH /api/v1/platform/workspaces/{id}
    // =========================================================================
    @PatchMapping("/{id}")
    public ResponseEntity<?> update(
            @PathVariable("id") String idStr,
            @Valid @RequestBody UpdateWorkspaceRequest req) {

        UUID id;
        try {
            id = UUID.fromString(idStr);
        } catch (IllegalArgumentException e) {
            return problem(400, "/docs/errors/invalid-id", "Invalid workspace ID",
                    "workspace_id must be a valid UUID");
        }

        if (req.isEmpty()) {
            return problem(400, "/docs/errors/invalid-request", "Empty update",
                    "At least one of name, plan_code, or status must be provided");
        }

        try {
            WorkspaceView updated = workspaceService.update(
                    id,
                    req.getName()     == null ? null : req.getName().trim(),
                    req.getPlanCode() == null ? null : req.getPlanCode().trim().toUpperCase(),
                    req.getStatus()   == null ? null : req.getStatus().trim().toLowerCase()
            );
            log.info("platform.workspace.updated workspace_id={}", id);
            return ResponseEntity.ok(Map.of("data", toJson(updated)));
        } catch (WorkspaceNotFoundException e) {
            return problem(404, "/docs/errors/workspace-not-found", "Workspace not found", e.getMessage());
        }
    }

    // =========================================================================
    // DELETE /api/v1/platform/workspaces/{id}   (soft delete → status='inactive')
    // =========================================================================
    @DeleteMapping("/{id}")
    public ResponseEntity<?> softDelete(@PathVariable("id") String idStr) {
        UUID id;
        try {
            id = UUID.fromString(idStr);
        } catch (IllegalArgumentException e) {
            return problem(400, "/docs/errors/invalid-id", "Invalid workspace ID",
                    "workspace_id must be a valid UUID");
        }

        try {
            WorkspaceView deactivated = workspaceService.softDelete(id);
            log.info("platform.workspace.deactivated workspace_id={}", id);
            return ResponseEntity.ok(Map.of("data", Map.of(
                    "workspace_id", deactivated.workspaceId(),
                    "status",       deactivated.status()
            )));
        } catch (WorkspaceNotFoundException e) {
            return problem(404, "/docs/errors/workspace-not-found", "Workspace not found", e.getMessage());
        }
    }

    // =========================================================================
    // Helpers
    // =========================================================================

    private static Map<String, Object> toJson(WorkspaceView w) {
        Map<String, Object> m = new LinkedHashMap<>();
        m.put("workspace_id", w.workspaceId());
        m.put("name",         w.name());
        m.put("plan_code",    w.planCode());
        m.put("industry",     w.industry() == null ? "" : w.industry());
        m.put("status",       w.status());
        m.put("created_at",   w.createdAt());
        m.put("updated_at",   w.updatedAt());
        return m;
    }

    private static ResponseEntity<Map<String, Object>> problem(
            int status, String type, String title, String detail) {
        return ResponseEntity.status(status).body(Map.of(
                "type",   type,
                "title",  title,
                "status", status,
                "detail", detail
        ));
    }

    // =========================================================================
    // Request DTOs
    // =========================================================================

    @Data
    public static class CreateWorkspaceRequest {
        @jakarta.validation.constraints.NotBlank
        @Size(min = 2, max = 200)
        private String name;

        @jakarta.validation.constraints.NotBlank
        @Size(max = 20)
        @Pattern(regexp = "^[A-Za-z0-9_-]{2,20}$",
                 message = "plan_code must be 2-20 alphanumeric characters (hyphen/underscore allowed)")
        @JsonProperty("plan_code")
        private String planCode;

        @Size(max = 100)
        private String industry;
    }

    @Data
    public static class UpdateWorkspaceRequest {
        @Size(min = 2, max = 200)
        private String name;

        @Size(max = 20)
        @Pattern(regexp = "^[A-Za-z0-9_-]{2,20}$",
                 message = "plan_code must be 2-20 alphanumeric characters (hyphen/underscore allowed)")
        @JsonProperty("plan_code")
        private String planCode;

        @Pattern(regexp = "^(active|inactive|suspended)$",
                 message = "status must be one of: active, inactive, suspended")
        private String status;

        public boolean isEmpty() {
            return name == null && planCode == null && status == null;
        }
    }

    // =========================================================================
    // Forward-reference service contract (implemented in T-F008-02)
    // =========================================================================
    //
    //   WorkspaceService will expose:
    //     WorkspacePage   list(String cursor, int limit);
    //     WorkspaceView   create(String name, String planCode, String industry);
    //     WorkspaceView   update(UUID id, String name, String planCode, String status)
    //                         throws WorkspaceNotFoundException;
    //     WorkspaceView   softDelete(UUID id) throws WorkspaceNotFoundException;
    //
    //   WorkspaceView  = record(UUID workspaceId, String name, String planCode,
    //                           String industry, String status,
    //                           Instant createdAt, Instant updatedAt)
    //   WorkspacePage  = record(List<WorkspaceView> items, String nextCursor, long total)
    //   WorkspaceNotFoundException extends RuntimeException
}
