<script lang="ts">
  /// <reference types="svelte" />
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { listen } from '@tauri-apps/api/event';
  import Sticker from './components/Sticker.svelte';
  import ColorPicker from './components/ColorPicker.svelte';
  import type { StickerData } from './lib/tauri';

  let quitting = $state(false);
  let quitError = $state('');
  let sticker = $state<{ flushPendingNote: () => Promise<void> }>();
  let unlistenQuit: (() => void) | undefined;
  let unlistenCancelQuit: (() => void) | undefined;
  let windowLabel = $state('');
  let isColorPicker = $state(false);
  let isInitialized = $state(false);

  let stickerData = $state<StickerData | null>(null);
  let initializationError = $state('');

  onMount(async () => {
    unlistenCancelQuit = await listen('cancel-quit', () => { quitting = false; });
    unlistenQuit = await listen<number>('prepare-quit', async ({ payload: generation }) => {
      quitting = true;
      quitError = '';
      try {
        // 초기화에 실패한 창에는 저장할 편집 내용이 없습니다.
        await sticker?.flushPendingNote();
        await invoke('note_ready_to_quit', { generation, saved: true });
      } catch (error) {
        quitting = false;
        quitError = `Could not quit: ${String(error)}`;
        await invoke('note_ready_to_quit', { generation, saved: false });
      }
    });
    const currentWindow = getCurrentWindow();
    windowLabel = currentWindow.label;
    isColorPicker = windowLabel === 'color-picker';

    console.log('[App.svelte] Mounted. Window label:', windowLabel, 'isColorPicker:', isColorPicker);

    // Try to fetch saved window data from backend
    if (!isColorPicker) {
      try {
        const savedData = await invoke<StickerData | null>('get_window_data', { windowLabel });

        if (savedData) {
          console.log('[App.svelte] Found saved data for window:', windowLabel, savedData);
          console.log('[App.svelte] savedData.filePath:', savedData.filePath);
          console.log('[App.svelte] savedData.fontSize:', savedData.fontSize);

          stickerData = {
            id: savedData.id,
            filePath: savedData.filePath,
            x: savedData.x,
            y: savedData.y,
            width: savedData.width,
            height: savedData.height,
            backgroundColor: savedData.backgroundColor,
            textColor: savedData.textColor,
            mode: savedData.mode,
            fontSize: savedData.fontSize || 14
          };

          console.log('[App.svelte] Restored stickerData:', stickerData);
          console.log('[App.svelte] stickerData.filePath:', stickerData.filePath);
          console.log('[App.svelte] stickerData.fontSize:', stickerData.fontSize);
        } else {
          throw new Error('Note metadata is unavailable. Please reopen PeachLeaf.');
        }
      } catch (error) {
        initializationError = String(error);
      }
    }

    isInitialized = true;
  });
  onDestroy(() => {
    unlistenQuit?.();
    unlistenCancelQuit?.();
  });
</script>

{#if quitError}<div role="alert">{quitError}</div>{/if}
{#if initializationError}
  <div class="loading" role="alert">{initializationError}</div>
{:else if !isInitialized}
  <div class="loading">Loading...</div>
{:else if isColorPicker}
  <ColorPicker />
{:else if stickerData}
  <Sticker bind:this={sticker} data={stickerData} {quitting} />
{:else}
  <div class="loading">Loading sticker data...</div>
{/if}

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
    overflow: hidden;
  }

  .loading {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100vh;
    color: #666;
  }
</style>
