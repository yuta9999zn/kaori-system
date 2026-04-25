package com.kaorisystem.auth.service;

import com.kaorisystem.auth.model.Workspace;
import com.kaorisystem.auth.repository.WorkspaceRepository;
import com.kaorisystem.auth.repository.WorkspaceRepository.WorkspaceListRow;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.nio.charset.StandardCharsets;
import java.time.Instant;
import java.util.Base64;
import java.util.List;
import java.util.Set;
import java.util.UUID;

/**
 * F-008 — Workspace Management service (T-F008-02).
 *
 * Backed by Spring Data JPA via WorkspaceRepository. Cursor pagination is
 * keyset-based on (created_at, workspace_id) DESC; the cursor is a base64
 * blob of "{iso-instant}|{uuid}" so we never leak DB internals to clients
 * but still get a stable resume point even when timestamps tie.
 */
@Service
@RequiredArgsConstructor
@Slf4j
public class WorkspaceService {

    private static final Set<String> ALLOWED_STATUSES = Set.of("active", "inactive", "suspended");

    private final WorkspaceRepository workspaceRepository;

    @Transactional(readOnly = true)
    public WorkspacePage list(String cursor, int limit) {
        Cursor c = Cursor.decode(cursor);
        List<WorkspaceListRow> rows = (c == null)
                ? workspaceRepository.findFirstPage(limit)
                : workspaceRepository.findPageAfter(c.ts(), c.id(), limit);

        List<WorkspaceView> items = rows.stream().map(WorkspaceService::toView).toList();

        // Cursor for the next page = the keyset of the last row, or null when
        // we returned fewer rows than asked for (= reached the end).
        String nextCursor = null;
        if (!items.isEmpty() && items.size() == limit) {
            WorkspaceView tail = items.get(items.size() - 1);
            nextCursor = Cursor.encode(tail.createdAt(), tail.workspaceId());
        }

        long total = workspaceRepository.count();
        return new WorkspacePage(items, nextCursor, total);
    }

    @Transactional
    public WorkspaceView create(String name, String planCode, String industry) {
        if (workspaceRepository.findPlanCode(planCode).isEmpty()) {
            throw new InvalidPlanCodeException("Unknown plan_code: " + planCode);
        }

        Workspace w = new Workspace();
        w.setName(name);
        w.setPlanCode(planCode);
        w.setStatus("active");
        Workspace saved = workspaceRepository.save(w);

        // Industry lives on enterprises, not workspaces — seed the row so the
        // PATCH/GET round-trip surfaces it. F-013 onboarding may later rewrite
        // the enterprise name when an activation key is consumed.
        String returnedIndustry = null;
        if (industry != null && !industry.isBlank()) {
            workspaceRepository.seedEnterprise(saved.getWorkspaceId(), saved.getName(), industry);
            returnedIndustry = industry;
        }

        return new WorkspaceView(
                saved.getWorkspaceId(),
                saved.getName(),
                saved.getPlanCode(),
                returnedIndustry,
                saved.getStatus(),
                saved.getCreatedAt(),
                saved.getUpdatedAt()
        );
    }

    @Transactional
    public WorkspaceView update(UUID id, String name, String planCode, String status) {
        Workspace w = workspaceRepository.findById(id)
                .orElseThrow(() -> new WorkspaceNotFoundException("Workspace not found: " + id));

        if (planCode != null && workspaceRepository.findPlanCode(planCode).isEmpty()) {
            throw new InvalidPlanCodeException("Unknown plan_code: " + planCode);
        }
        if (status != null && !ALLOWED_STATUSES.contains(status)) {
            throw new InvalidStatusException(
                    "status must be one of " + ALLOWED_STATUSES + ", got: " + status);
        }

        if (name      != null) w.setName(name);
        if (planCode  != null) w.setPlanCode(planCode);
        if (status    != null) w.setStatus(status);

        Workspace saved = workspaceRepository.save(w);
        String industry = workspaceRepository.findIndustryByWorkspaceId(id).orElse(null);

        return new WorkspaceView(
                saved.getWorkspaceId(),
                saved.getName(),
                saved.getPlanCode(),
                industry,
                saved.getStatus(),
                saved.getCreatedAt(),
                saved.getUpdatedAt()
        );
    }

    @Transactional
    public WorkspaceView softDelete(UUID id) {
        Workspace w = workspaceRepository.findById(id)
                .orElseThrow(() -> new WorkspaceNotFoundException("Workspace not found: " + id));

        if (!"inactive".equals(w.getStatus())) {
            w.setStatus("inactive");
            workspaceRepository.save(w);
        }
        String industry = workspaceRepository.findIndustryByWorkspaceId(id).orElse(null);

        return new WorkspaceView(
                w.getWorkspaceId(),
                w.getName(),
                w.getPlanCode(),
                industry,
                w.getStatus(),
                w.getCreatedAt(),
                w.getUpdatedAt()
        );
    }

    // =========================================================================
    // Mappers
    // =========================================================================

    private static WorkspaceView toView(WorkspaceListRow r) {
        return new WorkspaceView(
                r.getWorkspaceId(),
                r.getName(),
                r.getPlanCode(),
                r.getIndustry(),
                r.getStatus(),
                r.getCreatedAt(),
                r.getUpdatedAt()
        );
    }

    // =========================================================================
    // Cursor codec
    // =========================================================================

    private record Cursor(Instant ts, UUID id) {
        static String encode(Instant ts, UUID id) {
            String raw = ts.toString() + "|" + id.toString();
            return Base64.getUrlEncoder().withoutPadding()
                    .encodeToString(raw.getBytes(StandardCharsets.UTF_8));
        }

        static Cursor decode(String cursor) {
            if (cursor == null || cursor.isBlank()) return null;
            try {
                String raw = new String(
                        Base64.getUrlDecoder().decode(cursor), StandardCharsets.UTF_8);
                int pipe = raw.indexOf('|');
                if (pipe <= 0 || pipe == raw.length() - 1) {
                    throw new InvalidCursorException("Malformed cursor");
                }
                return new Cursor(
                        Instant.parse(raw.substring(0, pipe)),
                        UUID.fromString(raw.substring(pipe + 1))
                );
            } catch (IllegalArgumentException | java.time.format.DateTimeParseException e) {
                throw new InvalidCursorException("Malformed cursor: " + e.getMessage());
            }
        }
    }

    // =========================================================================
    // Return / value types — kept identical to T-F008-01 stub so the controller
    // contract is unchanged.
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

    public static class InvalidPlanCodeException extends RuntimeException {
        public InvalidPlanCodeException(String msg) { super(msg); }
    }

    public static class InvalidStatusException extends RuntimeException {
        public InvalidStatusException(String msg) { super(msg); }
    }

    public static class InvalidCursorException extends RuntimeException {
        public InvalidCursorException(String msg) { super(msg); }
    }
}
