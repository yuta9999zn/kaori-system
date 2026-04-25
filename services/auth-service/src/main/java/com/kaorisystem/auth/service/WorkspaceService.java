package com.kaorisystem.auth.service;

import java.time.Instant;
import java.util.List;
import java.util.UUID;

import org.springframework.stereotype.Service;

/**
 * F-008 — Workspace Management service contract.
 *
 * Scope of THIS file (T-F008-01): contract only — types + method signatures
 * referenced by WorkspaceController. The concrete logic (repository access,
 * cursor decoding, plan validation, status transitions) is implemented in
 * T-F008-02 (WorkspaceService impl) + T-F008-03 (WorkspaceRepository) +
 * T-F008-04 (Workspace entity).
 *
 * Kept as a concrete class (not interface) to match the project's service
 * convention (AuthService, PlatformKeyService). Methods currently raise
 * UnsupportedOperationException; T-F008-02 replaces each body with real
 * logic backed by WorkspaceRepository.
 */
@Service
public class WorkspaceService {

    /**
     * Cursor-paginated list of workspaces, newest first.
     *
     * @param cursor opaque cursor from a previous response's meta.cursor, or null for the first page
     * @param limit  1–500 (controller clamps); service returns at most `limit` items
     */
    public WorkspacePage list(String cursor, int limit) {
        throw new UnsupportedOperationException("WorkspaceService.list — implemented in T-F008-02");
    }

    /**
     * Create a new workspace (and seed the owning enterprise if industry != null).
     * plan_code must reference an existing subscription_plans row.
     */
    public WorkspaceView create(String name, String planCode, String industry) {
        throw new UnsupportedOperationException("WorkspaceService.create — implemented in T-F008-02");
    }

    /**
     * Partial update. Any null parameter means "leave unchanged".
     *
     * @throws WorkspaceNotFoundException when the id does not exist or is already soft-deleted
     */
    public WorkspaceView update(UUID id, String name, String planCode, String status) {
        throw new UnsupportedOperationException("WorkspaceService.update — implemented in T-F008-02");
    }

    /**
     * Soft delete — sets status='inactive' and updates updated_at. Does not remove the row.
     *
     * @throws WorkspaceNotFoundException when the id does not exist
     */
    public WorkspaceView softDelete(UUID id) {
        throw new UnsupportedOperationException("WorkspaceService.softDelete — implemented in T-F008-02");
    }

    // =========================================================================
    // Return / value types
    // =========================================================================

    public record WorkspaceView(
            UUID    workspaceId,
            String  name,
            String  planCode,
            String  industry,
            String  status,
            Instant createdAt,
            Instant updatedAt
    ) {}

    public record WorkspacePage(
            List<WorkspaceView> items,
            String              nextCursor,
            long                total
    ) {}

    // =========================================================================
    // Exceptions
    // =========================================================================

    public static class WorkspaceNotFoundException extends RuntimeException {
        public WorkspaceNotFoundException(String msg) { super(msg); }
    }
}
