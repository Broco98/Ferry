{
  const root = document.documentElement
  const narrowScreen = window.matchMedia('(max-width: 860px)')

  const browserMemory = {
    read(key) {
      try {
        return window.localStorage.getItem(key)
      } catch {
        return null
      }
    },
    write(key, value) {
      try {
        window.localStorage.setItem(key, value)
      } catch {
        return
      }
    },
  }

  const scripting = {
    beforePaint() {
      root.dataset.js = 'on'
    },
  }

  const THEME_MEMORY = 'ferry-theme'
  const darkDevice = window.matchMedia('(prefers-color-scheme: dark)')

  const theme = {
    remembered() {
      const value = browserMemory.read(THEME_MEMORY)
      return value === 'light' || value === 'dark' ? value : null
    },
    wanted() {
      return theme.remembered() ?? (darkDevice.matches ? 'dark' : 'light')
    },
    apply(name) {
      root.dataset.theme = name
      theme.showState()
    },
    showState() {
      const label = root.dataset.theme === 'dark' ? '라이트 모드' : '다크 모드'
      for (const button of document.querySelectorAll('[data-theme-toggle]')) {
        button.setAttribute('aria-label', label)
        button.title = label
      }
    },
    beforePaint() {
      root.dataset.theme = theme.wanted()
    },
    ready() {
      theme.showState()
      for (const button of document.querySelectorAll('[data-theme-toggle]')) {
        button.addEventListener('click', () => {
          const next = root.dataset.theme === 'dark' ? 'light' : 'dark'
          browserMemory.write(THEME_MEMORY, next)
          theme.apply(next)
        })
      }
      darkDevice.addEventListener('change', () => theme.apply(theme.wanted()))
      window.addEventListener('pageshow', () => theme.apply(theme.wanted()))
    },
  }

  const drawer = {
    isOpen() {
      return root.dataset.drawer === 'open'
    },
    open() {
      root.dataset.drawer = 'open'
      drawer.showState()
    },
    close() {
      delete root.dataset.drawer
      drawer.showState()
    },
    toggle() {
      if (drawer.isOpen()) drawer.close()
      else drawer.open()
    },
    showState() {
      for (const button of document.querySelectorAll('[data-drawer-open]')) {
        button.setAttribute('aria-expanded', String(drawer.isOpen()))
      }
    },
    ready() {
      for (const button of document.querySelectorAll('[data-drawer-open]')) {
        button.addEventListener('click', (event) => {
          event.preventDefault()
          drawer.open()
        })
      }
      for (const scrim of document.querySelectorAll('[data-drawer-close]')) {
        scrim.addEventListener('click', (event) => {
          event.preventDefault()
          drawer.close()
        })
      }
      document.addEventListener('keydown', (event) => {
        if (event.key === 'Escape' && drawer.isOpen()) drawer.close()
      })
      window.addEventListener('pageshow', () => drawer.close())
      narrowScreen.addEventListener('change', () => drawer.close())
    },
  }

  const SIDEBAR_MEMORY = 'ferry-sidebar'

  const sidebar = {
    beforePaint() {
      if (browserMemory.read(SIDEBAR_MEMORY) === 'closed') root.dataset.sidebar = 'closed'
    },
    toggle() {
      const closing = root.dataset.sidebar !== 'closed'
      if (closing) root.dataset.sidebar = 'closed'
      else delete root.dataset.sidebar
      browserMemory.write(SIDEBAR_MEMORY, closing ? 'closed' : 'open')
    },
    ready() {
      for (const button of document.querySelectorAll('[data-sidebar-toggle]')) {
        button.addEventListener('click', () => {
          if (narrowScreen.matches) drawer.close()
          else sidebar.toggle()
        })
      }
      document.addEventListener('keydown', (event) => {
        const shortcut = event.key === '\\' && (event.metaKey || event.ctrlKey) && !event.altKey && !event.shiftKey
        if (!shortcut) return
        event.preventDefault()
        if (narrowScreen.matches) drawer.toggle()
        else sidebar.toggle()
      })
    },
  }

  const crumbs = {
    ready() {
      const bar = document.querySelector('[data-top-bar]')
      const title = document.querySelector('main h1')
      if (!bar || !title || !bar.querySelector('[data-crumb]')) return
      const barHeight = bar.offsetHeight
      const observer = new IntersectionObserver(
        ([entry]) => {
          const titleHidden = !entry.isIntersecting && entry.boundingClientRect.top < barHeight
          if (titleHidden) bar.dataset.titleHidden = ''
          else delete bar.dataset.titleHidden
        },
        { rootMargin: `-${barHeight}px 0px 0px 0px` },
      )
      observer.observe(title)
    },
  }

  const features = [scripting, theme, drawer, sidebar, crumbs]

  for (const feature of features) feature.beforePaint?.()

  const ready = () => {
    for (const feature of features) feature.ready?.()
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', ready, { once: true })
  else ready()
}
