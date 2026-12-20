<script setup lang="ts">
import '~/assets/css/home.css'

useHead({
  title: 'BORR — keep the meaning',
})
</script>

<template>
  <div>
    <div class="page">
      <section class="hero">
        <img src="/picabura-nobg.png" alt="Picabura, a capybara in medieval bestiary style">
        <p class="hero-name">.BORR</p>
        <p class="hero-title">Keep the meaning.</p>
        <p class="hero-line">BORR stores what you mean and shrinks the file.</p>
        <p class="hero-compare">
          <span class="cmp-in"><b>2.10</b><em>MB in</em></span>
          <span class="cmp-borr hero-best"><b>0.19</b><em>MB BORR</em></span>
          <span class="cmp-7z"><b>0.62</b><em>MB 7-zip</em></span>
          <span class="cmp-zip"><b>0.79</b><em>MB ZIP</em></span>
        </p>
        <div class="downloads">
          <NuxtLink class="btn btn-primary" to="/app">Download</NuxtLink>
        </div>
        <div class="privacy">
          <h2>Private by design.</h2>
          <p>BORR does not know what you store. There is no back door. Nobody else gets the content.</p>
        </div>
      </section>
    </div>

    <section class="seal">
      <div class="seal-inner">
        <h2>No key. No archive.</h2>
        <p class="seal-copy">This is the difference. Other archivers can pack without a password. BORR cannot pack and cannot open without a key.</p>
      </div>
    </section>
  </div>
</template>
