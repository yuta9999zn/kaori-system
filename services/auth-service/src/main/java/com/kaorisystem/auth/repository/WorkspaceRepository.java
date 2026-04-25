package com.kaorisystem.auth.repository;

import com.kaorisystem.auth.model.Workspace;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Modifying;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;

import java.time.Instant;
import java.util.List;
import java.util.Optional;
import java.util.UUID;

public interface WorkspaceRepository extends JpaRepository<Workspace, UUID> {

    /**
     * Spring Data interface projection for the cursor-paginated list query.
     * Includes the first matching enterprise's `industry` (subselect) so the
     * controller can render it without a separate Enterprise entity round-trip.
     */
    interface WorkspaceListRow {
        UUID    getWorkspaceId();
        String  getName();
        String  getPlanCode();
        String  getStatus();
        Instant getCreatedAt();
        Instant getUpdatedAt();
        String  getIndustry();
    }

    // First page (no cursor) — newest first.
    @Query(value = """
        SELECT  w.workspace_id AS workspaceId,
                w.name         AS name,
                w.plan_code    AS planCode,
                w.status       AS status,
                w.created_at   AS createdAt,
                w.updated_at   AS updatedAt,
                (SELECT e.industry FROM enterprises e
                  WHERE e.workspace_id = w.workspace_id
                  ORDER BY e.created_at ASC LIMIT 1) AS industry
        FROM workspaces w
        ORDER BY w.created_at DESC, w.workspace_id DESC
        LIMIT :lim
        """, nativeQuery = true)
    List<WorkspaceListRow> findFirstPage(@Param("lim") int limit);

    // Subsequent pages — keyset on (created_at, workspace_id) DESC.
    // Tuple compare keeps ordering stable when several rows share a timestamp.
    @Query(value = """
        SELECT  w.workspace_id AS workspaceId,
                w.name         AS name,
                w.plan_code    AS planCode,
                w.status       AS status,
                w.created_at   AS createdAt,
                w.updated_at   AS updatedAt,
                (SELECT e.industry FROM enterprises e
                  WHERE e.workspace_id = w.workspace_id
                  ORDER BY e.created_at ASC LIMIT 1) AS industry
        FROM workspaces w
        WHERE (w.created_at, w.workspace_id) < (:cursorTs, :cursorId)
        ORDER BY w.created_at DESC, w.workspace_id DESC
        LIMIT :lim
        """, nativeQuery = true)
    List<WorkspaceListRow> findPageAfter(
            @Param("cursorTs") Instant cursorTs,
            @Param("cursorId") UUID    cursorId,
            @Param("lim")      int     limit);

    // Industry for one workspace (used after create/update where the controller
    // returns a single WorkspaceView). Subselect-style — first enterprise wins.
    @Query(value = """
        SELECT e.industry FROM enterprises e
        WHERE e.workspace_id = :wid
        ORDER BY e.created_at ASC LIMIT 1
        """, nativeQuery = true)
    Optional<String> findIndustryByWorkspaceId(@Param("wid") UUID workspaceId);

    // Plan code FK existence check — avoids a 500 from the DB when an unknown
    // plan_code is posted; service maps the empty result to a 4xx instead.
    @Query(value = "SELECT plan_code FROM subscription_plans WHERE plan_code = :code", nativeQuery = true)
    Optional<String> findPlanCode(@Param("code") String planCode);

    // Seed an enterprise on workspace create when industry was supplied.
    // We pick the workspace name as the enterprise name so the row is usable
    // before F-013 onboarding rewrites it via the activation flow.
    @Modifying
    @Query(value = """
        INSERT INTO enterprises (workspace_id, name, industry)
        VALUES (:wid, :name, :industry)
        """, nativeQuery = true)
    void seedEnterprise(
            @Param("wid")      UUID   workspaceId,
            @Param("name")     String name,
            @Param("industry") String industry);
}
