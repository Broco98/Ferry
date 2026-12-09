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

  const postList = {
    list: null,
    zone: null,
    busy: false,
    observer: null,
    state() {
      const { view, sort, loaded } = postList.list.dataset
      return { view, sort, loaded: Number(loaded) }
    },
    address(page, { view, sort, loaded }) {
      const pairs = []
      if (page > 1) pairs.push(`page=${page}`)
      if (sort === 'old') pairs.push('sort=old')
      if (view === 'list') pairs.push('view=list')
      if (loaded > 1) pairs.push(`loaded=${loaded}`)
      return pairs.length ? `${window.location.pathname}?${pairs.join('&')}` : window.location.pathname
    },
    remember() {
      const state = postList.state()
      const url = postList.address(1, state)
      window.history.replaceState(window.history.state, '', url)
    },
    showView(view) {
      const { list } = postList
      list.dataset.view = view
      const state = { ...postList.state(), loaded: 1 }
      const switcher = document.querySelector('[data-view-link]')
      if (switcher) {
        switcher.classList.toggle('is-list', view === 'list')
        switcher.setAttribute('aria-checked', String(view === 'list'))
        switcher.title = view === 'list' ? '카드로 보기' : '목록으로 보기'
        switcher.href = postList.address(1, { ...state, view: view === 'list' ? 'card' : 'list' })
      }
      const sorter = document.querySelector('[data-sort-link]')
      if (sorter) sorter.href = postList.address(1, { ...state, sort: state.sort === 'old' ? 'new' : 'old' })
      postList.remember()
    },
    async loadMore() {
      const { zone, list } = postList
      const link = zone.querySelector('[data-more-link]')
      if (postList.busy || !link) return
      postList.busy = true
      delete zone.dataset.failed
      zone.querySelector('[data-more-busy]')?.removeAttribute('hidden')
      try {
        const state = postList.state()
        const response = await fetch(postList.address(state.loaded + 1, { ...state, loaded: 1 }), {
          credentials: 'same-origin',
        })
        if (!response.ok) throw new Error(String(response.status))
        const next = new DOMParser().parseFromString(await response.text(), 'text/html')
        const incoming = next.querySelector('[data-post-list]')
        if (!incoming) throw new Error('no list')
        list.append(...[...incoming.children].map((item) => document.importNode(item, true)))
        list.dataset.loaded = String(state.loaded + 1)
        const incomingZone = next.querySelector('[data-more-zone]')
        zone.replaceChildren(...(incomingZone ? [...incomingZone.children].map((c) => document.importNode(c, true)) : []))
        postList.remember()
      } catch {
        zone.dataset.failed = ''
        zone.querySelector('[data-more-busy]')?.setAttribute('hidden', '')
      } finally {
        postList.busy = false
      }
      if (!zone.dataset.failed && zone.querySelector('[data-more-link]')) {
        postList.observer.unobserve(zone)
        postList.observer.observe(zone)
      }
    },
    ready() {
      postList.list = document.querySelector('[data-post-list]')
      if (!postList.list) return
      postList.zone = document.querySelector('[data-more-zone]')
      document.querySelector('[data-view-link]')?.addEventListener('click', (event) => {
        event.preventDefault()
        postList.showView(postList.list.dataset.view === 'list' ? 'card' : 'list')
      })
      if (!postList.zone) return
      postList.observer = new IntersectionObserver(
        ([entry]) => {
          if (entry.isIntersecting) postList.loadMore()
        },
        { rootMargin: '0px 0px 300px 0px' },
      )
      postList.observer.observe(postList.zone)
    },
  }

  const writingRecord = {
    ready() {
      for (const scroller of document.querySelectorAll('[data-record-scroll]')) {
        scroller.scrollLeft = scroller.scrollWidth
      }
    },
  }

  const onNextFrame = (draw) => {
    let queued = false
    return () => {
      if (queued) return
      queued = true
      window.requestAnimationFrame(() => {
        queued = false
        draw()
      })
    }
  }

  const TOAST_SHOWN_MS = 1700

  const toast = {
    timer: 0,
    show(message) {
      const element = document.querySelector('[data-toast]')
      if (!element) return
      element.textContent = message
      element.dataset.shown = ''
      window.clearTimeout(toast.timer)
      toast.timer = window.setTimeout(() => delete element.dataset.shown, TOAST_SHOWN_MS)
    },
  }

  const copying = {
    async copy(text, done) {
      try {
        await navigator.clipboard.writeText(text)
        toast.show(done)
      } catch {
        toast.show('복사하지 못했어요')
      }
    },
    ready() {
      document.addEventListener('click', (event) => {
        if (!(event.target instanceof Element)) return
        const link = event.target.closest('[data-copy-link]')
        if (link) {
          copying.copy(link.dataset.copyLink, '링크를 복사했어요')
          return
        }
        const code = event.target.closest('[data-copy-code]')?.closest('[data-code-block]')?.querySelector('pre')
        if (code) copying.copy(code.textContent, '코드를 복사했어요')
      })
    },
  }

  const readingBar = {
    ready() {
      const bar = document.querySelector('[data-reading-bar]')
      if (!bar) return
      const draw = () => {
        const scrollable = root.scrollHeight - window.innerHeight
        const read = scrollable > 0 ? Math.min(1, window.scrollY / scrollable) : 0
        bar.style.transform = `scaleX(${read})`
      }
      window.addEventListener('scroll', onNextFrame(draw), { passive: true })
      window.addEventListener('resize', onNextFrame(draw))
      draw()
    },
  }

  const BOTTOM_SLACK_PX = 4
  const PASSED_LINE_SLACK_PX = 8

  const contents = {
    entries: [],
    pinned: null,
    passedLine: 0,
    reading() {
      if (contents.pinned) return contents.pinned
      const headings = contents.entries.map((entry) => entry.heading)
      const scrollable = root.scrollHeight - window.innerHeight
      const atBottom = scrollable > 0 && window.scrollY >= scrollable - BOTTOM_SLACK_PX
      const line = atBottom ? window.innerHeight : contents.passedLine
      return headings.filter((heading) => heading.getBoundingClientRect().top < line).at(-1) ?? null
    },
    show() {
      const reading = contents.reading()
      for (const { link, heading } of contents.entries) {
        if (heading === reading) link.setAttribute('aria-current', 'location')
        else link.removeAttribute('aria-current')
      }
    },
    headingOf(link) {
      const id = link.getAttribute('href')?.slice(1)
      return id ? document.getElementById(id) : null
    },
    ready() {
      const toc = document.querySelector('[data-toc]')
      if (!toc) return
      contents.entries = [...toc.querySelectorAll('a[href^="#"]')]
        .map((link) => ({ link, heading: contents.headingOf(link) }))
        .filter((entry) => entry.heading)
      if (!contents.entries.length) return
      const bar = document.querySelector('[data-top-bar]')
      const scrollMargin = parseFloat(getComputedStyle(contents.entries[0].heading).scrollMarginTop) || 0
      contents.passedLine = Math.max(bar?.offsetHeight ?? 0, scrollMargin) + PASSED_LINE_SLACK_PX
      document.addEventListener('click', (event) => {
        if (!(event.target instanceof Element)) return
        const link = event.target.closest('[data-toc] a[href^="#"], a[data-anchor]')
        const heading = link && contents.headingOf(link)
        if (!heading) return
        contents.pinned = heading
        contents.show()
      })
      const unpin = () => {
        if (!contents.pinned) return
        contents.pinned = null
        contents.show()
      }
      for (const type of ['wheel', 'touchmove', 'keydown']) window.addEventListener(type, unpin, { passive: true })
      window.addEventListener('scroll', onNextFrame(contents.show), { passive: true })
      window.addEventListener('resize', onNextFrame(contents.show))
      contents.show()
    },
  }

  const features = [scripting, theme, drawer, sidebar, crumbs, postList, writingRecord, copying, readingBar, contents]

  for (const feature of features) feature.beforePaint?.()

  const ready = () => {
    for (const feature of features) feature.ready?.()
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', ready, { once: true })
  else ready()
}
