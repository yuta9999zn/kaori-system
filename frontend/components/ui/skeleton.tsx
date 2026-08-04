import { cn } from '@/lib/cn';

/**
 * Ô chờ tải. Màu dùng `--color-subtle` (màu viền) chứ không dùng `sand`:
 * trên nền tối, sand (#061631) gần như trùng màu mặt thẻ (#030F21) nên ô
 * chờ tải vô hình — người dùng thấy một khung rỗng và tưởng màn hình hỏng.
 * `subtle` sáng hơn mặt thẻ ở nền tối và tối hơn mặt thẻ ở nền sáng, nên
 * nhìn thấy được ở cả hai theme.
 */
export function Skeleton({ className }: { className?: string }) {
  return <div className={cn('animate-pulse bg-[var(--color-subtle)] rounded-xl', className)} />;
}
