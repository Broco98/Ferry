import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

export default function dropE2eDatabase() {
  const db = process.env.FERRY_E2E_DB
  if (!db) return
  const root = fileURLToPath(new URL('../..', import.meta.url))
  execFileSync(
    'docker',
    ['compose', '-p', 'ferry', 'exec', '-T', 'db', 'dropdb', '-U', 'ferry', '--if-exists', '--force', db],
    { cwd: root, stdio: 'inherit' },
  )
}
