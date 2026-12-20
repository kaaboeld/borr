export default defineEventHandler(async (event) => {
  const payload = await readBody<{ path?: string; key?: string }>(event).catch(() => null)
  if (!payload) {
    setResponseStatus(event, 400)
    return { message: 'Нужен JSON.' }
  }

  const path = String(payload.path || '').trim()
  const key = String(payload.key || '')
  if (!path) {
    setResponseStatus(event, 400)
    return { message: 'Нужен путь.' }
  }
  if (!key) {
    setResponseStatus(event, 400)
    return { message: 'Ключ обязателен.' }
  }

  const result = await runBorr('unpack', path, key)
  setResponseStatus(event, result.status)
  return { message: result.message }
})
