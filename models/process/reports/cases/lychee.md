# lychee: a page with a style tag, and a panic

`locked_twice` · branch `master`, 2026-12-24 · built, `LYCHEE_USE_HTML5EVER=1`

A page with `<style>` panics at `</style>`: *RefCell already borrowed*. The default parser is not touched.

```rust
let css_content = self.style_content.borrow();        // lychee-lib/src/extract/html/html5ever.rs:137
let css_urls = extract_css_with_default_span(&css_content);
self.links.borrow_mut().extend(css_urls);
self.style_content.borrow_mut().clear();              // the first borrow is still held
```

**The question**: a cell or a lock taken again while the guard of the first taking is alive.

**What the authors know**: [#2380](https://github.com/lycheeverse/lychee/pull/2380), opened by another person on the very
day we saw it.

## Пост

Программа проверяет ссылки на странице. На странице есть `<style>`. Программа падает.

Взяла ячейку на чтение и, не отпустив, просит её же на запись. Компилятор Rust такое не ловит: проверка отложена до
запуска. ROFL нашёл это, не запуская.
