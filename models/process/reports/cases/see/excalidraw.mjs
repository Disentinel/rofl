import { AT, real } from "./own_code.mjs";
globalThis.fetch = async () => ({ ok: true, arrayBuffer: async () => new ArrayBuffer(64) }); let said = 0; globalThis.window = { alert: () => said++, TextDecoder, crypto: globalThis.crypto }; globalThis.console.warn = () => {};
process.env.X = 1;
const no = async () => { throw new Error("cannot decrypt"); };
const m = await real(AT + "/excalidraw/excalidraw-app/data/index.ts", [], { "@excalidraw/excalidraw/data/encode": { decompressData: no }, "@excalidraw/excalidraw/data/encryption": { decryptData: no, IV_LENGTH_BYTES: 12 }, "@excalidraw/excalidraw/i18n": { t: s => s }, "@excalidraw/common": { bytesToHexString: () => "", cloneJSON: x => x } });
try { console.log("link of a broken drawing:", await m.importFromBackend("id", "key"), "alerts", said); } catch (e) { console.log("link of a broken drawing: importFromBackend throws", e.message, "| alerts shown:", said); }
