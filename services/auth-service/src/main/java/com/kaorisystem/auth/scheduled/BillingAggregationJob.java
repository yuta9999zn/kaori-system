package com.kaorisystem.auth.scheduled;

import com.kaorisystem.auth.service.BillingAggregationService;
import com.kaorisystem.auth.service.BillingAggregationService.BatchResult;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.scheduling.annotation.Scheduled;
import org.springframework.stereotype.Component;

/**
 * F-031 — daily billing aggregation cron.
 *
 * <p>Fires at 02:00 ICT every day. The choice of 02:00 follows the F-011
 * dashboard refresh contract: the dashboard renders with yesterday's numbers
 * up to that hour, then the cron writes today's snapshot before users start
 * the workday.
 *
 * <p>{@code @EnableScheduling} is set on {@link com.kaorisystem.auth.AuthServiceApplication}.
 * No additional wiring is needed.
 */
@Component
@RequiredArgsConstructor
@Slf4j
public class BillingAggregationJob {

    private final BillingAggregationService aggregationService;

    /**
     * cron = "second minute hour dayOfMonth month dayOfWeek".
     * "0 0 2 * * *" → at 02:00:00 every day.
     * Zone is Asia/Ho_Chi_Minh per CLAUDE.md §10 and the existing F-011 timezone.
     */
    @Scheduled(cron = "0 0 2 * * *", zone = "Asia/Ho_Chi_Minh")
    public void runDaily() {
        long start = System.currentTimeMillis();
        log.info("billing.cron.start");
        try {
            BatchResult r = aggregationService.aggregateCurrentMonth();
            long elapsed = System.currentTimeMillis() - start;
            log.info("billing.cron.done elapsed_ms={} month={} total={} ok={} failed={}",
                    elapsed, r.billingMonth(), r.enterpriseCount(),
                    r.successCount(), r.failureCount());
        } catch (Exception e) {
            // The service catches per-enterprise errors already, so reaching
            // here means a top-level failure (DB unreachable on the active-
            // enterprises query). Loud log so on-call can investigate; the
            // next 02:00 run retries the whole thing.
            log.error("billing.cron.failed error={}", e.getMessage(), e);
        }
    }
}
