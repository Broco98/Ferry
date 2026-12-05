import { MutationCache, QueryCache, QueryClient } from '@tanstack/react-query'
import {
  Outlet,
  createRootRouteWithContext,
  createRoute,
  createRouter,
  redirect,
} from '@tanstack/react-router'
import { isUnauthorized } from '@/api/client'
import { meQuery } from '@/api/session'
import { AdminPage } from '@/routes/admin'
import { CardEditPage } from '@/routes/card-edit'
import { CardsPage, cardsSearch } from '@/routes/cards'
import { CategoriesPage } from '@/routes/categories'
import { LoginPage } from '@/routes/login'
import { PostEditPage } from '@/routes/post-edit'
import { PostsPage } from '@/routes/posts'
import { SettingsPage } from '@/routes/settings'

// 관리 화면의 라우트(코드 기반). 화면 하나는 src/routes/<이름>.tsx에 컴포넌트로 두고,
// 여기서 createRoute로 만들어 routeTree에 한 줄 더한다.
// 로그인해야 보는 화면은 getParentRoute: () => ownerRoute 아래에 둔다.

export interface RouterContext {
  queryClient: QueryClient
}

// API가 401을 주면(세션이 끝남) 로그인 확인을 지우고 지금 화면을 다시 확인한다.
// ownerRoute의 beforeLoad가 로그인 화면으로 보낸다. 로그인 확인 자체(meQuery)는 beforeLoad가 맡는다.
function onUnauthorized(error: unknown, queryKey?: readonly unknown[]) {
  if (!isUnauthorized(error) || queryKey?.[0] === meQuery.queryKey[0]) return
  queryClient.removeQueries({ queryKey: meQuery.queryKey })
  void router.invalidate()
}

export const queryClient = new QueryClient({
  queryCache: new QueryCache({ onError: (error, query) => onUnauthorized(error, query.queryKey) }),
  mutationCache: new MutationCache({ onError: (error) => onUnauthorized(error) }),
})

const rootRoute = createRootRouteWithContext<RouterContext>()({
  component: Outlet,
})

export const loginRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: 'login',
  component: LoginPage,
})

/** 로그인해야 보는 화면들의 부모(경로 없음). 로그인하지 않았으면 로그인 화면으로 보낸다. */
export const ownerRoute = createRoute({
  getParentRoute: () => rootRoute,
  id: 'owner',
  beforeLoad: async ({ context }) => {
    try {
      await context.queryClient.ensureQueryData(meQuery)
    } catch (error) {
      if (isUnauthorized(error)) throw redirect({ to: '/login' })
      throw error
    }
  },
  component: Outlet,
})

/** 관리 화면(`/admin/`): 로그인하면 오는 곳. */
export const adminRoute = createRoute({
  getParentRoute: () => ownerRoute,
  path: '/',
  component: AdminPage,
})

export const settingsRoute = createRoute({
  getParentRoute: () => ownerRoute,
  path: 'settings',
  component: SettingsPage,
})

export const cardsRoute = createRoute({
  getParentRoute: () => ownerRoute,
  path: 'cards',
  validateSearch: cardsSearch,
  component: CardsPage,
})

/** 새 카드(`cards/new`)와 카드 열기(`cards/<id>`). 새 카드를 만들면 같은 라우트 안에서 주소만 바뀐다(card-edit.tsx). */
export const cardEditRoute = createRoute({
  getParentRoute: () => ownerRoute,
  path: 'cards/$cardId',
  component: CardEditPage,
})

export const postsRoute = createRoute({
  getParentRoute: () => ownerRoute,
  path: 'posts',
  component: PostsPage,
})

export const categoriesRoute = createRoute({
  getParentRoute: () => ownerRoute,
  path: 'categories',
  component: CategoriesPage,
})

export const postEditRoute = createRoute({
  getParentRoute: () => ownerRoute,
  path: 'posts/$postId',
  component: PostEditPage,
})

const routeTree = rootRoute.addChildren([
  loginRoute,
  ownerRoute.addChildren([
    adminRoute,
    settingsRoute,
    cardsRoute,
    cardEditRoute,
    postsRoute,
    postEditRoute,
    categoriesRoute,
  ]),
])

export const router = createRouter({
  routeTree,
  basepath: '/admin',
  context: { queryClient },
  defaultPreload: false,
})

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router
  }
}
