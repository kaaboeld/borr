export default defineNuxtConfig({
  compatibilityDate: '2025-07-15',
  devtools: { enabled: false },
  css: ['~/assets/css/main.css'],
  app: {
    head: {
      htmlAttrs: { lang: 'en' },
      link: [
        { rel: 'icon', href: '/favicon.ico?v=head', sizes: 'any' },
        { rel: 'icon', type: 'image/png', href: '/favicon-32.png?v=head', sizes: '32x32' },
        { rel: 'apple-touch-icon', href: '/apple-touch-icon.png?v=head' },
        { rel: 'preconnect', href: 'https://fonts.googleapis.com' },
        { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: '' },
        { rel: 'stylesheet', href: 'https://fonts.googleapis.com/css2?family=Fraunces:opsz,wght@9..144,500;9..144,700&display=swap' },
      ],
    },
  },
})
