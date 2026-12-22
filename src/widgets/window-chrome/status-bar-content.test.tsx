import { afterAll, beforeAll, describe, expect, mock, spyOn, test } from 'bun:test'
import type { Settings } from '@shared/api/bindings'
import { QUERY_KEY } from '@shared/constants/query-key'
import { TooltipProvider } from '@shared/ui/tooltip'
import { act, createTestQueryClient, fireEvent, renderWithProviders, screen } from '@shared/testing/render'
import * as settingsIpc from '@entities/settings/settings.ipc'

mock.module('@shared/lib/monaco/setup', () => ({
    monaco: {
        Uri: { file: () => ({ toString: () => '' }) },
        editor: { getModelMarkers: () => [], onDidChangeMarkers: () => undefined },
        MarkerSeverity: { Hint: 1, Info: 2, Warning: 4, Error: 8 },
    },
}))

const importStatusBar = () => import('@widgets/window-chrome/status-bar-content')

const PROJECT_ID = 'project-1'
const SEEDED_EDITOR_FONT_SIZE = 20
const INCREASED_EDITOR_FONT_SIZE = 21
const FAKE_EVENT_ID = 1
const TAURI_EVENT_PLUGIN_INTERNALS_KEY = '__TAURI_EVENT_PLUGIN_INTERNALS__'
const EVENT_PLUGIN_COMMAND_PREFIX = 'plugin:event'
const IPC_UNAVAILABLE_ERROR = { code: 'Unknown', message: 'no backend in the test harness' }

const fakeInvoke = (command: string) =>
    command.startsWith(EVENT_PLUGIN_COMMAND_PREFIX) ? Promise.resolve(FAKE_EVENT_ID) : Promise.reject(IPC_UNAVAILABLE_ERROR)

const pressKey = (init: KeyboardEventInit) => window.dispatchEvent(new KeyboardEvent('keydown', { bubbles: true, cancelable: true, ...init }))

const FONT_SIZE_UP_KEY: KeyboardEventInit = { key: '=', code: 'Equal', metaKey: true }

const renderStatusBar = async () => {
    const { StatusBarContent } = await importStatusBar()
    const queryClient = createTestQueryClient()
    queryClient.setQueryData<Partial<Settings>>(QUERY_KEY.SETTINGS.CURRENT, { editorFontSize: SEEDED_EDITOR_FONT_SIZE })
    const rendered = renderWithProviders(
        <TooltipProvider>
            <StatusBarContent projectId={PROJECT_ID} isProblemsOpen={false} onToggleProblems={() => undefined} />
        </TooltipProvider>,
        { queryClient },
    )
    await act(async () => undefined)
    return rendered
}

describe('StatusBarContent 폰트 크기', () => {
    beforeAll(() => {
        window.__TAURI_INTERNALS__ = { transformCallback: () => FAKE_EVENT_ID, invoke: fakeInvoke }
        Reflect.set(window, TAURI_EVENT_PLUGIN_INTERNALS_KEY, { unregisterListener: () => undefined })
    })

    afterAll(() => {
        Reflect.deleteProperty(window, '__TAURI_INTERNALS__')
        Reflect.deleteProperty(window, TAURI_EVENT_PLUGIN_INTERNALS_KEY)
    })

    test('⌘= 를 더 이상 직접 등록하지 않는다 (main 창 이중 등록 방지)', async () => {
        const updateSettings = spyOn(settingsIpc, 'updateSettings')

        await renderStatusBar()
        await act(async () => {
            pressKey(FONT_SIZE_UP_KEY)
        })

        expect(updateSettings.mock.calls).toEqual([])
    })

    test('폰트 크기 버튼은 그대로 동작한다 (공용 훅 재사용)', async () => {
        const updateSettings = spyOn(settingsIpc, 'updateSettings')

        await renderStatusBar()
        const [increaseEditorFontSize] = screen.getAllByRole('button', { name: 'window.increaseFontSize' })
        await act(async () => {
            fireEvent.click(increaseEditorFontSize)
        })

        expect(updateSettings.mock.calls.map(([patch]) => patch.editorFontSize)).toEqual([INCREASED_EDITOR_FONT_SIZE])
    })
})
