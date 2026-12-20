import { execFile } from 'node:child_process'
import { existsSync } from 'node:fs'
import { resolve } from 'node:path'
import { promisify } from 'node:util'

const execFileAsync = promisify(execFile)

const PACK = resolve(process.cwd(), '..', 'borr-desktop', 'release', 'borr-pack')
const UNPACK = resolve(process.cwd(), '..', 'borr-desktop', 'release', 'borr-unpack')

export async function runBorr(kind: 'pack' | 'unpack', path: string, key: string) {
  const tool = kind === 'pack' ? PACK : UNPACK
  if (!existsSync(tool)) {
    return { status: 500, message: 'Не найден файл приложения.' }
  }

  try {
    const { stdout, stderr } = await execFileAsync(tool, [path, '--key', key], {
      timeout: 3600_000,
      maxBuffer: 16 * 1024 * 1024,
    })
    const out = `${stdout || ''}${stderr || ''}`.trim()
    return { status: 200, message: out || 'Готово.' }
  } catch (err: unknown) {
    const error = err as { killed?: boolean; stdout?: string; stderr?: string; code?: number | string }
    if (error.killed) {
      return { status: 500, message: 'Время вышло.' }
    }
    const out = `${error.stdout || ''}${error.stderr || ''}`.trim()
    return { status: 400, message: out || 'Ошибка.' }
  }
}
