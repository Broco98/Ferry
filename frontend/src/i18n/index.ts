import i18n from 'i18next'
import { initReactI18next } from 'react-i18next'
import { ko } from './ko'

// 문구는 ko.ts 하나에 있다. 컴포넌트에서는 const { t } = useTranslation(); t('login.title')
void i18n.use(initReactI18next).init({
  resources: { ko: { translation: ko } },
  lng: 'ko',
  fallbackLng: 'ko',
  interpolation: { escapeValue: false }, // React가 이스케이프한다
})

declare module 'i18next' {
  interface CustomTypeOptions {
    resources: { translation: typeof ko }
  }
}

export default i18n
