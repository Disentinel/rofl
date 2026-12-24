# Excalidraw: a broken link and no word about it

`past_the_handler` · branch `master`, 2026-12-24 · their `importFromBackend` with a drawing that cannot be decrypted

The alert *"couldn't import"* is written and never shown: no alert, an unhandled rejection.

```ts
} catch (error: any) {
  console.warn("error when decoding shareLink data using the new format:", error);
  return legacy_decodeFromBackend({ buffer, decryptionKey });   // excalidraw-app/data/index.ts:249
}
} catch (error: any) {
  window.alert(t("alerts.importBackendFailed"));                // never comes here
```

**The question**: as in [joplin.md](joplin.md).

**See it**: `node excalidraw.mjs`, [see/excalidraw.mjs](see/excalidraw.mjs).

**What the authors know**: [#12592](https://github.com/excalidraw/excalidraw/pull/12592), by another person, adds the very
`await`.

## Пост

Открываешь битую ссылку на рисунок. Для этого случая в Excalidraw написано сообщение об ошибке. Ты его не увидишь.
