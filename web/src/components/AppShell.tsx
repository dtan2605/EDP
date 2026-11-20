import type { ReactNode } from 'react'
import { useI18n } from '../i18n'
import { LanguageSwitch } from './LanguageSwitch'
import { UserMenu } from './UserMenu'
import { WorkflowBar, type Steps } from './WorkflowBar'

/** Khung chung khi đã đăng nhập: liên kết bỏ qua, tên ứng dụng, thanh quy trình, ngôn ngữ, menu người dùng. */
export function AppShell({ email, current, steps, children }: { email: string; current: 1 | 2 | 3 | 4; steps?: Steps; children: ReactNode }) {
  const { t } = useI18n()
  return (
    <div className="shell">
      <a className="skip-link" href="#main">
        {t('app.skip')}
      </a>
      <header className="topbar">
        <div className="brand">{t('app.name')}</div>
        <WorkflowBar current={current} steps={steps} />
        <div className="topbar-tools">
          <LanguageSwitch />
          <UserMenu email={email} />
        </div>
      </header>
      <main id="main" className="main" tabIndex={-1}>
        {children}
      </main>
    </div>
  )
}
