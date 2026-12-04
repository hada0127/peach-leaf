<script lang="ts">
  /// <reference types="svelte" />
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { listen } from '@tauri-apps/api/event';
  import Sticker from './components/Sticker.svelte';
  import ColorPicker from './components/ColorPicker.svelte';
  import type { StickerData } from './lib/tauri';

  let windowLabel = $state('');
  let isColorPicker = $state(false);
  let isInitialized = $state(false);

  let stickerData = $state<StickerData | null>(null);
  let initializationError = $state('');

  onMount(async () => {
    const currentWindow = getCurrentWindow();
    windowLabel = currentWindow.label;
    isColorPicker = windowLabel === 'color-picker';

    console.log('[App.svelte] Mounted. Window label:', windowLabel, 'isColorPicker:', isColorPicker);

    // Try to fetch saved window data from backend
    if (!isColorPicker) {
      try {
        const { invoke } = await import('@tauri-apps/api/core');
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
</script>

{#if initializationError}
  <div class="loading" role="alert">{initializationError}</div>
{:else if !isInitialized}
  <div class="loading">Loading...</div>
{:else if isColorPicker}
  <ColorPicker />
{:else if stickerData}
  <Sticker data={stickerData} />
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
