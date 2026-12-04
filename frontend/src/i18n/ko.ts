// E2E 테스트(e2e/)도 이 파일을 가져다 쓴다. 그래서 경로 별칭(@/) 대신 확장자를 붙인 상대 경로로 가져온다.
import type { ErrorCode } from '../api/types/ErrorCode.ts'

// 관리 화면의 모든 문구. 화면 문구는 여기에만 둔다(나중에 번역은 이 파일 옆에 언어 파일을 더한다).
// 화면마다 키 묶음 하나를 둔다. 서버 오류 문구는 `error.<code>`로 고른다.

// 서버 오류 코드마다 문구. ErrorCode(ts-rs)에 코드가 생기면 여기서 타입 오류가 난다.
const error: Record<ErrorCode, string> = {
  unauthorized: '로그인이 필요합니다.',
  not_found: '찾을 수 없습니다.',
  validation: '입력한 내용을 확인해 주세요.',
  version_conflict: '다른 기기에서 먼저 고쳤습니다.',
  category_required: '카테고리를 골라 주세요.',
  post_is_public: '공개 중인 글은 먼저 비공개로 바꿔야 지울 수 있습니다.',
  category_in_use: '하위 카테고리나 공개 글이 있는 카테고리는 지울 수 없습니다.',
  category_too_deep: '카테고리는 3단계까지 만들 수 있습니다.',
  image_too_large: '그림이 너무 큽니다.',
  image_type_not_allowed: 'JPEG, PNG, WebP, GIF 그림만 올릴 수 있습니다.',
  too_many_attempts: '비밀번호를 여러 번 틀려 로그인을 잠시 막았습니다. 15분 안에 풀리니 그때 다시 해 주세요.',
  internal: '서버에서 오류가 났습니다. 잠시 뒤에 다시 해 주세요.',
}

export const ko = {
  app: {
    name: 'Ferry',
  },
  login: {
    title: '로그인',
    password: '비밀번호',
    submit: '로그인',
    submitting: '로그인하는 중…',
    wrongPassword: '비밀번호가 맞지 않습니다.',
  },
  home: {
    logout: '로그아웃',
    settings: '설정',
  },
  settings: {
    title: '설정',
    back: '처음으로',
    devices: '로그인한 기기',
    devicesHelp: '휴대폰을 잃어버렸다면 모든 기기를 로그아웃하세요. 이 기기도 로그아웃됩니다.',
    passwordHelp:
      '비밀번호가 새었다면 서버의 .env에서 비밀번호를 바꾸고 서버를 다시 띄우세요. 모든 기기가 로그아웃됩니다.',
    logOutEverywhere: '모든 기기 로그아웃',
    confirmTitle: '모든 기기를 로그아웃할까요?',
    confirmBody: '이 기기를 포함해 로그인한 모든 기기가 로그아웃됩니다. 다시 쓰려면 비밀번호로 로그인해야 합니다.',
    confirm: '모두 로그아웃',
    cancel: '취소',
  },
  common: {
    networkError: '서버에 닿지 못했습니다. 연결을 확인해 주세요.',
  },
  error,
} as const
