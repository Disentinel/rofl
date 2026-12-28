/** @jsxImportSource ./ */
// an element is made of what it is of: whose functions the runtime runs is open there, and known to who wrote the element and shows it
import { show_open } from './jsx-runtime';
const Page_open = ({ children }: any) => show_open(children);
const Weather_net = () => { fetch('/weather'); return 'sun'; };
const Log_stdout = () => { console.log('shown'); return 'log'; };
const Plain_none = () => 'plain';
const Both_none = () => <Page_open><Weather_net /><Log_stdout /></Page_open>;
export function weather_net() { const page = <Page_open><Weather_net /></Page_open>; return page.toString(); }
export function log_stdout() { return show_open(<Page_open><Log_stdout /></Page_open>); }
export function both_both() { return show_open(<Both_none />); }
export function plain_open() { const page = <Page_open><Plain_none /></Page_open>; return page.toString(); }
export function pair_both() { return show_open(<><Weather_net /><Log_stdout /></>); }
// written and not shown, it runs nothing
export function kept_none() { return <Page_open><Weather_net /></Page_open>; }
