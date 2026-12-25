import { AT, real } from "./own_code.mjs";
const { Logger } = await real(AT + "/lerna/libs/core/src/lib/npmlog/index.ts", [/^\./]);
const log = new Logger(); log.disableProgress();
for (let i = 1; i <= 12; i++) { log.enableProgress(); log.disableProgress(); if (i % 4 == 0) console.log("progress on and off", i, "times: listeners left", log.tracker.listenerCount("change")); }
