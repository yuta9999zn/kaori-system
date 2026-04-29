# Pre-built JAR — Maven `package` is run on the host so the
# infrastructure/postgres/migrations resource (referenced by
# pom.xml at ${project.basedir}/../../infrastructure/...) resolves
# correctly. The previous multi-stage build copied only
# services/auth-service into the build context, so Flyway started
# with `Unable to resolve location classpath:db/migration`.
#
# Workflow on the host:
#   cd services/auth-service && mvn package -DskipTests
#   docker compose build auth-service
FROM eclipse-temurin:21-jre-alpine
WORKDIR /app
COPY target/auth-service-1.0.0.jar app.jar
EXPOSE 8091
ENTRYPOINT ["java", "-jar", "app.jar"]
