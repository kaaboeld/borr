<script setup lang="ts">
const route = useRoute()
const isHome = computed(() => route.path === '/')
const isDocs = computed(() => route.path === '/docs')

useHead({
  bodyAttrs: {
    class: computed(() => (isHome.value ? 'home' : '')),
  },
})
</script>

<template>
  <div>
    <header class="site-header">
      <div class="site-header-inner">
        <NuxtLink class="brand" to="/">.BORR</NuxtLink>
        <nav class="menu" aria-label="Site">
          <NuxtLink to="/docs" :aria-current="isDocs ? 'page' : undefined">Docs</NuxtLink>
        </nav>
      </div>
    </header>
    <slot />
    <footer class="site-footer">
      <p>.BORR</p>
      <p>from <a href="https://creacl.co">creacl.co</a> · 2026</p>
    </footer>
  </div>
</template>
