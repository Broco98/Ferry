import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// Rust 서버 주소. 개발 서버가 /api와 /media 요청을 여기로 넘긴다(.env의 FERRY_LISTEN과 맞춘다).
const server = process.env.FERRY_SERVER ?? 'http://127.0.0.1:3000'

export default defineConfig({
  // 서버가 빌드한 관리 화면을 /admin 아래에서 낸다.
  base: '/admin/',
  plugins: [react(), tailwindcss()],
  resolve: { tsconfigPaths: true },
  server: {
    // 개발할 때는 http://localhost:5173/admin/ 을 연다. 쿠키는 같은 출처(5173)로 오간다.
    // 앱은 /api/...를 절대 경로로 부른다(상대 경로로 부르면 /admin/api/...가 된다).
    proxy: {
      '/api': server,
      '/media': server,
    },
  },
})
