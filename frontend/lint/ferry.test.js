import { describe, it } from 'node:test'
import { RuleTester } from 'oxlint/plugins-dev'
import ferry from './ferry.js'

RuleTester.describe = describe
RuleTester.it = it

const tester = new RuleTester({ languageOptions: { parserOptions: { lang: 'tsx' } } })
const comment = { messageId: 'comment' }

tester.run('no-comments', ferry.rules['no-comments'], {
  valid: [
    { name: '문자열 속 두 빗금', code: "const url = 'https://example.com/a//b'" },
    { name: '문자열 속 블록 표시', code: 'const block = "/* 아님 */"' },
    { name: '템플릿 문자열', code: 'const text = `// 아님 ${1} /* 아님 */`' },
    { name: '정규식', code: 'const pattern = /\\/\\/ 아님/g' },
    { name: '나눗셈', code: 'const half = 4 / 2 / 1' },
    {
      name: 'JSX 글자 속 두 빗금',
      code: 'const link = <a href="https://example.com">https://example.com // 아님 /* 아님 */</a>',
    },
    { name: 'JSX 속성의 주소', code: 'const image = <img src="//cdn.example.com/a.png" />' },
    {
      name: 'ts 파일의 타입 단언과 나눗셈',
      filename: 'a.ts',
      code: 'const n = <number>JSON.parse("1") / 2 / 1',
    },
    {
      name: 'ts 지시 주석',
      code: '// @ts-expect-error 일부러 틀린다\nconst n: number = "a"',
    },
    {
      name: 'eslint 지시 주석',
      code: '/* eslint-disable no-console */\n// eslint-disable-next-line no-alert\nconsole.log(1)\n/* eslint-enable no-console */',
    },
    { name: '세 빗금 참조', code: '/// <reference types="vite/client" />' },
  ],
  invalid: [
    { name: '줄 주석', code: '// 이유\nconst a = 1', errors: [comment] },
    { name: '줄 끝 주석', code: 'const a = 1 // 이유', errors: [comment] },
    { name: '블록 주석', code: 'const a = /* 이유 */ 1', errors: [comment] },
    { name: 'JSDoc', code: '/** 문서 */\nexport function f() {}', errors: [comment] },
    { name: 'JSX 주석', code: 'const a = <div>{/* 이유 */}</div>', errors: [comment] },
    { name: '타입 속 주석', code: 'type A = {\n  // 이유\n  a: string\n}', errors: [comment] },
    { name: 'ts-ignore', code: '// @ts-ignore\nconst a: number = "a"', errors: [comment] },
    { name: '두 빗금 참조', code: '// <reference types="vite/client" />', errors: [comment] },
    { name: '줄마다 하나씩', code: '// 하나\n// 둘\nconst a = 1', errors: [comment, comment] },
  ],
})
