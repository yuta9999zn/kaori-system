import { redirect } from 'next/navigation';

/**
 * /platform/billing has no landing of its own — bounce to the overview tab.
 * Keeps the path bookmarkable and matches the sidebar's "Billing" group
 * expectation that anything under the section root opens the first tab.
 */
export default function PlatformBillingIndexPage() {
  redirect('/platform/billing/overview');
}
