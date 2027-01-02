import { ipcRenderer } from 'electron';
import throttle from 'lodash/throttle';
import { debounce } from 'lodash';
import { useCallback, useMemo } from 'react';
import { useMutation, useQuery } from '@tanstack/react-query';
import { createAsyncThunk } from '@reduxjs/toolkit';
import { match } from 'ts-pattern';
import { useAppDispatch } from './hooks';
import { createAppThunk } from './hooks';

// each function `NAME_EFFECTS` does what its name says after `_`, through a library that runs what it is handed
function save() { return fetch('/save'); }
const slowly = throttle(() => save(), 100);
export function resize_net() { slowly(); }
const later = debounce(log, 10);
function log() { console.log('x'); }
export function typed_stdout() { later(); }

const loadUser = createAsyncThunk('user/load', async (id: string) => fetch('/u/' + id));
const loadBank = createAppThunk('bank/load', async () => { await save(); });
export function sync() { return async (dispatch: any) => { await dispatch(loadBank()); }; }
export function user_net() { const dispatch = useAppDispatch(); dispatch(loadUser('1')); }
export function bank_net() { const dispatch = useAppDispatch(); dispatch(sync()); }
export function plain_none() { const dispatch = useAppDispatch(); dispatch({ type: 'x' }); }

export function useSave() { return useMutation({ mutationFn: () => save() }); }
export function button_net() { const { mutate } = useSave(); mutate(); }
export function other_net() { const m = useSave(); m.mutateAsync(); }
export function made_none() { useSave(); }
export function shown_net() { return useQuery({ queryKey: ['a'], queryFn: () => save() }); }
export function click_net() { const f = useCallback(() => save(), []); f(); }
export function given_none() { return useCallback(() => save(), []); }
export function sum_stdout() { return useMemo(() => { log(); return 1; }, []); }

// a thunk's throw is caught where its dispatch is awaited
function thunk_caught() { throw new Error('thunk'); }
export async function viaThunk(dispatch: any) {
  try { await dispatch(async () => { thunk_caught(); }); } catch { return 0; }
}
function once_caught() { throw new Error('once'); }
const slow = throttle(() => once_caught(), 10);
export function viaThrottle() { try { slow(); } catch { return 0; } }

// the program's backend is asked by a message: outside, though no request leaves the machine
const backend = new Worker('backend.js');
function send(name: string, args: object) { return new Promise((ok) => { backend.onmessage = ok; backend.postMessage({ name, args }); }); }
export function accounts_msg() { return send('accounts-get', {}); }
export function boot_msg() { ipcRenderer.invoke('ready'); }

// ts-pattern: the arm that matches is run at once, and its answer is the chain's
class Local { triggerJob() { return fetch('/job'); } }
class Quiet { triggerJob() { return 1; } }
const provider = (kind: string) => match(kind).with('local', () => new Local()).otherwise(() => new Quiet());
export function matched_net() { match(1).with(1, () => save()).otherwise(() => null); }
export function unended_net() { match(1).with(1, () => save()); }
export function provided_net() { provider('local').triggerJob(); }
