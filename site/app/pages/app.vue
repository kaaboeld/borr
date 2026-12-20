<script setup lang="ts">
import '~/assets/css/app.css'

useHead({
  title: 'BORR',
  htmlAttrs: { lang: 'ru' },
})

const tab = ref(0)
const status = ref('')
const packPath = ref('')
const packKey = ref('')
const unpackPath = ref('')
const unpackKey = ref('')

function show(index: number) {
  tab.value = index
  status.value = ''
}

async function run(url: string, body: { path: string; key: string }) {
  status.value = 'Работаю…'
  try {
    const data = await $fetch<{ message?: string }>(url, {
      method: 'POST',
      body,
    })
    status.value = data.message || 'Готово.'
  } catch (err: unknown) {
    const error = err as { data?: { message?: string } }
    status.value = error.data?.message || 'Приложение не отвечает. Запусти локальный сервер BORR.'
  }
}

function pack() {
  run('/api/pack', {
    path: packPath.value.trim(),
    key: packKey.value,
  })
}

function unpack() {
  run('/api/unpack', {
    path: unpackPath.value.trim(),
    key: unpackKey.value,
  })
}
</script>

<template>
  <div class="app">
    <h1>Одно приложение.</h1>

    <div class="tabs" role="tablist">
      <button class="tab" type="button" role="tab" id="tab-pack" :aria-selected="tab === 0" aria-controls="panel-pack" @click="show(0)">Пакер</button>
      <button class="tab" type="button" role="tab" id="tab-unpack" :aria-selected="tab === 1" aria-controls="panel-unpack" @click="show(1)">Анпакер</button>
    </div>

    <section class="panel" :class="{ 'is-on': tab === 0 }" id="panel-pack" role="tabpanel" aria-labelledby="tab-pack">
      <label for="pack-path">Путь к файлу или папке</label>
      <input id="pack-path" v-model="packPath" type="text" autocomplete="off">
      <label for="pack-key">Ключ</label>
      <input id="pack-key" v-model="packKey" type="password" autocomplete="off">
      <button class="go" type="button" id="pack-go" @click="pack">Упаковать</button>
    </section>

    <section class="panel" :class="{ 'is-on': tab === 1 }" id="panel-unpack" role="tabpanel" aria-labelledby="tab-unpack">
      <label for="unpack-path">Путь к архиву .borr</label>
      <input id="unpack-path" v-model="unpackPath" type="text" autocomplete="off">
      <label for="unpack-key">Ключ</label>
      <input id="unpack-key" v-model="unpackKey" type="password" autocomplete="off">
      <button class="go" type="button" id="unpack-go" @click="unpack">Распаковать</button>
    </section>

    <p class="status" id="status">{{ status }}</p>
    <NuxtLink class="back" to="/">На страницу BORR</NuxtLink>
  </div>
</template>
