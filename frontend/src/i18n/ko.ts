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
  // 관리 화면(/admin/, routes/admin.tsx). 독자가 보는 블로그의 홈이 아니다.
  admin: {
    logout: '로그아웃',
    cards: '영감 카드',
    posts: '글',
    categories: '카테고리',
    settings: '설정',
  },
  cards: {
    title: '영감 카드',
    new: '새 카드',
    empty: '아직 카드가 없습니다. 떠오른 생각을 적어 보세요.',
    createdAt: '만든 때 {{at}}',
    more: '더 보기',
    loadingMore: '불러오는 중…',
    updatedAt: '고친 때 {{at}}',
    noMatch: '맞는 카드가 없습니다.',
    search: {
      label: '카드 찾기',
      placeholder: '제목이나 메모에서 찾기',
    },
    tagFilter: '태그로 거르기',
    // 키는 CardSort 값이다.
    sort: {
      label: '정렬',
      created_desc: '최근 만든 순',
      updated_desc: '최근 고친 순',
      created_asc: '오래된 순',
    },
  },
  cardEdit: {
    back: '카드 목록',
    titleLabel: '제목',
    titlePlaceholder: '제목 (비워 두면 지금 시각)',
    memo: '메모',
    memoPlaceholder: '떠오른 생각을 적어 보세요',
    // 메모에 이 화면(이전 Ferry)이 모르는 블록이 있을 때. 메모를 지키려고 고치지 못하게 한다.
    unknownContent: '메모에 이 화면이 모르는 블록이 있어 메모를 보이거나 고칠 수 없습니다. 페이지를 새로 고쳐 주세요.',
    // 사진을 올리는 동안과 넣지 못했을 때의 문구는 image(메모와 글 본문이 같이 쓴다)에 있다.
    image: {
      add: '사진 넣기',
    },
    notFound: '카드를 찾을 수 없습니다.',
    linkPreview: { label: '링크 미리보기', remove: '링크 미리보기 지우기' },
    save: {
      pending: '저장하는 중…',
      saving: '저장하는 중…',
      saved: '저장됨',
      error: '저장하지 못했습니다. 계속 쓰면 다시 저장합니다.',
      conflict: '다른 기기에서 고쳐 저장을 멈췄습니다.',
    },
    tags: {
      label: '새 태그',
      placeholder: '태그를 치고 Enter',
      add: '태그 붙이기',
      list: '태그',
      remove: '‘{{tag}}’ 태그 떼기',
      used: '전에 쓴 태그',
    },
    delete: {
      button: '지우기',
      title: '이 카드를 지울까요?',
      description: '지운 카드는 되돌릴 수 없습니다. 이 카드에만 넣은 사진도 함께 사라집니다.',
      cancel: '취소',
      confirm: '지우기',
    },
  },
  posts: {
    title: '글',
    new: '새 글',
    creating: '만드는 중…',
    empty: '아직 글이 없습니다.',
    untitled: '제목 없음',
    updatedAt: '고친 때 {{at}}',
    number: '{{number}}번 글',
    changed: '고친 내용 있음',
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
    // 본문에 이 화면(이전 Ferry)이 모르는 블록이 있을 때. 본문을 지키려고 고치지 못하게 한다.
    unknownContent: '본문에 이 화면이 모르는 블록이 있어 본문을 보이거나 고칠 수 없습니다. 페이지를 새로 고쳐 주세요.',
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
      conflict: '다른 기기에서 고쳐 저장을 멈췄습니다.',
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
    // / 메뉴의 블록 이름. 메뉴에서 이 이름(띄어쓰기 없이), blockAliases, editor/slash-command.tsx의 영어 별명으로 거른다.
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
      figure: '그림',
    },
    // / 메뉴에서 블록 이름 말고도 이 말로 거른다. 여럿이면 띄어쓰기로 나눈다.
    blockAliases: {
      paragraph: '글',
      heading1: '',
      heading2: '',
      heading3: '',
      bulletList: '목록',
      orderedList: '목록 숫자',
      blockquote: '인용구',
      callout: '알림 상자',
      codeBlock: '코드블록',
      horizontalRule: '선',
      table: '테이블',
      figure: '사진 이미지',
    },
    slash: {
      label: '블록 고르기',
      empty: '맞는 블록이 없습니다.',
    },
    dragHandle: '블록 옮기기',
    // 캡션 있는 그림
    figure: {
      caption: '그림 캡션',
      captionPlaceholder: '캡션 (없어도 됩니다)',
    },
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
    publish: {
      button: '발행',
      republish: '다시 발행',
      publishing: '발행하는 중…',
      needCategory: '발행하려면 카테고리를 골라 주세요.',
      saveFailed: '고친 내용을 저장하지 못해 발행하지 않았습니다. 잠시 뒤에 다시 해 주세요.',
      address: '글 주소',
      changed: '고친 내용 있음',
      changedHelp: '독자는 다시 발행할 때까지 이전 발행본을 봅니다.',
      unpublish: '비공개로 바꾸기',
      unpublishing: '바꾸는 중…',
      privateHelp: '비공개 글은 독자에게 보이지 않습니다. 다시 발행하면 같은 글 주소로 돌아옵니다.',
    },
    delete: {
      button: '지우기',
      title: '이 초안을 지울까요?',
      privateTitle: '이 비공개 글을 지울까요?',
      description: '지운 글은 되돌릴 수 없습니다.',
      cancel: '취소',
      confirm: '지우기',
      // 공개 글에서 지우기를 누르면
      publicTitle: '공개 글은 바로 지울 수 없습니다',
      publicDescription: '독자가 읽는 글을 실수로 지우지 않도록, 먼저 비공개로 바꾼 뒤에 지워 주세요.',
      close: '닫기',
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
  // 사진 넣기(메모의 "사진 넣기", 글 본문의 끌어다 놓기·붙여 넣기·/ 메뉴의 그림이 같이 쓴다)
  image: {
    uploading: '사진을 올리는 중…',
    unreadable: '이 파일은 그림으로 읽을 수 없습니다. JPEG, PNG, WebP, GIF 사진을 골라 주세요.',
    failed: '사진을 넣지 못했습니다: {{reason}}',
  },
  // 버전 충돌 창(영감 카드와 글이 같이 쓴다)
  conflict: {
    title: '다른 기기에서 먼저 고쳤습니다',
    description:
      '이 기기에서 고친 내용은 아직 저장하지 않았습니다. 덮어쓰면 다른 기기에서 고친 내용이, 불러오면 이 기기에서 고친 내용이 사라집니다.',
    overwrite: '이 기기 내용으로 덮어쓰기',
    load: '다른 기기 내용 불러오기',
  },
  error,
} as const
