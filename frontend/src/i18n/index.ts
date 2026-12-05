import i18n from 'i18next'
import { initReactI18next } from 'react-i18next'
import { ko } from './ko'

const leaveEscapingToReact = { escapeValue: false }

void i18n.use(initReactI18next).init({
  resources: { ko: { translation: ko } },
  lng: 'ko',
  fallbackLng: 'ko',
  interpolation: leaveEscapingToReact,
})

declare module 'i18next' {
  interface CustomTypeOptions {
    resources: { translation: typeof ko }
  }
}

export default i18n
