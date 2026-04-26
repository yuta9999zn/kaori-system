package com.kaorisystem.auth.repository;

import com.kaorisystem.auth.model.User;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Modifying;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;
import org.springframework.stereotype.Repository;

import java.time.Instant;
import java.util.List;
import java.util.Optional;
import java.util.UUID;

@Repository
public interface UserRepository extends JpaRepository<User, UUID> {

    Optional<User> findByEmailIgnoreCase(String email);

    Optional<User> findByUserIdAndEnterpriseId(UUID userId, UUID enterpriseId);

    List<User> findByEnterpriseIdOrderByCreatedAtDesc(UUID enterpriseId);

    long countByEnterpriseIdAndRole(UUID enterpriseId, String role);

    long countByEnterpriseIdAndStatusNot(UUID enterpriseId, String status);

    @Modifying
    @Query("UPDATE User u SET u.lastLoginAt = :at WHERE u.userId = :userId")
    void updateLastLogin(UUID userId, Instant at);

    @Query(value = "SELECT COUNT(*) > 0 FROM workspace_keys WHERE key_hash = :keyHash AND revoked_at IS NULL",
           nativeQuery = true)
    boolean workspaceKeyExists(String keyHash);

    @Query(value = "SELECT enterprise_id::text FROM workspace_keys WHERE key_hash = :keyHash AND revoked_at IS NULL LIMIT 1",
           nativeQuery = true)
    String findEnterpriseByKeyHash(String keyHash);

    @Modifying
    @Query(value = "UPDATE workspace_keys SET revoked_at = NOW() WHERE key_hash = :keyHash",
           nativeQuery = true)
    void revokeWorkspaceKey(String keyHash);

    // -----------------------------------------------------------------------
    // F-008 expansion — workspace member queries
    //
    // enterprise_users is FK'd to enterprises.enterprise_id, not workspaces.
    // To list members of a workspace we go workspace → enterprises → users.
    // -----------------------------------------------------------------------

    @Query(value = """
        SELECT u.* FROM enterprise_users u
        JOIN enterprises e ON e.enterprise_id = u.enterprise_id
        WHERE e.workspace_id = :wid
        ORDER BY u.created_at DESC
        """, nativeQuery = true)
    List<User> findByWorkspaceIdOrderByCreatedAtDesc(@Param("wid") java.util.UUID workspaceId);

    long countByEnterpriseIdAndRoleAndStatus(java.util.UUID enterpriseId, String role, String status);
}
