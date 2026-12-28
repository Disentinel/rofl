import { hook } from './hook.js'
export const make = (f) => ({ f })
export const asText = (node) => {
  const around = hook.around
  return around ? around(() => node.f(1)) : node.f(2)
}
export const onPage = (node) => node.f(3)
