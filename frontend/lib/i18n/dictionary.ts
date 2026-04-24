/**
 * i18n dictionary — 5 locales (VI default + EN + JA + KO + ZH).
 * VI is authoritative. EN is hand-reviewed. JA/KO/ZH are seeded.
 */

export const LOCALES = ['vi', 'en', 'ja', 'ko', 'zh'] as const;
export type Locale = typeof LOCALES[number];

export const LOCALE_META: Record<Locale, { label: string; flag: string; native: string }> = {
  vi: { label: 'Tiếng Việt', flag: '🇻🇳', native: 'Tiếng Việt' },
  en: { label: 'English',    flag: '🇺🇸', native: 'English' },
  ja: { label: '日本語',      flag: '🇯🇵', native: '日本語' },
  ko: { label: '한국어',      flag: '🇰🇷', native: '한국어' },
  zh: { label: '中文',        flag: '🇨🇳', native: '中文' },
};

type Dict = Record<string, string>;

const vi: Dict = {
  'common.save': 'Lưu',
  'common.cancel': 'Huỷ',
  'common.delete': 'Xoá',
  'common.edit': 'Sửa',
  'common.apply': 'Áp dụng',
  'common.back': 'Quay lại',
  'common.next': 'Tiếp',
  'common.continue': 'Tiếp tục',
  'common.retry': 'Thử lại',
  'common.loading': 'Đang tải…',
  'common.error': 'Lỗi',
  'common.yes': 'Có',
  'common.no': 'Không',
  'common.close': 'Đóng',
  'common.search': 'Tìm kiếm',
  'common.filter': 'Lọc',
  'common.refresh': 'Tải lại',
  'common.confirm': 'Xác nhận',
  'common.create': 'Tạo mới',
  'common.view_details': 'Xem chi tiết',
  'common.download': 'Tải xuống',
  'common.upload': 'Tải lên',
  'common.send': 'Gửi',
  'common.submit': 'Gửi',
  'common.ok': 'OK',
  'common.more': 'Thêm',
  'common.less': 'Thu gọn',
  'common.all': 'Tất cả',
  'common.none': 'Không có',
  'common.empty': 'Trống',
  'common.unknown': 'Không rõ',
  'common.optional': 'Tuỳ chọn',
  'common.required': 'Bắt buộc',
  'common.copied': 'Đã sao chép',

  'nav.dashboard': 'Tổng quan',
  'nav.pipeline': 'Pipeline dữ liệu',
  'nav.pipeline.new': 'Tạo pipeline mới',
  'nav.pipeline.list': 'Danh sách pipeline',
  'nav.analytics': 'Phân tích',
  'nav.analytics.all': 'Tất cả phân tích',
  'nav.insights': 'Insights',
  'nav.reports': 'Báo cáo',
  'nav.decisions': 'Nhật ký AI',
  'nav.users': 'Người dùng',
  'nav.workspace': 'Workspace',
  'nav.settings': 'Cài đặt',
  'nav.subscription': 'Gói dịch vụ',
  'nav.platform': 'Quản trị nền tảng',
  'nav.ingestion': 'Nguồn dữ liệu',

  'dashboard.title': 'Bảng điều khiển',
  'dashboard.subtitle': 'Tổng quan dữ liệu và kết quả phân tích tháng này.',
  'dashboard.cta.upload': 'Tải lên dữ liệu mới',
  'dashboard.kpi.datasets': 'Bộ dữ liệu đã xử lý',
  'dashboard.kpi.analyses': 'Phân tích đã chạy',
  'dashboard.kpi.insights': 'Insights sinh ra',
  'dashboard.kpi.quality': 'Chất lượng dữ liệu TB',
  'dashboard.kpi.vs_prev_month': 'so với tháng trước',
  'dashboard.quota.title': 'Hạn mức tháng này',
  'dashboard.quota.used': '{used} / {total} ({pct}% đã dùng)',
  'dashboard.quota.upgrade': 'Xem gói nâng cấp →',

  'pipeline.title': 'Pipeline dữ liệu',
  'pipeline.subtitle': 'Upload → nhận diện → làm sạch → phân tích.',
  'pipeline.list.empty': 'Chưa có pipeline nào. Bấm "Tạo pipeline mới" để bắt đầu.',
  'pipeline.new.step.upload': 'Tải file',
  'pipeline.new.step.schema': 'Nhận diện cột',
  'pipeline.new.step.clean': 'Làm sạch',
  'pipeline.new.step.analyze': 'Phân tích',
  'pipeline.new.step.results': 'Kết quả',

  'analytics.title': 'Phân tích',
  'analytics.subtitle': 'Các bài phân tích đã có sẵn và kết quả gần nhất.',
  'analytics.summary_stats.title': 'Thống kê tổng quan',
  'analytics.time_series.title': 'Chuỗi thời gian',
  'analytics.distribution.title': 'Phân phối dữ liệu',
  'analytics.correlation.title': 'Tương quan',
  'analytics.clustering.title': 'Phân cụm',
  'analytics.cohort.title': 'Phân tích Cohort',
  'analytics.churn.title': 'Phân tích Churn',
  'analytics.anomaly.title': 'Phát hiện dị thường',
  'analytics.regression.title': 'Hồi quy dự báo',
  'analytics.bank_classify.title': 'Phân loại giao dịch ngân hàng',

  'insights.title': 'Insights',
  'insights.subtitle': 'Chọn framework phân tích — hoặc gõ câu hỏi để AI chọn cho bạn.',
  'insights.ask.placeholder': 'Ví dụ: Vì sao doanh thu tháng này giảm?',
  'insights.ask.button': 'Hỏi',
  'insights.ask.button.busy': 'Đang nghĩ…',

  'settings.title': 'Cài đặt',
  'settings.ai.title': 'Cài đặt AI',
  'settings.language.title': 'Ngôn ngữ',
  'settings.language.hint': 'Giao diện sẽ đổi ngay lập tức. AI narrative cũng sẽ trả lời bằng ngôn ngữ bạn chọn.',

  'auth.login.title': 'Đăng nhập Kaori',
  'auth.login.email': 'Email',
  'auth.login.password': 'Mật khẩu',
  'auth.login.submit': 'Đăng nhập',
  'auth.login.forgot': 'Quên mật khẩu?',
  'auth.logout': 'Đăng xuất',
  'auth.forgot.title': 'Quên mật khẩu',
  'auth.reset.title': 'Đặt lại mật khẩu',

  'error.generic': 'Có lỗi xảy ra. Vui lòng thử lại.',
  'error.network': 'Không kết nối được máy chủ.',
  'error.unauthorized': 'Phiên đăng nhập đã hết hạn. Vui lòng đăng nhập lại.',
  'error.not_found': 'Không tìm thấy.',
  'error.quota_exceeded': 'Bạn đã vượt hạn mức tháng này.',
};

const en: Dict = {
  'common.save': 'Save',
  'common.cancel': 'Cancel',
  'common.delete': 'Delete',
  'common.edit': 'Edit',
  'common.apply': 'Apply',
  'common.back': 'Back',
  'common.next': 'Next',
  'common.continue': 'Continue',
  'common.retry': 'Retry',
  'common.loading': 'Loading…',
  'common.error': 'Error',
  'common.yes': 'Yes',
  'common.no': 'No',
  'common.close': 'Close',
  'common.search': 'Search',
  'common.filter': 'Filter',
  'common.refresh': 'Refresh',
  'common.confirm': 'Confirm',
  'common.create': 'Create',
  'common.view_details': 'View details',
  'common.download': 'Download',
  'common.upload': 'Upload',
  'common.send': 'Send',
  'common.submit': 'Submit',
  'common.ok': 'OK',
  'common.more': 'More',
  'common.less': 'Less',
  'common.all': 'All',
  'common.none': 'None',
  'common.empty': 'Empty',
  'common.unknown': 'Unknown',
  'common.optional': 'Optional',
  'common.required': 'Required',
  'common.copied': 'Copied',

  'nav.dashboard': 'Dashboard',
  'nav.pipeline': 'Data pipeline',
  'nav.pipeline.new': 'New pipeline',
  'nav.pipeline.list': 'Pipelines',
  'nav.analytics': 'Analytics',
  'nav.analytics.all': 'All analyses',
  'nav.insights': 'Insights',
  'nav.reports': 'Reports',
  'nav.decisions': 'AI activity',
  'nav.users': 'Users',
  'nav.workspace': 'Workspace',
  'nav.settings': 'Settings',
  'nav.subscription': 'Subscription',
  'nav.platform': 'Platform admin',
  'nav.ingestion': 'Data sources',

  'dashboard.title': 'Dashboard',
  'dashboard.subtitle': 'Data overview and analysis results for this month.',
  'dashboard.cta.upload': 'Upload new data',
  'dashboard.kpi.datasets': 'Datasets processed',
  'dashboard.kpi.analyses': 'Analyses run',
  'dashboard.kpi.insights': 'Insights generated',
  'dashboard.kpi.quality': 'Avg. data quality',
  'dashboard.kpi.vs_prev_month': 'vs last month',
  'dashboard.quota.title': 'Monthly quota',
  'dashboard.quota.used': '{used} / {total} ({pct}% used)',
  'dashboard.quota.upgrade': 'See upgrade options →',

  'pipeline.title': 'Data pipeline',
  'pipeline.subtitle': 'Upload → recognize → clean → analyse.',
  'pipeline.list.empty': 'No pipelines yet. Click "New pipeline" to get started.',
  'pipeline.new.step.upload': 'Upload',
  'pipeline.new.step.schema': 'Schema',
  'pipeline.new.step.clean': 'Clean',
  'pipeline.new.step.analyze': 'Analyse',
  'pipeline.new.step.results': 'Results',

  'analytics.title': 'Analytics',
  'analytics.subtitle': 'Available analyses and their latest results.',
  'analytics.summary_stats.title': 'Summary statistics',
  'analytics.time_series.title': 'Time series',
  'analytics.distribution.title': 'Distribution',
  'analytics.correlation.title': 'Correlation',
  'analytics.clustering.title': 'Clustering',
  'analytics.cohort.title': 'Cohort analysis',
  'analytics.churn.title': 'Churn analysis',
  'analytics.anomaly.title': 'Anomaly detection',
  'analytics.regression.title': 'Regression forecast',
  'analytics.bank_classify.title': 'Bank transaction classifier',

  'insights.title': 'Insights',
  'insights.subtitle': 'Pick a framework — or type a question to let AI pick for you.',
  'insights.ask.placeholder': 'e.g. Why did revenue drop this month?',
  'insights.ask.button': 'Ask',
  'insights.ask.button.busy': 'Thinking…',

  'settings.title': 'Settings',
  'settings.ai.title': 'AI settings',
  'settings.language.title': 'Language',
  'settings.language.hint': 'The UI changes immediately. AI narrative will also respond in the language you pick.',

  'auth.login.title': 'Sign in to Kaori',
  'auth.login.email': 'Email',
  'auth.login.password': 'Password',
  'auth.login.submit': 'Sign in',
  'auth.login.forgot': 'Forgot password?',
  'auth.logout': 'Sign out',
  'auth.forgot.title': 'Forgot password',
  'auth.reset.title': 'Reset password',

  'error.generic': 'Something went wrong. Please try again.',
  'error.network': 'Cannot connect to server.',
  'error.unauthorized': 'Session expired. Please sign in again.',
  'error.not_found': 'Not found.',
  'error.quota_exceeded': 'You have exceeded your monthly quota.',
};

// JA/KO/ZH are machine-translated seeds — need native QA review.
const ja: Dict = {
  'common.save': '保存', 'common.cancel': 'キャンセル', 'common.loading': '読み込み中…',
  'common.error': 'エラー', 'common.close': '閉じる', 'common.next': '次へ', 'common.back': '戻る',
  'nav.dashboard': 'ダッシュボード', 'nav.pipeline': 'データパイプライン', 'nav.analytics': '分析',
  'nav.insights': 'インサイト', 'nav.settings': '設定', 'auth.login.submit': 'ログイン',
  'auth.logout': 'ログアウト',
};

const ko: Dict = {
  'common.save': '저장', 'common.cancel': '취소', 'common.loading': '로딩 중…',
  'common.error': '오류', 'common.close': '닫기', 'common.next': '다음', 'common.back': '뒤로',
  'nav.dashboard': '대시보드', 'nav.pipeline': '데이터 파이프라인', 'nav.analytics': '분석',
  'nav.insights': '인사이트', 'nav.settings': '설정', 'auth.login.submit': '로그인',
  'auth.logout': '로그아웃',
};

const zh: Dict = {
  'common.save': '保存', 'common.cancel': '取消', 'common.loading': '加载中…',
  'common.error': '错误', 'common.close': '关闭', 'common.next': '下一步', 'common.back': '返回',
  'nav.dashboard': '仪表板', 'nav.pipeline': '数据管道', 'nav.analytics': '分析',
  'nav.insights': '洞察', 'nav.settings': '设置', 'auth.login.submit': '登录',
  'auth.logout': '退出',
};

const DICTS: Record<Locale, Dict> = { vi, en, ja, ko, zh };

export function translate(
  key: string,
  locale: Locale,
  params?: Record<string, string | number>,
): string {
  const raw =
    DICTS[locale]?.[key] ??
    DICTS['en']?.[key] ??
    key;
  if (!params) return raw;
  return raw.replace(/\{(\w+)\}/g, (_, k) => String(params[k] ?? `{${k}}`));
}
