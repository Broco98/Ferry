import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

// 이 실행이 만든 E2E DB를 지운다. 서버가 아직 붙어 있어도 --force로 끊고 지운다.
export default function teardown() {
  const db = process.env.FERRY_E2E_DB
  if (!db) return
  const root = fileURLToPath(new URL('../..', import.meta.url))
  execFileSync(
    'docker',
    ['compose', '-p', 'ferry', 'exec', '-T', 'db', 'dropdb', '-U', 'ferry', '--if-exists', '--force', db],
    { cwd: root, stdio: 'inherit' },
  )
}
