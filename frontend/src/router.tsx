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

export interface RouterContext {
  queryClient: QueryClient
}

function recheckLoginWhenSessionEnds(error: unknown, queryKey?: readonly unknown[]) {
  const isLoginCheckItself = queryKey?.[0] === meQuery.queryKey[0]
  if (!isUnauthorized(error) || isLoginCheckItself) return
  queryClient.removeQueries({ queryKey: meQuery.queryKey })
  void router.invalidate()
}

export const queryClient = new QueryClient({
  queryCache: new QueryCache({ onError: (error, query) => recheckLoginWhenSessionEnds(error, query.queryKey) }),
  mutationCache: new MutationCache({ onError: (error) => recheckLoginWhenSessionEnds(error) }),
})

const rootRoute = createRootRouteWithContext<RouterContext>()({
  component: Outlet,
})

export const loginRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: 'login',
  component: LoginPage,
})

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
