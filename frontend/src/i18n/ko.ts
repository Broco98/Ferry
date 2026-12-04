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
  category_too_deep: '하위 카테고리 아래에는 하위 카테고리를 둘 수 없습니다.',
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
    posts: '글',
    categories: '카테고리',
    settings: '설정',
  },
  posts: {
    title: '글',
    new: '새 글',
    creating: '만드는 중…',
    empty: '아직 글이 없습니다.',
    untitled: '제목 없음',
    updatedAt: '고친 때 {{at}}',
    state: {
      draft: '초안',
      public: '공개',
      private: '비공개',
    },
  },
  postEdit: {
    back: '글 목록',
    titleLabel: '제목',
    titlePlaceholder: '제목',
    body: '본문',
    bodyPlaceholder: '여기에 글을 씁니다. /를 치면 블록을 고를 수 있습니다.',
    notFound: '글을 찾을 수 없습니다.',
    category: {
      label: '카테고리',
      none: '카테고리 없음',
    },
    save: {
      pending: '저장하는 중…',
      saving: '저장하는 중…',
      saved: '저장됨',
      error: '저장하지 못했습니다. 계속 쓰면 다시 저장합니다.',
    },
    toolbar: {
      label: '글자 서식',
      paragraph: '문단',
      heading1: '제목 1',
      heading2: '제목 2',
      heading3: '제목 3',
      bold: '굵게',
      italic: '기울임',
      underline: '밑줄',
      strike: '취소선',
      code: '인라인 코드',
      link: '링크',
    },
    link: {
      address: '링크 주소',
      apply: '링크 걸기',
      remove: '링크 빼기',
      invalid: 'http, https, mailto 주소만 걸 수 있습니다.',
    },
    // / 메뉴의 블록 이름. 메뉴에서 이 이름(띄어쓰기 없이)이나 editor/slash-command.tsx의 영어 별명으로 거른다.
    blocks: {
      paragraph: '문단',
      heading1: '제목 1',
      heading2: '제목 2',
      heading3: '제목 3',
      bulletList: '글머리 목록',
      orderedList: '번호 목록',
      blockquote: '인용',
      callout: '콜아웃',
      codeBlock: '코드',
      horizontalRule: '구분선',
      table: '표',
    },
    slash: {
      label: '블록 고르기',
      empty: '맞는 블록이 없습니다.',
    },
    dragHandle: '블록 옮기기',
    code: {
      language: '코드 언어',
      plain: '언어 없음',
    },
    table: {
      label: '표',
      addRowAfter: '아래에 행 더하기',
      addColumnAfter: '오른쪽에 열 더하기',
      deleteRow: '행 지우기',
      deleteColumn: '열 지우기',
      toggleHeaderRow: '첫 행을 머리글로',
      toggleHeaderColumn: '첫 열을 머리글로',
      delete: '표 지우기',
    },
    delete: {
      button: '지우기',
      title: '이 초안을 지울까요?',
      description: '지운 글은 되돌릴 수 없습니다.',
      cancel: '취소',
      confirm: '지우기',
    },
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
  categories: {
    title: '카테고리',
    help: '카테고리 아래에 하위 카테고리를 한 단계 더 둘 수 있습니다. 글은 상위 카테고리와 하위 카테고리 어느 쪽에나 넣을 수 있습니다.',
    empty: '아직 카테고리가 없습니다.',
    newLabel: '새 카테고리 이름',
    create: '만들기',
    addChild: '‘{{name}}’ 아래에 하위 카테고리 만들기',
    childLabel: '‘{{name}}’의 하위 카테고리 이름',
    rename: '‘{{name}}’ 이름 바꾸기',
    renameLabel: '‘{{name}}’의 새 이름',
    save: '저장',
    cancel: '취소',
    nameTaken: '같은 상위 카테고리 아래에 같은 이름이 있습니다.',
    delete: {
      button: '‘{{name}}’ 지우기',
      title: '‘{{name}}’ 카테고리를 지울까요?',
      description: '이 카테고리에 있던 글은 카테고리가 비워집니다. 지운 카테고리는 되돌릴 수 없습니다.',
      cancel: '취소',
      confirm: '지우기',
    },
  },
  common: {
    networkError: '서버에 닿지 못했습니다. 연결을 확인해 주세요.',
  },
  error,
} as const
