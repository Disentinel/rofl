# Uptime Kuma: the answer that was explained and not shown

`past_the_handler` · branch `master`, 2026-12-24 · their providers against a server that says "Invalid routing key"

PagerDuty answers what is wrong with the key. The person is shown *Request failed with status code 400*. The Squadcast
provider beside it, with `await`, shows `Invalid routing key`.

```js
try {
    ...
    return this.postNotification(notification, title, msg, monitor);   // pagerduty.js:21
} catch (error) {
    this.throwGeneralAxiosError(error);                                 // never comes here
}
```

**The question**: as in [joplin.md](joplin.md).

**See it**: `node kuma.mjs`, [see/kuma.mjs](see/kuma.mjs).

**What the authors know**: nothing found. The project bans whoever sends generated code they did not read and try by hand
(their AGENTS.md): only for a person who does both and says so.

## Пост

Сервис честно отвечает: «ключ неверный». Человек видит: «ошибка 400». Гадай сам.

Объяснение в коде есть, и хорошее. Но оно не показывается никогда, потому что забыли одно слово. У соседа, где слово на
месте, всё видно.
