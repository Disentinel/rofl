import { hook } from './hook.js'
hook.around = (f) => f()
export const signal = (v) => ({ v })
